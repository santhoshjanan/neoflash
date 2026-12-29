use super::*;
use std::collections::HashMap;

// One seed that each style is picked for.
fn one_of_each() -> Vec<(Style, String)> {
    let mut found = HashMap::new();
    for n in 0..200 {
        let seed = format!("book-{n}");
        found.entry(style(&seed)).or_insert(seed);
    }
    let mut found: Vec<_> = found.into_iter().collect();
    found.sort_by(|a, b| a.1.cmp(&b.1));
    found
}
// The picture at half the size, each pixel the average of four.
fn halved(big: &[u8], width: usize, height: usize) -> Vec<u8> {
    let mut out = Vec::new();
    for y in 0..height {
        for x in 0..width {
            for c in 0..4 {
                let at = |dx: usize, dy: usize| {
                    u16::from(big[((2 * y + dy) * 2 * width + 2 * x + dx) * 4 + c])
                };
                out.push(((at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1)) / 4) as u8);
            }
        }
    }
    out
}

#[test]
fn the_seed_hash_is_fnv1a() {
    assert_eq!(style(""), Style::Hills);
    assert_eq!(style("a"), Style::Lamp);
}
#[test]
fn a_seed_always_paints_the_same_picture() {
    let first = paint("book-rain", 142, 204);
    assert_eq!(first, paint("book-rain", 142, 204));
    assert_ne!(first, paint("book-rain2", 142, 204));
}
#[test]
fn every_style_is_met_and_paints() {
    let all = one_of_each();
    assert_eq!(all.len(), 8);
    for (style, seed) in all {
        for (width, height) in [(142, 204), (284, 408), (1, 1)] {
            let pixels = paint(&seed, width, height);
            assert_eq!(pixels.len(), (width * height * 4) as usize, "{style:?}");
            assert!(pixels.chunks(4).all(|p| p[3] == 255), "{style:?}");
            if width > 1 {
                assert!(pixels.chunks(4).any(|p| p != &pixels[..4]), "{style:?}");
            }
        }
    }
}
#[test]
fn a_bigger_picture_is_the_same_picture() {
    for (style, seed) in one_of_each() {
        let small = paint(&seed, 142, 204);
        let big = halved(&paint(&seed, 284, 408), 142, 204);
        let apart: u64 = small
            .iter()
            .zip(&big)
            .map(|(a, b)| u64::from(a.abs_diff(*b)))
            .sum();
        let apart = apart as f64 / (142. * 204. * 3.);
        assert!(apart < 16., "{style:?} differs by {apart}");
    }
}
// Saves 24 pictures side by side, to be looked at.
#[test]
#[ignore]
fn write_cover_sheet() {
    let (width, height) = (284, 408);
    let mut seeds = one_of_each();
    seeds.sort_by_key(|(style, _)| ORDER.iter().position(|known| known == style));
    let (across, down) = (8, 3);
    let mut sheet = vec![30u8; across * width * down * height * 3];
    for row in 0..down {
        for (column, (_, seed)) in seeds.iter().enumerate() {
            // A new cover of the same style for each row.
            let style = style(seed);
            let seed = (0..)
                .map(|n| format!("{seed}:{n}"))
                .filter(|seed| super::style(seed) == style)
                .nth(row)
                .unwrap();
            let pixels = paint(&seed, width as u32, height as u32);
            for y in 0..height - 8 {
                for x in 0..width - 8 {
                    let to = ((row * height + y) * across * width + column * width + x) * 3;
                    let from = (y * width + x) * 4;
                    sheet[to..to + 3].copy_from_slice(&pixels[from..from + 3]);
                }
            }
        }
    }
    let mut file = format!("P6\n{} {}\n255\n", across * width, down * height).into_bytes();
    file.extend(sheet);
    std::fs::write("target/cover-sheet.ppm", file).unwrap();
}
#[test]
#[ignore]
fn a_hundred_covers_paint_in_time() {
    let start = std::time::Instant::now();
    for n in 0..100 {
        std::hint::black_box(paint(&format!("book-{n}"), 142, 204));
    }
    let taken = start.elapsed();
    println!("100 covers in {taken:?}");
    assert!(taken.as_secs_f32() < 1., "{taken:?}");
}
#[test]
fn a_shape_outside_the_cover_paints_nothing() {
    let mut brush = brush::Brush::new(10, 10);
    for x in [-90., 400.] {
        brush.fill(&[(x, 10.), (x + 40., 10.), (x + 20., 90.)], brush::WHITE);
    }
    assert!(brush.finish().chunks(4).all(|p| p == [0, 0, 0, 255]));
}
// Its foot once looked like a goal bar.
#[test]
fn the_lamp_stands_clear_of_the_foot_of_its_cover() {
    let lamps = (0..100).map(|n| format!("book-{n}"));
    for seed in lamps.filter(|seed| style(seed) == Style::Lamp) {
        let pixels = paint(&seed, 142, 204);
        // How red one column is, on average, where the words and the bar go.
        let red = |x: usize| {
            let rows = 175..196;
            let count = rows.len() as f32;
            rows.map(|y| f32::from(pixels[(y * 142 + x) * 4]))
                .sum::<f32>()
                / count
        };
        let stem = red(71) - red(79);
        assert!(stem < 20., "{seed}: {stem}");
    }
}
#[test]
fn the_next_seed_counts_up() {
    assert_eq!(next_seed("book-a"), "book-a:1");
    assert_eq!(next_seed("book-a:1"), "book-a:2");
    assert_eq!(next_seed(r"C:\a.txt"), r"C:\a.txt:1");
}
