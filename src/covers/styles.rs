// The eight styles, after the sketch in docs/design/cover-styles.html.
use super::brush::{BLACK, Brush, H, Paint, Random, W, WHITE, curve, hsl};
use std::f32::consts::{PI, TAU};

pub fn monsoon(b: &mut Brush, r: &mut Random) {
    let h = r.between(195., 235.);
    b.ground(hsl(h, 30., 14.), hsl(h - 20., 35., 32.));
    for _ in 0..5 {
        let (x, y) = (r.between(0., W), r.between(0., 80.));
        b.glow(x, y, r.between(50., 100.), hsl(h, 20., 45.).alpha(0.35));
    }
    let slant = r.between(0.18, 0.4);
    for _ in 0..150 {
        let (x, y) = (r.between(-60., W), r.between(0., H));
        let long = r.between(10., 28.);
        let paint = hsl(h, 40., 82.).alpha(r.between(0.12, 0.5));
        b.line((x, y), (x + long * slant, y + long), 1., paint);
    }
}

pub fn backwater(b: &mut Brush, r: &mut Random) {
    let h = r.between(150., 200.);
    let shore = r.between(150., 185.);
    b.ground(hsl(h + 180., 55., 72.), hsl(h + 150., 45., 55.));
    let (x, y) = (r.between(60., 150.), shore - r.between(30., 60.));
    b.disc(x, y, r.between(18., 30.), hsl(h + 200., 80., 88.));
    b.rect(0., shore, W, H - shore, hsl(h, 45., 22.));
    for _ in 0..70 {
        let y = shore + r.next().powf(0.8) * (H - shore);
        let x = r.between(-20., W);
        let long = r.between(12., 60.);
        let paint = hsl(h, 45., r.between(35., 68.)).alpha(0.7);
        b.line((x, y), (x + long, y), 1.5, paint);
    }
    let x = r.between(40., 130.);
    let y = shore + r.between(18., 45.);
    let dark = hsl(h, 50., 9.);
    let mut boat = curve((x - 34., y), (x, y + 16.), (x + 46., y - 5.));
    boat.extend(curve((x + 46., y - 5.), (x, y + 5.), (x - 34., y)));
    b.fill(&boat, dark);
    b.line((x + 4., y + 2.), (x + 4., y - 30.), 2., dark);
    b.disc(x + 4., y - 32., 4., dark);
}

// The dots and loops drawn at a doorstep.
pub fn kolam(b: &mut Brush, r: &mut Random) {
    let h = r.between(0., 360.);
    let back = hsl(h, 45., 20.);
    b.ground(back, back);
    let gap = 26.;
    let reach = 3 + r.below(2) as i32;
    let (cx, cy) = (W / 2., H * 0.52);
    let ink = hsl(h + 40., 60., 86.).alpha(0.9);
    for i in -reach..=reach {
        let most = reach - i.abs();
        for j in -most..=most {
            let (x, y) = (cx + i as f32 * gap, cy + j as f32 * gap);
            b.disc(x, y, 2., ink);
            if (i + j) % 2 == 0 {
                b.ring(x, y, gap * 0.62, 1.4, ink);
            }
        }
    }
}

pub fn palm(b: &mut Brush, r: &mut Random) {
    let h = r.between(10., 50.);
    b.ground(hsl(h + 270., 40., 28.), hsl(h, 80., 62.));
    let (x, y) = (r.between(50., 160.), r.between(150., 210.));
    b.disc(x, y, r.between(22., 36.), hsl(h + 20., 95., 75.));
    let dark = hsl(h + 270., 45., 9.);
    let (x, y) = (r.between(20., 70.), r.between(110., 150.));
    let long = r.between(55., 75.);
    tree(b, r, (x, y), long, dark);
    let (x, y) = (r.between(140., 190.), r.between(165., 200.));
    let long = r.between(40., 55.);
    tree(b, r, (x, y), long, dark);
    b.rect(0., H - 22., W, 22., dark);
}
// A coconut palm, from the ground to its crown.
fn tree(b: &mut Brush, r: &mut Random, (foot, top): (f32, f32), long: f32, dark: Paint) {
    let x = foot + r.between(-30., 30.);
    for pair in curve((foot, H), (foot, top + 60.), (x, top)).windows(2) {
        b.line(pair[0], pair[1], 5., dark);
    }
    for i in 0..7 {
        let angle = -PI + i as f32 * PI / 6. + r.between(-0.2, 0.2);
        let end = (
            x + angle.cos() * long,
            top + angle.sin() * long * 0.6 + long * 0.35,
        );
        let lean = ((x + end.0) / 2., top + angle.sin() * long * 0.6 - 8.);
        for pair in curve((x, top), lean, end).windows(2) {
            b.line(pair[0], pair[1], 2., dark);
        }
        let mut t = 0.2;
        while t < 1. {
            let px = x + (end.0 - x) * t;
            let py = top + (end.1 - top) * t - (1. - t) * t * long * 0.5;
            let to = (px + angle.cos() * 4., py + 13. * (1. - t * 0.4));
            b.line((px, py), to, 1.2, dark);
            t += 0.09;
        }
    }
}

// A brass lamp in the dark.
pub fn lamp(b: &mut Brush, r: &mut Random) {
    let h = r.between(20., 42.);
    let (x, y) = (W / 2., r.between(140., 160.));
    // Clear of the library name and the goal bar.
    let foot = H - 56.;
    let night = hsl(h - 20., 40., 7.);
    b.ground(night, night);
    b.glow(x, y, r.between(120., 180.), hsl(h, 90., 55.).alpha(0.75));
    for _ in 0..60 {
        let (sx, sy) = (r.between(0., W), r.between(0., y));
        let size = r.between(0.5, 1.8);
        let paint = hsl(h + 10., 90., 75.).alpha(r.between(0.15, 0.6));
        b.disc(sx, sy, size, paint);
    }
    let mut flame = curve((x, y - 44.), (x + 17., y - 14.), (x, y));
    flame.extend(curve((x, y), (x - 17., y - 14.), (x, y - 44.)));
    b.fill(&flame, hsl(48., 100., 82.));
    let brass = hsl(h + 8., 65., 42.);
    b.fill(
        &curve((x - 40., y + 4.), (x, y + 24.), (x + 40., y + 4.)),
        brass,
    );
    b.rect(x - 4., y + 14., 8., foot - y - 14., brass);
    b.rect(x - 30., foot - 6., 60., 6., brass);
}

pub fn hills(b: &mut Brush, r: &mut Random) {
    let h = r.between(0., 360.);
    b.ground(hsl(h + 30., 45., 85.), hsl(h + 10., 50., 70.));
    let (x, y) = (r.between(40., 170.), r.between(70., 130.));
    b.disc(x, y, r.between(14., 24.), hsl(h + 40., 70., 95.));
    for k in 0..5 {
        let k = k as f32;
        let base = 150. + k * 30.;
        let start = r.between(0., TAU);
        let often = r.between(0.015, 0.04);
        let high = r.between(10., 26.);
        let mut ridge = vec![(0., H)];
        ridge.extend((0..=52).map(|step| {
            let x = step as f32 * 4.;
            let rise = (x * often + start).sin() * high
                + (x * often * 2.7 + start * 3.).sin() * high * 0.35;
            (x, base + rise)
        }));
        ridge.push((W, H));
        b.fill(&ridge, hsl(h, 30. + k * 4., 58. - k * 11.));
    }
}

// The galaxy of NeoFlash's own icon.
pub fn galaxy(b: &mut Brush, r: &mut Random) {
    let h = r.between(200., 320.);
    let (x, y) = (r.between(80., 130.), r.between(110., 190.));
    let turn = r.between(0., TAU);
    b.ground(hsl(h + 20., 50., 8.), hsl(h, 45., 15.));
    b.glow(x, y, 90., hsl(h + 40., 80., 70.).alpha(0.55));
    for _ in 0..120 {
        let (sx, sy) = (r.between(0., W), r.between(0., H));
        let size = r.between(0.4, 1.1);
        b.disc(sx, sy, size, WHITE.alpha(r.between(0.15, 0.7)));
    }
    for i in 0..420 {
        let t = r.next() * 3. * PI;
        let far = 5. * (0.3 * t).exp();
        let angle = t + turn + (i % 2) as f32 * PI;
        let sx = x + angle.cos() * far + r.between(-5., 5.);
        let sy = y + angle.sin() * far * 0.8 + r.between(-5., 5.);
        let size = r.between(0.6, 2.1);
        let paint = hsl(h + t * 12., 80., r.between(65., 90.)).alpha(0.75);
        b.disc(sx, sy, size, paint);
    }
}

// A woven mat.
pub fn weave(b: &mut Brush, r: &mut Random) {
    let h = r.between(20., 55.);
    let size = 13 + r.below(5);
    let every = 3 + r.below(3);
    let tint = h + r.between(120., 240.);
    let step = size as f32;
    for i in 0..(W as u32).div_ceil(size) {
        for j in 0..(H as u32).div_ceil(size) {
            let marked = i % every == 0 || j % (every + 1) == 0;
            let over = (i + j) % 2 == 1;
            let paint = hsl(
                if marked { tint } else { h },
                if marked { 45. } else { 38. },
                if over { 52. } else { 40. },
            );
            let (x, y) = (i as f32 * step, j as f32 * step);
            b.rect(x, y, step, step, paint);
            let shade = BLACK.alpha(0.22);
            if over {
                b.rect(x, y + step - 2., step, 2., shade);
            } else {
                b.rect(x + step - 2., y, 2., step, shade);
            }
        }
    }
}
