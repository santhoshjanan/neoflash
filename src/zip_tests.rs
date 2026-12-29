use super::*;
use std::borrow::Cow;

fn number(data: &[u8], at: usize, size: usize) -> usize {
    let bytes = data[at..at + size].iter().rev();
    bytes.fold(0, |all, byte| all << 8 | usize::from(*byte))
}
// The parts of a stored ZIP file, read from its directory at the end.
pub(crate) fn unpack(data: &[u8]) -> Vec<(String, Vec<u8>)> {
    let end = data.len() - 22;
    assert_eq!(&data[end..end + 4], b"PK\x05\x06");
    let count = number(data, end + 10, 2);
    let mut at = number(data, end + 16, 4);
    assert_eq!(at + number(data, end + 12, 4), end);
    (0..count)
        .map(|_| {
            assert_eq!(&data[at..at + 4], b"PK\x01\x02");
            let size = number(data, at + 24, 4);
            let name = number(data, at + 28, 2);
            let local = number(data, at + 42, 4);
            let title = String::from_utf8(data[at + 46..at + 46 + name].to_vec()).unwrap();
            assert_eq!(&data[local..local + 4], b"PK\x03\x04");
            // Stored, in UTF-8, dated 1 January 1980, without extra fields.
            assert_eq!(number(data, local + 6, 2), 0x800);
            assert_eq!(number(data, local + 8, 2), 0);
            assert_eq!(number(data, local + 10, 4), 0x0021_0000);
            assert_eq!(data[local + 14..local + 26], data[at + 16..at + 28]);
            assert_eq!(number(data, local + 26, 4), name);
            let start = local + 30 + name;
            let body = data[start..start + size].to_vec();
            assert_eq!(number(data, at + 16, 4), crc(&body) as usize, "{title}");
            at += 46 + name;
            (title, body)
        })
        .collect()
}

#[test]
fn a_zip_is_read_by_others() {
    assert_eq!(crc(b""), 0);
    assert_eq!(crc(b"123456789"), 0xcbf4_3926);
    assert_eq!(
        crc(b"The quick brown fox jumps over the lazy dog"),
        0x414f_a339
    );
    let parts: [(String, Cow<[u8]>); 3] = [
        ("mimetype".into(), Cow::Borrowed(b"text")),
        ("മഴ/a.txt".into(), Cow::Owned(vec![7; 70_000])),
        ("empty".into(), Cow::Borrowed(b"")),
    ];
    let data = pack(&parts).unwrap();
    let found = unpack(&data);
    assert_eq!(found.len(), 3);
    for ((name, body), (wanted, given)) in found.iter().zip(&parts) {
        assert_eq!((name, &body[..]), (wanted, &given[..]));
    }
    // Each part has 30 and 46 bytes of headers and its name twice.
    let names: usize = parts.iter().map(|(name, _)| name.len()).sum();
    assert_eq!(data.len(), 3 * 76 + 2 * names + 70_004 + 22);
}
#[test]
fn too_many_parts_are_refused() {
    let part = |n: usize| (n.to_string(), Cow::Borrowed(&b""[..]));
    let mut parts: Vec<_> = (0..65_535).map(part).collect();
    assert!(pack(&parts).is_ok());
    parts.push(part(65_535));
    assert!(pack(&parts).is_err());
}
