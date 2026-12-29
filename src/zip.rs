// A ZIP file whose parts are stored as they are, which EPUB and Word both allow.
use std::{borrow::Cow, io};

// CRC-32 as ZIP counts it, a byte at a time.
const TABLE: [u32; 256] = {
    let mut table = [0; 256];
    let mut byte = 0;
    while byte < 256 {
        let mut value = byte as u32;
        let mut bit = 0;
        while bit < 8 {
            value = (value >> 1) ^ (0xedb8_8320 * (value & 1));
            bit += 1;
        }
        table[byte] = value;
        byte += 1;
    }
    table
};
fn crc(data: &[u8]) -> u32 {
    !data.iter().fold(!0, |crc, byte| {
        (crc >> 8) ^ TABLE[usize::from(crc as u8 ^ byte)]
    })
}
fn small(n: usize) -> io::Result<u16> {
    u16::try_from(n).map_err(|_| io::Error::other("The book has too many parts for one file."))
}
fn long(n: usize) -> io::Result<u32> {
    u32::try_from(n).map_err(|_| io::Error::other("The book is too large for one file."))
}
// What the header before a part and its line in the directory both say.
fn about(name: &str, body: &[u8]) -> io::Result<Vec<u8>> {
    let size = long(body.len())?.to_le_bytes();
    let mut out = Vec::new();
    // Version 2.0, names in UTF-8, stored, at midnight on 1 January 1980.
    for field in [20_u16, 0x800, 0, 0, 0x21] {
        out.extend(field.to_le_bytes());
    }
    out.extend(crc(body).to_le_bytes());
    out.extend(size);
    out.extend(size);
    out.extend(small(name.len())?.to_le_bytes());
    // No extra fields.
    out.extend([0; 2]);
    Ok(out)
}
// The parts in the order given.
pub fn pack(parts: &[(String, Cow<'_, [u8]>)]) -> io::Result<Vec<u8>> {
    let count = small(parts.len())?.to_le_bytes();
    let (mut out, mut list) = (Vec::new(), Vec::new());
    for (name, body) in parts {
        let about = about(name, body)?;
        let at = long(out.len())?;
        out.extend(b"PK\x03\x04");
        out.extend(&about);
        out.extend(name.as_bytes());
        out.extend(&body[..]);
        list.extend(b"PK\x01\x02");
        list.extend(20_u16.to_le_bytes());
        list.extend(&about);
        // No comment, on the first disk, and nothing about the file it came from.
        list.extend([0; 10]);
        list.extend(at.to_le_bytes());
        list.extend(name.as_bytes());
    }
    let start = long(out.len())?.to_le_bytes();
    let size = long(list.len())?.to_le_bytes();
    out.append(&mut list);
    out.extend(b"PK\x05\x06\0\0\0\0");
    out.extend(count);
    out.extend(count);
    out.extend(size);
    out.extend(start);
    out.extend([0; 2]);
    Ok(out)
}
#[cfg(test)]
#[path = "zip_tests.rs"]
pub(crate) mod tests;
