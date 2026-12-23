//! An APK's signature: Android's schemes 2 and 3, a block of its own between the zip's entries and its
//! directory. (Scheme 1, files within the zip, is for Android before 7, and is not written.)

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use sha2::{Digest as _, Sha256};

use crate::bytes::Bytes;
use crate::error::Error;
use crate::key::{self, Key};
use crate::zip::{self, Directory};

const MAGIC: &[u8; 16] = b"APK Sig Block 42";
const V2: u32 = 0x7109_871a;
const V3: u32 = 0xf053_68c0;
/// Said in scheme 2's block: there is one of a later scheme, whose number is the value. Whoever takes that
/// one out is found out by it.
const STRIPPED: u32 = 0xbeef_f00d;
/// The first Android that reads scheme 3.
const SINCE: u32 = 28;
/// What the digest is taken of, piece by piece.
const PIECE: usize = 1 << 20;

/// The APK with a signature by `key`, under schemes 2 and 3. One it has already gives way to it.
///
/// # Errors
/// It is no zip, or the key does not sign.
pub fn sign(apk: &[u8], key: &Key) -> Result<Vec<u8>, Error> {
    let parts = Parts::of(apk)?;
    let digest = parts.digest();

    let mut block = Vec::new();
    for scheme in [2, 3] {
        let mut signed = Vec::new();
        let mut one = Vec::new();
        one.u32(key.algorithm());
        one.counted(&digest);
        signed.counted(&counted(&one));
        signed.counted(&counted(key.certificate()));
        let mut levels = Vec::new();
        if scheme == 2 {
            let mut attribute = Vec::new();
            attribute.u32(STRIPPED);
            attribute.u32(3u32);
            signed.counted(&counted(&attribute));
        } else {
            // From which Android to which this signer is the one: to the last there will be.
            levels.u32(SINCE);
            levels.u32(i32::MAX);
            signed.extend_from_slice(&levels);
            signed.counted(&[]);
        }
        let mut signature = Vec::new();
        signature.u32(key.algorithm());
        signature.counted(&key.sign(&signed)?);

        let mut signer = Vec::new();
        signer.counted(&signed);
        signer.extend_from_slice(&levels);
        signer.counted(&counted(&signature));
        signer.counted(key.public());
        let signers = counted(&counted(&signer));
        block.u64(signers.len() + 4);
        block.u32(if scheme == 2 { V2 } else { V3 });
        block.extend_from_slice(&signers);
    }

    // Its length, without the number itself, before it and after it.
    let long = block.len() + 8 + MAGIC.len();
    let mut out = Vec::with_capacity(apk.len() + long + 8);
    out.extend_from_slice(parts.entries);
    out.u64(long);
    out.extend_from_slice(&block);
    out.u64(long);
    out.extend_from_slice(MAGIC);
    let directory = u32::try_from(out.len()).map_err(|_| Error::new("the APK is too large"))?;
    out.extend_from_slice(parts.directory);
    out.extend_from_slice(&zip::end_at(parts.end, directory));
    Ok(out)
}

/// What an APK's signature says, once it is found to be of the APK.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Signed {
    /// The schemes it is signed under: 2, 3 or both.
    pub schemes: Vec<u8>,
    /// The signer's certificate, in DER, the same under each.
    pub certificate: Vec<u8>,
}

impl Signed {
    /// The certificate's fingerprint: [`crate::fingerprint`].
    pub fn fingerprint(&self) -> String {
        key::fingerprint(&self.certificate)
    }

    /// Checks an APK's signature, under each of the two schemes that is there, as Android would for one
    /// signer who never changed the key.
    ///
    /// # Errors
    /// It is not signed; a signature is not of the APK or not of its certificate; or it is of a kind that
    /// is not taken here: several signers, a changed key, an algorithm that is not built in.
    pub fn check(apk: &[u8]) -> Result<Signed, Error> {
        let parts = Parts::of(apk)?;
        let digest = parts.digest();
        let mut found: Option<Signed> = None;
        for (id, scheme) in [(V2, 2), (V3, 3)] {
            let Some(value) = parts.value(id)? else {
                continue;
            };
            let certificate = signer(value, scheme, &digest)
                .map_err(|e| Error::new(format!("scheme {scheme}: {}", e.why)))?;
            let all = found.get_or_insert(Signed {
                schemes: Vec::new(),
                certificate: certificate.to_vec(),
            });
            if all.certificate != certificate {
                return Err(Error::new("the two schemes are of two signers"));
            }
            all.schemes.push(scheme);
        }
        found.ok_or_else(|| Error::new("not signed under scheme 2 or 3"))
    }
}

/// The certificate of the one signer in a scheme's block, once its signature is checked.
fn signer<'a>(block: &'a [u8], scheme: u8, digest: &[u8]) -> Result<&'a [u8], Error> {
    let mut signers = Reader(block).sequence()?;
    let mut one = signers.sequence()?;
    signers.done()?;
    let signed = one.counted()?;
    let levels = if scheme == 3 { one.take(8)? } else { &[] };
    let mut signatures = one.sequence()?;
    let public = one.counted()?;
    one.done()?;

    // The strongest that is known here; there is one of each kind of key, so any will do.
    let mut said = Vec::new();
    let mut good = false;
    while !signatures.0.is_empty() {
        let mut signature = signatures.sequence()?;
        let algorithm = signature.u32()?;
        said.push(algorithm);
        if matches!(algorithm, key::ECDSA | key::RSA) {
            key::verify(algorithm, public, signed, signature.counted()?)?;
            good = true;
        }
    }
    if !good {
        return Err(Error::new("signed in no way taken here"));
    }

    let mut signed = Reader(signed);
    let mut digests = signed.sequence()?;
    let mut certificates = signed.sequence()?;
    let mut of = Vec::new();
    while !digests.0.is_empty() {
        let mut one = digests.sequence()?;
        let algorithm = one.u32()?;
        of.push(algorithm);
        if matches!(algorithm, key::ECDSA | key::RSA) && one.counted()? != digest {
            return Err(Error::new("the APK is not what was signed"));
        }
    }
    if of != said {
        return Err(Error::new("a signature was put in or taken out"));
    }
    if scheme == 3 && signed.take(8)? != levels {
        return Err(Error::new("it says two ranges of Android"));
    }
    let certificate = certificates.counted()?;
    if key::public_key(certificate)? != public {
        return Err(Error::new("the certificate is another key's"));
    }
    let mut attributes = signed.sequence()?;
    while !attributes.0.is_empty() {
        let id = attributes.sequence()?.u32()?;
        // The keys it had before.
        if id == 0x3ba0_6f8c {
            return Err(Error::new("a changed key is not taken here"));
        }
    }
    Ok(certificate)
}

/// An APK in the parts its signature speaks of.
struct Parts<'a> {
    entries: &'a [u8],
    /// The pairs in the signature's block; empty if there is none.
    block: &'a [u8],
    directory: &'a [u8],
    end: &'a [u8],
}

impl<'a> Parts<'a> {
    fn of(apk: &'a [u8]) -> Result<Parts<'a>, Error> {
        let Directory { at, end } = Directory::find(apk)?;
        let cut = || Error::new("the zip is cut short");
        let (before, rest) = apk.split_at_checked(at).ok_or_else(cut)?;
        let (directory, end) = rest.split_at_checked(end - at).ok_or_else(cut)?;
        let mut entries = before;
        let mut block: &[u8] = &[];
        if let Some(rest) = before.strip_suffix(MAGIC) {
            let wrong = || Error::new("the signature's block says two lengths, or one too long");
            let (rest, long) = rest.split_last_chunk::<8>().ok_or_else(wrong)?;
            let inside = usize::try_from(u64::from_le_bytes(*long))
                .ok()
                .and_then(|long| long.checked_sub(8 + MAGIC.len()))
                .and_then(|inside| rest.len().checked_sub(inside))
                .ok_or_else(wrong)?;
            let (rest, pairs) = rest.split_at_checked(inside).ok_or_else(wrong)?;
            entries = rest.strip_suffix(long).ok_or_else(wrong)?;
            block = pairs;
        }
        Ok(Parts {
            entries,
            block,
            directory,
            end,
        })
    }

    /// The value of the first pair with this number.
    fn value(&self, id: u32) -> Result<Option<&'a [u8]>, Error> {
        let mut pairs = Reader(self.block);
        while !pairs.0.is_empty() {
            let long: [u8; 8] = pairs.take(8)?.try_into().unwrap_or_default();
            let long = usize::try_from(u64::from_le_bytes(long));
            let mut pair = Reader(pairs.take(long.map_err(|_| short())?)?);
            if pair.u32()? == id {
                return Ok(Some(pair.0));
            }
        }
        Ok(None)
    }

    /// The digest of everything but the signature: of the digests of its pieces. The zip's end is taken as it
    /// would be without a signature, its directory right after the entries.
    fn digest(&self) -> Vec<u8> {
        let place = u32::try_from(self.entries.len()).unwrap_or(u32::MAX);
        let end = zip::end_at(self.end, place);
        let pieces = [self.entries, self.directory, &end]
            .into_iter()
            .flat_map(|part| part.chunks(PIECE));
        let mut count = 0u32;
        let mut all = Vec::new();
        for piece in pieces {
            let mut one = Sha256::new();
            one.update([0xa5]);
            one.update((piece.len() as u32).to_le_bytes());
            one.update(piece);
            all.extend_from_slice(&one.finalize());
            count += 1;
        }
        let mut whole = Sha256::new();
        whole.update([0x5a]);
        whole.update(count.to_le_bytes());
        whole.update(&all);
        whole.finalize().to_vec()
    }
}

fn counted(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len() + 4);
    out.counted(bytes);
    out
}

fn short() -> Error {
    Error::new("the signature is cut short")
}

/// Bytes read from the start on.
struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, long: usize) -> Result<&'a [u8], Error> {
        let (taken, rest) = self.0.split_at_checked(long).ok_or_else(short)?;
        self.0 = rest;
        Ok(taken)
    }

    fn u32(&mut self) -> Result<u32, Error> {
        let bytes: [u8; 4] = self.take(4)?.try_into().map_err(|_| short())?;
        Ok(u32::from_le_bytes(bytes))
    }

    /// What follows its own length.
    fn counted(&mut self) -> Result<&'a [u8], Error> {
        let long = usize::try_from(self.u32()?).map_err(|_| short())?;
        self.take(long)
    }

    fn sequence(&mut self) -> Result<Reader<'a>, Error> {
        self.counted().map(Reader)
    }

    fn done(&self) -> Result<(), Error> {
        match self.0 {
            [] => Ok(()),
            _ => Err(Error::new(
                "more than one signer, or more than a signer says",
            )),
        }
    }
}
