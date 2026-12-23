//! The key an app is signed with, and its certificate.
//!
//! Android knows an app's maker by the certificate alone: an update signed with another key is refused, and a
//! key that is lost cannot be made again.
//!
//! # RSA's timing
//!
//! `rsa` before 0.10 took a time that told of the private key, enough to find it by timing many answers over
//! a network (RUSTSEC-2023-0071, the "Marvin" attack). The advisory names 0.10.0, the version used here, as
//! the first without it; the crate's authors go on hardening it (their issue 711). Here a key signs a few
//! times, on its owner's own machine, and answers nobody: whoever could time it runs programs there already,
//! and could rather read the key's file. The numbers are blinded with random ones besides. So it does for a
//! key that exists; a new key is of P-256.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::{self, Write as _};
use core::time::Duration;

use der::asn1::{Any, ObjectIdentifier, UtcTime};
use der::pem::{self, LineEnding};
use der::{DateTime, Decode as _, Encode as _, Tag};
use p256::ecdsa;
use p256::ecdsa::signature::{Signer as _, Verifier as _};
use pkcs8::{DecodePrivateKey as _, EncodePrivateKey as _, EncodePublicKey as _, SecretDocument};
use sha2::{Digest as _, Sha256};
use x509_cert::Certificate;
use x509_cert::attr::AttributeTypeAndValue;
use x509_cert::builder::profile::BuilderProfile;
use x509_cert::builder::{Builder as _, CertificateBuilder};
use x509_cert::ext::Extension;
use x509_cert::name::{Name, RdnSequence, RelativeDistinguishedName};
use x509_cert::serial_number::SerialNumber;
use x509_cert::spki::{SubjectPublicKeyInfoOwned, SubjectPublicKeyInfoRef};
use x509_cert::time::{Time, Validity};

use crate::error::Error;

/// ECDSA and RSA (PKCS#1 v1.5), each with SHA-256, as an APK's signature names them.
pub(crate) const ECDSA: u32 = 0x0201;
pub(crate) const RSA: u32 = 0x0103;

/// What a certificate is called in PEM.
const CERTIFICATE: &str = "CERTIFICATE";

/// A private key and its certificate.
pub struct Key {
    pair: Pair,
    certificate: Vec<u8>,
    public: Vec<u8>,
}

enum Pair {
    P256(ecdsa::SigningKey),
    #[cfg(feature = "rsa")]
    Rsa(rsa::pkcs1v15::SigningKey<Sha256>),
}

/// Says whose it is, by the certificate's fingerprint, and nothing of the private key.
impl fmt::Debug for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Key({})", fingerprint(&self.certificate))
    }
}

/// A certificate's SHA-256 in hexadecimal, as `apksigner` prints it.
pub fn fingerprint(certificate: &[u8]) -> String {
    let mut out = String::new();
    for byte in Sha256::digest(certificate) {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

fn bad(what: &str) -> impl Fn(der::Error) -> Error {
    move |why| Error::new(format!("{what}: {why}"))
}

impl Key {
    /// Makes a key of P-256 and a certificate for `name`, good for thirty years from `now` (in seconds since
    /// 1970). Everything secret about it is `random`, which must come from the system's own source.
    ///
    /// # Errors
    /// The random bytes are no key, which chance does not bring about; or a name or a time that a certificate
    /// does not hold.
    pub fn make(name: &str, now: u64, random: &[u8; 48]) -> Result<Key, Error> {
        let (secret, serial) = random.split_at(32);
        let key = ecdsa::SigningKey::from_slice(secret)
            .map_err(|_| Error::new("those random bytes are no key"))?;
        const YEARS: u64 = 30 * 365 * 24 * 60 * 60;
        let time = |at| -> der::Result<Time> {
            let at = DateTime::from_unix_duration(Duration::from_secs(at))?;
            UtcTime::from_date_time(at)
                .map(Time::UtcTime)
                .or(Ok(Time::GeneralTime(at.into())))
        };
        let of = "a certificate's time";
        let validity = Validity::new(
            time(now).map_err(bad(of))?,
            time(now.saturating_add(YEARS)).map_err(bad(of))?,
        );
        // Positive and without a zero before it, which the format has no room for.
        let mut serial = serial.to_vec();
        if let Some(first) = serial.first_mut() {
            *first = *first & 0x7f | 0x40;
        }
        let serial = SerialNumber::new(&serial).map_err(bad("a certificate's number"))?;
        let subject = Subject(named(name).map_err(bad("a certificate's name"))?);
        let public = SubjectPublicKeyInfoOwned::from_key(key.verifying_key())
            .map_err(|_| Error::new("the key has no public half"))?;
        let certificate = CertificateBuilder::new(subject, serial, validity, public)
            .and_then(|b| b.build::<_, ecdsa::DerSignature>(&key))
            .map_err(|e| Error::new(format!("a certificate cannot be made: {e}")))?;
        let certificate = certificate.to_der().map_err(bad("a certificate"))?;
        Key::new(Pair::P256(key), certificate)
    }

    /// Reads a key and its certificate as PEM: a `PRIVATE KEY` (PKCS#8) and a `CERTIFICATE`, in either order.
    /// Of several certificates the first is taken.
    ///
    /// # Errors
    /// One of them is missing or malformed, the certificate is another key's, or the key is of a kind that is
    /// not built in.
    pub fn from_pem(text: &str) -> Result<Key, Error> {
        let mut key = None;
        let mut certificate = None;
        for (at, _) in text.match_indices("-----BEGIN ") {
            let rest = text.get(at..).unwrap_or_default();
            let (_, after) = rest.split_once("-----END ").unwrap_or_default();
            let Some(tail) = after.find("-----").and_then(|e| after.get(e + 5..)) else {
                return Err(Error::new("a PEM block without its end"));
            };
            let block = rest.get(..rest.len() - tail.len()).unwrap_or_default();
            let (label, bytes) =
                pem::decode_vec(block.as_bytes()).map_err(|e| Error::new(format!("PEM: {e}")))?;
            match label {
                "PRIVATE KEY" => {
                    let bytes = SecretDocument::try_from(bytes);
                    key = Some(Pair::read(&bytes.map_err(bad("the private key"))?)?);
                }
                CERTIFICATE if certificate.is_none() => certificate = Some(bytes),
                CERTIFICATE => {}
                other => return Err(Error::new(format!("a `{other}` is not taken here"))),
            }
        }
        let missing = |what| move || Error::new(format!("no `{what}` in it"));
        Key::new(
            key.ok_or_else(missing("PRIVATE KEY"))?,
            certificate.ok_or_else(missing("CERTIFICATE"))?,
        )
    }

    /// The key and its certificate as PEM, which [`Key::from_pem`] reads. The private key is in it as it is,
    /// under no password: keep it where only you can read it, and out of every repository.
    ///
    /// # Errors
    /// None that is known of: what is written was read or made here.
    pub fn to_pem(&self) -> Result<String, Error> {
        let secret = match &self.pair {
            Pair::P256(key) => key.to_pkcs8_pem(LineEnding::LF),
            #[cfg(feature = "rsa")]
            Pair::Rsa(key) => key.to_pkcs8_pem(LineEnding::LF),
        };
        let secret = secret.map_err(|e| Error::new(format!("the private key: {e}")))?;
        let certificate = pem::encode_string(CERTIFICATE, LineEnding::LF, &self.certificate)
            .map_err(|e| Error::new(format!("the certificate: {e}")))?;
        Ok(certificate + secret.as_str())
    }

    /// The certificate, in DER.
    pub fn certificate(&self) -> &[u8] {
        &self.certificate
    }

    /// The certificate's fingerprint: [`fingerprint`].
    pub fn fingerprint(&self) -> String {
        fingerprint(&self.certificate)
    }

    fn new(pair: Pair, certificate: Vec<u8>) -> Result<Key, Error> {
        let public = match &pair {
            Pair::P256(key) => key.verifying_key().to_public_key_der(),
            #[cfg(feature = "rsa")]
            Pair::Rsa(key) => key.as_ref().to_public_key().to_public_key_der(),
        };
        let public = public
            .map_err(|_| Error::new("the key has no public half"))?
            .into_vec();
        if public_key(&certificate)? != public {
            return Err(Error::new("the certificate is another key's"));
        }
        Ok(Key {
            pair,
            certificate,
            public,
        })
    }

    #[cfg(feature = "pkcs12")]
    pub(crate) fn read(key: &SecretDocument, certificate: Vec<u8>) -> Result<Key, Error> {
        Key::new(Pair::read(key)?, certificate)
    }

    /// The public key, in DER, as its certificate has it.
    pub(crate) fn public(&self) -> &[u8] {
        &self.public
    }

    pub(crate) fn algorithm(&self) -> u32 {
        match &self.pair {
            Pair::P256(_) => ECDSA,
            #[cfg(feature = "rsa")]
            Pair::Rsa(_) => RSA,
        }
    }

    pub(crate) fn sign(&self, message: &[u8]) -> Result<Vec<u8>, Error> {
        match &self.pair {
            Pair::P256(key) => {
                let made: Result<ecdsa::DerSignature, _> = key.try_sign(message);
                made.map(|s| s.as_bytes().to_vec())
            }
            #[cfg(feature = "rsa")]
            Pair::Rsa(key) => key.try_sign(message).map(|s| {
                use rsa::signature::SignatureEncoding as _;
                s.to_vec()
            }),
        }
        .map_err(|_| Error::new("the key does not sign"))
    }
}

impl Pair {
    fn read(document: &SecretDocument) -> Result<Pair, Error> {
        const ELLIPTIC: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.10045.2.1");
        const RSA: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.113549.1.1.1");
        let info = pkcs8::PrivateKeyInfoRef::try_from(document.as_bytes())
            .map_err(|e| Error::new(format!("the private key: {e}")))?;
        match info.algorithm.oid {
            ELLIPTIC => ecdsa::SigningKey::from_pkcs8_der(document.as_bytes())
                .map(Pair::P256)
                .map_err(|_| Error::new("the private key is of no curve taken here but P-256")),
            #[cfg(feature = "rsa")]
            RSA => rsa::PrivateKey::from_pkcs8_der(document.as_bytes())
                .map(|key| Pair::Rsa(rsa::pkcs1v15::SigningKey::new(key)))
                .map_err(|_| Error::new("the RSA key is not a whole one")),
            #[cfg(not(feature = "rsa"))]
            RSA => Err(Error::new(
                "an RSA key, and this is built without the feature `rsa`",
            )),
            other => Err(Error::new(format!(
                "a private key of a kind not taken here: {other}"
            ))),
        }
    }
}

/// The public key in a certificate, in DER.
pub(crate) fn public_key(certificate: &[u8]) -> Result<Vec<u8>, Error> {
    let read = Certificate::from_der(certificate).map_err(bad("the certificate"))?;
    let key = read.tbs_certificate().subject_public_key_info();
    key.to_der().map_err(bad("the certificate's key"))
}

/// Whether `signature` over `message` is of the private half of `public`.
pub(crate) fn verify(
    algorithm: u32,
    public: &[u8],
    message: &[u8],
    signature: &[u8],
) -> Result<(), Error> {
    let not = || Error::new("the signature is not of its key");
    match algorithm {
        ECDSA => {
            use p256::pkcs8::DecodePublicKey as _;
            let key = ecdsa::VerifyingKey::from_public_key_der(public)
                .map_err(|_| Error::new("the public key is of no curve taken here but P-256"))?;
            let signature = ecdsa::DerSignature::try_from(signature).map_err(|_| not())?;
            key.verify(message, &signature).map_err(|_| not())
        }
        #[cfg(feature = "rsa")]
        RSA => {
            use rsa::pkcs8::DecodePublicKey as _;
            let key = rsa::PublicKey::from_public_key_der(public)
                .map_err(|_| Error::new("the public key is no RSA key"))?;
            let key = rsa::pkcs1v15::VerifyingKey::<Sha256>::new(key);
            let signature = rsa::pkcs1v15::Signature::try_from(signature).map_err(|_| not())?;
            key.verify(message, &signature).map_err(|_| not())
        }
        #[cfg(not(feature = "rsa"))]
        RSA => Err(Error::new(
            "signed by RSA, and this is built without the feature `rsa`",
        )),
        other => Err(Error::new(format!(
            "signed in a way not taken here: {other:#x}"
        ))),
    }
}

/// A name of one part, the common one.
fn named(name: &str) -> der::Result<Name> {
    const COMMON: ObjectIdentifier = ObjectIdentifier::new_unwrap("2.5.4.3");
    let part = AttributeTypeAndValue {
        oid: COMMON,
        value: Any::new(Tag::Utf8String, name.as_bytes())?,
    };
    let part = RelativeDistinguishedName::try_from(alloc::vec![part])?;
    let mut all = RdnSequence::default();
    all.push(part);
    Name::from_der(&all.to_der()?)
}

/// What a certificate that signs an app says: a name, signed by itself, and nothing more.
struct Subject(Name);

impl BuilderProfile for Subject {
    fn get_issuer(&self, subject: &Name) -> Name {
        subject.clone()
    }

    fn get_subject(&self) -> Name {
        self.0.clone()
    }

    fn build_extensions(
        &self,
        _: SubjectPublicKeyInfoRef<'_>,
        _: SubjectPublicKeyInfoRef<'_>,
        _: &x509_cert::TbsCertificate,
    ) -> x509_cert::builder::Result<Vec<Extension>> {
        Ok(Vec::new())
    }
}
