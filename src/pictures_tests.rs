use super::*;
use image::{ImageBuffer, ImageFormat, Rgb, Rgba};
use std::fs;

const RED: [u8; 3] = [200, 0, 0];
const BLUE: [u8; 3] = [0, 0, 200];

// A picture of the size given, coloured by place, saved as the type given.
fn made(path: &Path, format: ImageFormat, size: (u32, u32), at: impl Fn(u32, u32) -> [u8; 3]) {
    let picture = ImageBuffer::from_fn(size.0, size.1, |x, y| Rgb(at(x, y)));
    picture.save_with_format(path, format).unwrap();
}
fn pixel(pixels: &[u8], width: u32, x: u32, y: u32) -> [u8; 4] {
    let at = ((y * width + x) * 4) as usize;
    pixels[at..at + 4].try_into().unwrap()
}
// Near enough, as JPEG does not keep a colour exactly.
fn near(found: [u8; 4], wanted: [u8; 3]) -> bool {
    let close = (0..3).all(|i| found[i].abs_diff(wanted[i]) < 16);
    close && found[3] == 255
}

#[test]
fn a_picture_fills_the_cover() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("a.png");
    made(&file, ImageFormat::Png, (400, 100), |x, _| {
        if (133..267).contains(&x) { RED } else { BLUE }
    });
    let pixels = read(&file, 142, 204).unwrap();
    assert_eq!(pixels.len(), 142 * 204 * 4);
    assert!(pixels.chunks(4).all(|p| near(p.try_into().unwrap(), RED)));
}
#[test]
fn a_see_through_picture_lies_on_the_dark_ground() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("a.png");
    let clear = ImageBuffer::from_pixel(10, 10, Rgba([200u8, 0, 0, 0]));
    clear.save(&file).unwrap();
    let pixels = read(&file, 5, 5).unwrap();
    assert!(pixels.chunks(4).all(|p| p == [29, 29, 29, 255]));
}
#[test]
fn png_jpeg_and_webp_are_read() {
    let dir = tempfile::tempdir().unwrap();
    for (name, format, kind) in [
        ("a.png", ImageFormat::Png, "png"),
        ("a.jpg", ImageFormat::Jpeg, "jpg"),
        ("a.webp", ImageFormat::WebP, "webp"),
    ] {
        let file = dir.path().join(name);
        made(&file, format, (30, 40), |_, _| RED);
        assert_eq!(check(&file), Ok(kind), "{name}");
        assert!(near(pixel(&read(&file, 15, 20).unwrap(), 15, 7, 7), RED));
    }
}
#[test]
fn the_contents_decide_the_type() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("a.jpg");
    made(&file, ImageFormat::Png, (10, 10), |_, _| RED);
    assert_eq!(check(&file), Ok("png"));
    for contents in ["not a picture", "GIF89a\x01\0\x01\0\0\0\0;", ""] {
        fs::write(&file, contents).unwrap();
        assert_eq!(check(&file), Err(Refused::NotAPicture), "{contents:?}");
        assert_eq!(read(&file, 5, 5), Err(Refused::NotAPicture));
    }
    // A header with nothing after it.
    made(&file, ImageFormat::Png, (10, 10), |_, _| RED);
    let whole = fs::read(&file).unwrap();
    fs::write(&file, &whole[..whole.len() - 20]).unwrap();
    assert_eq!(read(&file, 5, 5), Err(Refused::NotAPicture));
}
fn chunk(name: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let mut crc = !0u32;
    for byte in name.iter().chain(data) {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xEDB8_8320 & (crc & 1).wrapping_neg());
        }
    }
    let mut all = (data.len() as u32).to_be_bytes().to_vec();
    all.extend(name);
    all.extend(data);
    all.extend((!crc).to_be_bytes());
    all
}
#[test]
fn large_files_are_refused_unread() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("a.png");
    let long = fs::File::create(&file).unwrap();
    long.set_len(30 * 1024 * 1024 + 1).unwrap();
    drop(long);
    assert_eq!(check(&file), Err(Refused::TooLarge));
    // A small file that says it is 8000 by 6000.
    let mut header = 8000u32.to_be_bytes().to_vec();
    header.extend(6000u32.to_be_bytes());
    header.extend([8, 2, 0, 0, 0]);
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    png.extend(chunk(b"IHDR", &header));
    png.extend(chunk(b"IDAT", &[]));
    fs::write(&file, png).unwrap();
    assert_eq!(check(&file), Err(Refused::TooLarge));
    assert_eq!(read(&file, 5, 5), Err(Refused::TooLarge));
}
#[test]
fn a_turned_photo_stands_upright() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("a.jpg");
    made(&file, ImageFormat::Jpeg, (40, 20), |x, _| {
        if x < 20 { RED } else { BLUE }
    });
    // An EXIF note that the camera was held on its side.
    let exif = b"Exif\0\0MM\0*\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\0\0\0\0";
    let plain = fs::read(&file).unwrap();
    let mut turned = plain[..2].to_vec();
    turned.extend([0xFF, 0xE1, 0, exif.len() as u8 + 2]);
    turned.extend(exif);
    turned.extend(&plain[2..]);
    fs::write(&file, turned).unwrap();
    let pixels = read(&file, 20, 40).unwrap();
    assert!(near(pixel(&pixels, 20, 10, 5), RED));
    assert!(near(pixel(&pixels, 20, 10, 35), BLUE));
}
#[test]
fn a_missing_or_cloud_file_says_which() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(check(&dir.path().join("a.png")), Err(Refused::Missing));
    assert_eq!(check(dir.path()), Err(Refused::NotAPicture));
    // The stand-in that iCloud leaves, on any system.
    let away = dir.path().join(".a.png.icloud");
    fs::write(&away, "x").unwrap();
    assert_eq!(check(&away), Err(Refused::Cloud));
    for refused in [
        Refused::Missing,
        Refused::Cloud,
        Refused::TooLarge,
        Refused::NotAPicture,
    ] {
        assert!(refused.to_string().ends_with('.'));
    }
}
