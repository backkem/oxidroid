//! A key read from a PKCS#12 store (RFC 7292), as `keytool` has made them since Java 9: one private key and
//! its certificate, each encrypted by a password in the manner of RFC 8018 (PBES2).
//!
//! The store's own check of its password, a code over the whole, is not looked at: a wrong password leaves
//! no key that reads, and a key that is not its certificate's is refused.

use alloc::format;
use alloc::vec::Vec;

use der::asn1::{Any, ObjectIdentifier, OctetString};
use der::{Decode as _, Encode as _, Sequence};
use pkcs8::pkcs5::EncryptionScheme;
use pkcs8::{EncryptedPrivateKeyInfoRef, SecretDocument};

use crate::error::Error;
use crate::key::{Key, public_key};

const DATA: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.113549.1.7.1");
const ENCRYPTED: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.113549.1.7.6");
const PLAIN_KEY: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.113549.1.12.10.1.1");
const SHROUDED_KEY: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.113549.1.12.10.1.2");
const CERTIFICATE: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.113549.1.12.10.1.3");
const X509: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.113549.1.9.22.1");

/// `PFX`.
#[derive(Sequence)]
struct Store {
    version: u8,
    content: Content,
    #[asn1(optional = "true")]
    check: Option<Any>,
}

/// `ContentInfo`.
#[derive(Sequence)]
struct Content {
    kind: ObjectIdentifier,
    #[asn1(context_specific = "0", tag_mode = "EXPLICIT")]
    content: Any,
}

/// `EncryptedData`, of RFC 5652.
#[derive(Sequence)]
struct Encrypted {
    version: u8,
    content: EncryptedContent,
}

#[derive(Sequence)]
struct EncryptedContent {
    kind: ObjectIdentifier,
    how: Any,
    #[asn1(context_specific = "0", tag_mode = "IMPLICIT")]
    bytes: OctetString,
}

/// `SafeBag`.
#[derive(Sequence)]
struct Bag {
    kind: ObjectIdentifier,
    #[asn1(context_specific = "0", tag_mode = "EXPLICIT")]
    value: Any,
    #[asn1(optional = "true")]
    about: Option<Any>,
}

/// `CertBag`.
#[derive(Sequence)]
struct Certified {
    kind: ObjectIdentifier,
    #[asn1(context_specific = "0", tag_mode = "EXPLICIT")]
    bytes: OctetString,
}

fn bad(why: der::Error) -> Error {
    Error::new(format!("no PKCS#12 store that is read here: {why}"))
}

fn wrong() -> Error {
    Error::new("the password does not open the store")
}

impl Key {
    /// Reads the one private key of a PKCS#12 store and the certificate that is its own.
    ///
    /// # Errors
    /// It is no such store, the password is not its own, it is encrypted in an older way than PBES2 (which
    /// `keytool` before Java 9 and `openssl` with `-legacy` do), or it holds no key or several.
    pub fn from_pkcs12(store: &[u8], password: &str) -> Result<Key, Error> {
        let store = Store::from_der(store).map_err(bad)?;
        if store.content.kind != DATA {
            return Err(Error::new(
                "a PKCS#12 store under a public key is not read here",
            ));
        }
        let safe: OctetString = store.content.content.decode_as().map_err(bad)?;
        let mut keys = Vec::new();
        let mut certificates = Vec::new();
        for part in Vec::<Content>::from_der(safe.as_bytes()).map_err(bad)? {
            let bags = match part.kind {
                DATA => {
                    let plain: OctetString = part.content.decode_as().map_err(bad)?;
                    SecretDocument::try_from(plain.as_bytes()).map_err(bad)?
                }
                ENCRYPTED => {
                    let hidden: Encrypted = part.content.decode_as().map_err(bad)?;
                    let how = hidden.content.how.to_der().map_err(bad)?;
                    let how = EncryptionScheme::from_der(&how).map_err(bad)?;
                    let plain = how
                        .decrypt(password, hidden.content.bytes.as_bytes())
                        .map_err(|_| wrong())?;
                    SecretDocument::try_from(plain).map_err(|_| wrong())?
                }
                other => {
                    return Err(Error::new(format!(
                        "a part of a kind not read here: {other}"
                    )));
                }
            };
            for bag in Vec::<Bag>::from_der(bags.as_bytes()).map_err(bad)? {
                let value = bag.value.to_der().map_err(bad)?;
                match bag.kind {
                    PLAIN_KEY => {
                        keys.push(SecretDocument::try_from(value).map_err(bad)?);
                    }
                    SHROUDED_KEY => {
                        let hidden = EncryptedPrivateKeyInfoRef::try_from(value.as_slice())
                            .map_err(|e| Error::new(format!("the private key: {e}")))?;
                        keys.push(hidden.decrypt(password).map_err(|_| wrong())?);
                    }
                    CERTIFICATE => {
                        let held: Certified = bag.value.decode_as().map_err(bad)?;
                        if held.kind == X509 {
                            certificates.push(held.bytes.as_bytes().to_vec());
                        }
                    }
                    _ => {}
                }
            }
        }
        let key = match keys.as_slice() {
            [key] => key,
            [] => return Err(Error::new("the store holds no private key")),
            _ => return Err(Error::new("the store holds several private keys")),
        };
        // Its own, among those of whoever signed it.
        let mut last = Error::new("the store holds no certificate");
        for certificate in certificates {
            match public_key(&certificate).and_then(|_| Key::read(key, certificate)) {
                Ok(key) => return Ok(key),
                Err(why) => last = why,
            }
        }
        Err(last)
    }
}
