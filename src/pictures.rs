// A writer's own cover picture: what may be read, and its pixels at cover size.
// This knows nothing of books or the interface.
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader};
use std::{fmt, fs, io, path::Path};

const BYTES: u64 = 30 * 1024 * 1024;
const PIXELS: u64 = 40_000_000;
// NEO's dark ground, under a picture that can be seen through.
const GROUND: u32 = 29;

#[derive(Debug, PartialEq, Eq)]
pub enum Refused {
    Missing,
    Cloud,
    TooLarge,
    NotAPicture,
}
impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Refused::Missing => "The picture was not found.",
            Refused::Cloud => "The picture is only in the cloud. Download it first.",
            Refused::TooLarge => "The picture is larger than 30 MB or 40 million pixels.",
            Refused::NotAPicture => "The file is not a PNG, JPEG or WebP picture.",
        })
    }
}

// The file's size, type and dimensions, without unpacking it.
fn open(path: &Path) -> Result<(impl ImageDecoder, &'static str), Refused> {
    let data = fs::metadata(path).map_err(|error| match error.kind() {
        io::ErrorKind::NotFound => Refused::Missing,
        _ => Refused::NotAPicture,
    })?;
    // Reading a file that is away would fetch it.
    if crate::import::in_cloud(path, &data) {
        return Err(Refused::Cloud);
    }
    if !data.is_file() {
        return Err(Refused::NotAPicture);
    }
    if data.len() > BYTES {
        return Err(Refused::TooLarge);
    }
    let reader = ImageReader::open(path).and_then(ImageReader::with_guessed_format);
    let reader = reader.map_err(|_| Refused::NotAPicture)?;
    let kind = match reader.format() {
        Some(ImageFormat::Png) => "png",
        Some(ImageFormat::Jpeg) => "jpg",
        Some(ImageFormat::WebP) => "webp",
        _ => return Err(Refused::NotAPicture),
    };
    let decoder = reader.into_decoder().map_err(|_| Refused::NotAPicture)?;
    let (width, height) = decoder.dimensions();
    if u64::from(width) * u64::from(height) > PIXELS {
        return Err(Refused::TooLarge);
    }
    Ok((decoder, kind))
}

// Asked before a chosen file is taken. It gives the ending of its type.
// Nothing chooses one until Task 86.
#[cfg_attr(not(test), allow(dead_code))]
pub fn check(path: &Path) -> Result<&'static str, Refused> {
    open(path).map(|(_, kind)| kind)
}

// Opaque RGBA of the size asked: the picture fills it and is trimmed evenly.
pub fn read(path: &Path, width: u32, height: u32) -> Result<Vec<u8>, Refused> {
    let (mut decoder, _) = open(path)?;
    // How a camera says the photo is to be turned.
    let turn = decoder.orientation().ok();
    let mut picture = DynamicImage::from_decoder(decoder).map_err(|_| Refused::NotAPicture)?;
    if let Some(turn) = turn {
        picture.apply_orientation(turn);
    }
    let (w, h) = (u64::from(picture.width()), u64::from(picture.height()));
    let (wide, tall) = (u64::from(width), u64::from(height));
    // The largest part with the cover's shape.
    let part_w = w.min(h * wide / tall).max(1) as u32;
    let part_h = h.min(w * tall / wide).max(1) as u32;
    let (x, y) = ((w as u32 - part_w) / 2, (h as u32 - part_h) / 2);
    let small = picture.crop_imm(x, y, part_w, part_h);
    drop(picture);
    let mut pixels = small.thumbnail_exact(width, height).into_rgba8().into_raw();
    for pixel in pixels.as_chunks_mut::<4>().0 {
        let alpha = u32::from(pixel[3]);
        for channel in &mut pixel[..3] {
            *channel = ((u32::from(*channel) * alpha + GROUND * (255 - alpha)) / 255) as u8;
        }
        pixel[3] = 255;
    }
    Ok(pixels)
}

#[cfg(test)]
#[path = "pictures_tests.rs"]
mod tests;
