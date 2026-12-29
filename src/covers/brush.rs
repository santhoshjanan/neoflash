// Soft-edged drawing on a surface of 208 by 300, at whatever size is asked,
// and the random steps that a seed gives.

pub const W: f32 = 208.;
pub const H: f32 = 300.;
// Lines across one row of pixels, to soften the edges of a filled shape.
const ROWS: usize = 4;

// The 32-bit FNV-1a hash, the same in every build.
pub fn hash(seed: &str) -> u32 {
    seed.bytes().fold(0x811c_9dc5, |hash, byte| {
        (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193)
    })
}

// The mulberry32 generator.
pub struct Random(u32);
impl Random {
    pub fn new(seed: &str) -> Self {
        Self(hash(seed))
    }
    // From 0 up to 1.
    pub fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        let mut t = self.0;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        (f64::from(t ^ (t >> 14)) / 4_294_967_296.) as f32
    }
    pub fn between(&mut self, low: f32, high: f32) -> f32 {
        low + self.next() * (high - low)
    }
    // A whole number below the given one.
    pub fn below(&mut self, count: u32) -> u32 {
        (self.next() * count as f32) as u32
    }
}

#[derive(Clone, Copy)]
pub struct Paint {
    rgb: [f32; 3],
    alpha: f32,
}
impl Paint {
    pub fn alpha(self, alpha: f32) -> Self {
        Self { alpha, ..self }
    }
}
// As in CSS: the hue in degrees, the others in percent.
pub fn hsl(hue: f32, saturation: f32, lightness: f32) -> Paint {
    let (s, l) = (saturation / 100., lightness / 100.);
    let spread = s * l.min(1. - l);
    let part = |n: f32| {
        let k = (n + hue.rem_euclid(360.) / 30.) % 12.;
        (l - spread * (k - 3.).min(9. - k).clamp(-1., 1.)) * 255.
    };
    Paint {
        rgb: [part(0.), part(8.), part(4.)],
        alpha: 1.,
    }
}
pub const WHITE: Paint = Paint {
    rgb: [255.; 3],
    alpha: 1.,
};
pub const BLACK: Paint = Paint {
    rgb: [0.; 3],
    alpha: 1.,
};

pub struct Brush {
    width: usize,
    height: usize,
    // Pixels for each unit of the design.
    x: f32,
    y: f32,
    pixels: Vec<[f32; 3]>,
}
impl Brush {
    pub fn new(width: u32, height: u32) -> Self {
        let (width, height) = (width as usize, height as usize);
        Self {
            width,
            height,
            x: width as f32 / W,
            y: height as f32 / H,
            pixels: vec![[0.; 3]; width * height],
        }
    }
    pub fn finish(self) -> Vec<u8> {
        let pixels = self.pixels.into_iter();
        pixels
            .flat_map(|[r, g, b]| [r.round() as u8, g.round() as u8, b.round() as u8, 255])
            .collect()
    }
    // The pixels that a part of the design can reach.
    fn span(low: f32, high: f32, scale: f32, limit: usize) -> std::ops::Range<usize> {
        let first = (low * scale - 1.).floor().max(0.) as usize;
        let last = (high * scale + 1.).ceil().max(0.) as usize;
        first.min(limit)..last.min(limit)
    }
    fn blend(&mut self, at: usize, paint: Paint, share: f32) {
        let share = (paint.alpha * share).clamp(0., 1.);
        for (old, new) in self.pixels[at].iter_mut().zip(paint.rgb) {
            *old += (new - *old) * share;
        }
    }
    // Paints every pixel near the box by how deep inside the shape its middle is.
    fn shape(
        &mut self,
        [left, top, right, bottom]: [f32; 4],
        paint: Paint,
        out: impl Fn(f32, f32) -> f32,
    ) {
        let scale = (self.x + self.y) / 2.;
        for row in Self::span(top, bottom, self.y, self.height) {
            let y = (row as f32 + 0.5) / self.y;
            for column in Self::span(left, right, self.x, self.width) {
                let x = (column as f32 + 0.5) / self.x;
                let share = 0.5 - out(x, y) * scale;
                if share > 0. {
                    self.blend(row * self.width + column, paint, share.min(1.));
                }
            }
        }
    }
    // Top to bottom, over the whole cover.
    pub fn ground(&mut self, top: Paint, bottom: Paint) {
        for row in 0..self.height {
            let share = (row as f32 + 0.5) / self.height as f32;
            let mut rgb = top.rgb;
            for (now, end) in rgb.iter_mut().zip(bottom.rgb) {
                *now += (end - *now) * share;
            }
            let start = row * self.width;
            self.pixels[start..start + self.width].fill(rgb);
        }
    }
    pub fn rect(&mut self, x: f32, y: f32, width: f32, height: f32, paint: Paint) {
        let (cx, cy) = (x + width / 2., y + height / 2.);
        self.shape([x, y, x + width, y + height], paint, |px, py| {
            ((px - cx).abs() - width / 2.).max((py - cy).abs() - height / 2.)
        });
    }
    pub fn disc(&mut self, x: f32, y: f32, radius: f32, paint: Paint) {
        let around = [x - radius, y - radius, x + radius, y + radius];
        self.shape(around, paint, |px, py| (px - x).hypot(py - y) - radius);
    }
    pub fn ring(&mut self, x: f32, y: f32, radius: f32, width: f32, paint: Paint) {
        let reach = radius + width / 2.;
        let around = [x - reach, y - reach, x + reach, y + reach];
        self.shape(around, paint, |px, py| {
            ((px - x).hypot(py - y) - radius).abs() - width / 2.
        });
    }
    // A soft light, strongest in the middle and gone at the radius.
    pub fn glow(&mut self, x: f32, y: f32, radius: f32, paint: Paint) {
        for row in Self::span(y - radius, y + radius, self.y, self.height) {
            let dy = (row as f32 + 0.5) / self.y - y;
            for column in Self::span(x - radius, x + radius, self.x, self.width) {
                let dx = (column as f32 + 0.5) / self.x - x;
                let share = 1. - dx.hypot(dy) / radius;
                if share > 0. {
                    self.blend(row * self.width + column, paint, share);
                }
            }
        }
    }
    pub fn line(&mut self, from: (f32, f32), to: (f32, f32), width: f32, paint: Paint) {
        let half = width / 2.;
        let around = [
            from.0.min(to.0) - half,
            from.1.min(to.1) - half,
            from.0.max(to.0) + half,
            from.1.max(to.1) + half,
        ];
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let long = (dx * dx + dy * dy).max(f32::EPSILON);
        self.shape(around, paint, |px, py| {
            let along = ((px - from.0) * dx + (py - from.1) * dy) / long;
            let along = along.clamp(0., 1.);
            (px - from.0 - along * dx).hypot(py - from.1 - along * dy) - half
        });
    }
    // Fills the shape that the points go around.
    pub fn fill(&mut self, points: &[(f32, f32)], paint: Paint) {
        let low = points.iter().map(|p| p.1).fold(f32::MAX, f32::min);
        let high = points.iter().map(|p| p.1).fold(f32::MIN, f32::max);
        let mut share = vec![0f32; self.width];
        let mut crossed = Vec::new();
        for row in Self::span(low, high, self.y, self.height) {
            share.fill(0.);
            for part in 0..ROWS {
                let y = (row as f32 + (part as f32 + 0.5) / ROWS as f32) / self.y;
                crossed.clear();
                for (i, &(ax, ay)) in points.iter().enumerate() {
                    let (bx, by) = points[(i + 1) % points.len()];
                    if (ay <= y) != (by <= y) {
                        crossed.push((ax + (y - ay) * (bx - ax) / (by - ay)) * self.x);
                    }
                }
                crossed.sort_by(f32::total_cmp);
                for &[from, to] in crossed.as_chunks::<2>().0 {
                    let (from, to) = (from.max(0.), to.min(self.width as f32));
                    let start = (from as usize).min(self.width);
                    let end = (to.ceil() as usize).clamp(start, self.width);
                    for (column, share) in (start..end).zip(&mut share[start..]) {
                        let covered = to.min(column as f32 + 1.) - from.max(column as f32);
                        *share += covered.max(0.) / ROWS as f32;
                    }
                }
            }
            for (column, &share) in share.iter().enumerate() {
                if share > 0. {
                    self.blend(row * self.width + column, paint, share);
                }
            }
        }
    }
}

// The points of a curve that leans towards its middle one.
pub fn curve(from: (f32, f32), lean: (f32, f32), to: (f32, f32)) -> Vec<(f32, f32)> {
    const STEPS: usize = 14;
    (0..=STEPS)
        .map(|step| {
            let t = step as f32 / STEPS as f32;
            let (a, b, c) = ((1. - t) * (1. - t), 2. * (1. - t) * t, t * t);
            (
                a * from.0 + b * lean.0 + c * to.0,
                a * from.1 + b * lean.1 + c * to.1,
            )
        })
        .collect()
}
