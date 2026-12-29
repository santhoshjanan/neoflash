// Paints a book's cover from a seed. The same seed gives the same picture.
mod brush;
mod styles;

use brush::{BLACK, Brush, H, Random, W, WHITE, hash};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Style {
    Monsoon,
    Backwater,
    Kolam,
    Palm,
    Lamp,
    Hills,
    Galaxy,
    Weave,
}
const ORDER: [Style; 8] = [
    Style::Monsoon,
    Style::Backwater,
    Style::Kolam,
    Style::Palm,
    Style::Lamp,
    Style::Hills,
    Style::Galaxy,
    Style::Weave,
];
// Specks of grain on each cover.
const GRAIN: usize = 2600;

pub fn style(seed: &str) -> Style {
    ORDER[hash(seed) as usize % ORDER.len()]
}

// The seed after this one, for a new cover.
pub fn next_seed(seed: &str) -> String {
    if let Some((base, count)) = seed.rsplit_once(':')
        && let Ok(count) = count.parse::<u64>()
    {
        return format!("{base}:{}", count.saturating_add(1));
    }
    format!("{seed}:1")
}

// Opaque RGBA, four bytes for each pixel, row by row.
pub fn paint(seed: &str, width: u32, height: u32) -> Vec<u8> {
    let mut brush = Brush::new(width, height);
    let mut random = Random::new(seed);
    let draw = match style(seed) {
        Style::Monsoon => styles::monsoon,
        Style::Backwater => styles::backwater,
        Style::Kolam => styles::kolam,
        Style::Palm => styles::palm,
        Style::Lamp => styles::lamp,
        Style::Hills => styles::hills,
        Style::Galaxy => styles::galaxy,
        Style::Weave => styles::weave,
    };
    draw(&mut brush, &mut random);
    for _ in 0..GRAIN {
        let speck = if random.next() < 0.5 {
            WHITE.alpha(0.06)
        } else {
            BLACK.alpha(0.08)
        };
        let (x, y) = (random.between(0., W), random.between(0., H));
        brush.rect(x, y, 1.5, 1.5, speck);
    }
    brush.finish()
}

#[cfg(test)]
#[path = "covers_tests.rs"]
mod tests;
