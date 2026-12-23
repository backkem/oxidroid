use super::*;
use alloc::vec;

fn sample() -> Vec<u8> {
    let dex = vec![7u8; 1001];
    let lib = vec![0x7fu8; 70_000];
    write(&[
        Entry {
            name: "classes.dex",
            data: &dex,
        },
        Entry {
            name: "lib/arm64-v8a/libx.so",
            data: &lib,
        },
        Entry {
            name: "assets/a",
            data: b"abc",
        },
    ])
    .unwrap()
}

#[test]
fn crc32_matches_its_published_check_values() {
    assert_eq!(crc32(b""), 0);
    assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
    assert_eq!(
        crc32(b"The quick brown fox jumps over the lazy dog"),
        0x414f_a339
    );
}

#[test]
fn what_is_written_reads_back_in_order() {
    let zip = sample();
    let entries = read(&zip).unwrap();
    let names: Vec<&str> = entries.iter().map(|e| e.name).collect();
    assert_eq!(names, ["classes.dex", "lib/arm64-v8a/libx.so", "assets/a"]);
    assert_eq!(entries[0].data, &[7u8; 1001][..]);
    assert_eq!(entries[1].data.len(), 70_000);
    assert_eq!(entries[2].data, b"abc");
}

#[test]
fn libraries_start_on_16_kib_and_the_rest_on_4_bytes() {
    let zip = sample();
    for e in read(&zip).unwrap() {
        assert_eq!(e.offset % alignment(e.name), 0, "{}", e.name);
    }
    assert_eq!(alignment("lib/arm64-v8a/libx.so"), LIBRARY_ALIGN);
    assert_eq!(alignment("classes.dex"), OTHER_ALIGN);
    // Every padding length works: shift a library by each name length up to an alignment.
    for n in 1..64 {
        let name = alloc::format!("lib/arm64-v8a/lib{}.so", "x".repeat(n));
        let zip = write(&[
            Entry {
                name: "a",
                data: &[1; 3],
            },
            Entry {
                name: &name,
                data: &[2; 5],
            },
        ])
        .unwrap();
        let e = &read(&zip).unwrap()[1];
        assert_eq!(e.offset % LIBRARY_ALIGN, 0, "{name}");
    }
}

#[test]
fn the_same_entries_give_the_same_bytes() {
    assert_eq!(sample(), sample());
}

#[test]
fn entries_are_stored_with_the_zip_epoch() {
    let zip = sample();
    // The first local header: version 1.0, no flags, stored, time 0, 1980-01-01.
    assert_eq!(&zip[..4], b"PK\x03\x04");
    assert_eq!(&zip[4..14], &[10, 0, 0, 0, 0, 0, 0, 0, 0x21, 0]);
}

#[test]
fn duplicates_and_damage_are_refused() {
    assert_eq!(
        write(&[
            Entry {
                name: "a",
                data: b"1"
            },
            Entry {
                name: "a",
                data: b"2"
            }
        ]),
        Err(Error::new("two entries are called a"))
    );
    let zip = sample();
    let entries = read(&zip).unwrap();
    let mut flipped = zip.clone();
    flipped[entries[2].offset] ^= 1;
    assert_eq!(
        read(&flipped),
        Err(Error::new("the zip: a CRC that does not match"))
    );
    assert!(read(&zip[..zip.len() - 1]).is_err());
    for cut in [0, 10, 100, zip.len() / 2] {
        let _ = read(&zip[..cut]);
    }
}
