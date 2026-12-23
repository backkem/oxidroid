//! What is signed is found to be signed, by its own key and no other, and nothing in it can be changed.
#![cfg(feature = "sign")]

use oxidroid_apk::{Entry, Key, Resources, Signed, read, sign, write};
use sha2::{Digest as _, Sha256};

/// A key of made-up chance, as nobody should make one.
fn key(seed: u8) -> Key {
    Key::make("A maker, with \"quotes\"", 1_700_000_000, &[seed; 48]).unwrap()
}

fn apk() -> Vec<u8> {
    let library = vec![7; 2_500_000];
    let entry = |name, data| Entry { name, data };
    write(&[
        entry(
            "AndroidManifest.xml",
            b"not one, which a signature does not mind",
        ),
        entry("lib/arm64-v8a/libx.so", &library),
    ])
    .unwrap()
}

#[test]
fn signed_by_a_key_under_both_schemes() {
    let (apk, key) = (apk(), key(1));
    let signed = sign(&apk, &key).unwrap();
    let found = Signed::check(&signed).unwrap();
    assert_eq!(found.schemes, [2, 3]);
    assert_eq!(found.certificate, key.certificate());
    assert_eq!(found.fingerprint(), key.fingerprint());
    // The entries are where they were, and the zip is one still.
    assert_eq!(read(&apk).unwrap(), read(&signed).unwrap());
    assert!(Signed::check(&apk).is_err());
}

#[test]
fn the_same_bytes_each_time_and_a_new_signature_instead_of_the_old() {
    let apk = apk();
    let once = sign(&apk, &key(1)).unwrap();
    assert_eq!(once, sign(&apk, &key(1)).unwrap());
    let twice = sign(&once, &key(2)).unwrap();
    assert_eq!(twice, sign(&apk, &key(2)).unwrap());
}

/// A whole APK by its hash: the same one on every system and in every version, until its form is
/// changed on purpose.
#[test]
fn the_same_bytes_on_every_system() {
    let packed = Resources::new()
        .pack(
            "<manifest xmlns:android='http://schemas.android.com/apk/res/android' package='org.example.same'>
               <uses-sdk android:minSdkVersion='30'/>
               <application android:hasCode='false' android:label='Same'/>
             </manifest>",
        )
        .unwrap();
    let entry = |name, data| Entry { name, data };
    let apk = write(&[
        entry("AndroidManifest.xml", &packed.manifest),
        entry("resources.arsc", &packed.table),
        entry("lib/arm64-v8a/libx.so", &[7; 100_000]),
    ])
    .unwrap();
    let signed = sign(&apk, &key(1)).unwrap();
    let hash: String = Sha256::digest(&signed)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(
        hash,
        "15f3d806b4a074133f4512253ba5d4ec0472f513b736e63c4b765d1ded5a1b4b"
    );
}

#[test]
fn no_byte_can_be_changed() {
    let signed = sign(&apk(), &key(1)).unwrap();
    let entries = 2_520_000;
    // Some of the entries' bytes; and each of the signature's, the directory's and the end's.
    let places = (0..entries).step_by(99_991).chain(entries..signed.len());
    let mut kept = Vec::new();
    for at in places {
        let mut other = signed.clone();
        other[at] ^= 1;
        if Signed::check(&other).is_ok() {
            kept.push(at);
        }
        if at >= entries && at % 7 == 0 {
            assert!(Signed::check(&signed[..at]).is_err(), "cut at {at}");
        }
    }
    assert_eq!(kept, [], "of {}", signed.len());
}

#[test]
fn a_key_is_read_back() {
    let made = key(3);
    let text = made.to_pem().unwrap();
    assert_eq!(text.matches("-----BEGIN ").count(), 2);
    let read = Key::from_pem(&text.replace('\n', "\r\n")).unwrap();
    assert_eq!(read.certificate(), made.certificate());
    assert_eq!(sign(&apk(), &read).unwrap(), sign(&apk(), &made).unwrap());
    assert_eq!(format!("{made:?}"), format!("Key({})", made.fingerprint()));
}

#[test]
fn a_key_that_is_not_whole_is_refused_in_words() {
    let (one, other) = (key(1).to_pem().unwrap(), key(2).to_pem().unwrap());
    let half = |text: &str, which: usize| {
        let at = text.rfind("-----BEGIN ").unwrap();
        [&text[..at], &text[at..]][which].to_owned()
    };
    for (text, why) in [
        (half(&one, 0), "no `PRIVATE KEY` in it"),
        (half(&one, 1), "no `CERTIFICATE` in it"),
        (
            half(&one, 0) + &half(&other, 1),
            "the certificate is another key's",
        ),
        (
            "-----BEGIN CERTIFICATE-----\n".into(),
            "a PEM block without its end",
        ),
        (String::new(), "no `PRIVATE KEY` in it"),
    ] {
        assert_eq!(Key::from_pem(&text).unwrap_err().why, why);
    }
}

/// Stores made for this test by `keytool -genkeypair -storetype PKCS12`, with the password `example`.
#[cfg(feature = "pkcs12")]
mod stores {
    use super::{Key, Signed, apk, sign};

    const P256: &[u8] = include_bytes!("keys/p256.p12");
    const RSA: &[u8] = include_bytes!("keys/rsa.p12");

    fn signs(store: &[u8]) {
        let key = Key::from_pkcs12(store, "example").unwrap();
        let signed = sign(&apk(), &key).unwrap();
        assert_eq!(
            Signed::check(&signed).unwrap().certificate,
            key.certificate()
        );
        let again = Key::from_pem(&key.to_pem().unwrap()).unwrap();
        assert_eq!(sign(&apk(), &again).unwrap(), signed);
    }

    #[test]
    fn a_store_opens_by_its_password_alone() {
        signs(P256);
        let why = Key::from_pkcs12(P256, "Example").unwrap_err().why;
        assert_eq!(why, "the password does not open the store");
        for cut in 0..P256.len() {
            assert!(Key::from_pkcs12(&P256[..cut], "example").is_err());
        }
    }

    #[test]
    fn an_rsa_key_signs_where_it_is_built_in() {
        if cfg!(feature = "rsa") {
            signs(RSA);
        } else {
            let why = Key::from_pkcs12(RSA, "example").unwrap_err().why;
            assert_eq!(
                why,
                "an RSA key, and this is built without the feature `rsa`"
            );
        }
    }
}
