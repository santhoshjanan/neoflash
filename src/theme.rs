// The colours of the page, and the choice between Paper and Night.
use iced::{Color, Theme, color};
use std::{io, io::Write, path::Path};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
    pub page: Color,
    pub desk: Color,
    pub bar: Color,
    pub list: Color,
    pub now: Color,
    pub ink: Color,
    pub soft: Color,
    pub faint: Color,
    pub accent: Color,
    pub rule: Color,
    pub selection: Color,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Prefs {
    pub night: bool,
    pub pinned: bool,
}

pub fn palette(night: bool) -> Palette {
    if night {
        Palette {
            page: color!(0x262725),
            desk: color!(0x1b1c1b),
            bar: color!(0x222321),
            list: color!(0x202120),
            now: color!(0x34352f),
            ink: color!(0xece6d9),
            soft: color!(0xb0aa9c),
            faint: color!(0x85817a),
            accent: color!(0xd3ae73),
            rule: color!(0x4a4a45),
            selection: color!(0x4d4330),
        }
    } else {
        Palette {
            page: color!(0xfffdf7),
            desk: color!(0xefede6),
            bar: color!(0xfffdf7),
            list: color!(0xf5f2e9),
            now: color!(0xe6e0d1),
            ink: color!(0x292a28),
            soft: color!(0x696860),
            faint: color!(0x8d8a80),
            accent: color!(0x863f44),
            rule: color!(0xdedbd2),
            selection: color!(0xead0c9),
        }
    }
}

// The WCAG contrast ratio, from 1 for the same colour to 21 for black on white.
#[cfg(test)]
pub fn contrast(a: Color, b: Color) -> f32 {
    let light = |color: Color| {
        let [r, g, b, _] = color.into_linear();
        r * 0.2126 + g * 0.7152 + b * 0.0722 + 0.05
    };
    let (a, b) = (light(a), light(b));
    a.max(b) / a.min(b)
}

// Controls that Iced draws itself take their colours from here. Paper is its
// own light theme, as before.
pub fn theme(night: bool) -> Theme {
    if !night {
        return Theme::Light;
    }
    let colours = palette(true);
    Theme::custom(
        "Night",
        iced::theme::Palette {
            background: colours.page,
            text: colours.ink,
            primary: colours.accent,
            ..iced::theme::Palette::DARK
        },
    )
}

// A file that is missing or damaged gives Paper with the list closed.
pub fn read(dir: &Path) -> Prefs {
    let data = std::fs::read_to_string(dir.join("view.cfg")).unwrap_or_default();
    let mut lines = data.lines();
    if lines.next() != Some("NFV1") {
        return Prefs::default();
    }
    Prefs {
        night: lines.next() == Some("night"),
        pinned: lines.next() == Some("pinned"),
    }
}

pub fn save(dir: &Path, prefs: Prefs) -> io::Result<()> {
    let night = if prefs.night { "night" } else { "paper" };
    let pinned = if prefs.pinned { "pinned" } else { "closed" };
    let data = format!("NFV1\n{night}\n{pinned}\n");
    crate::recovery::replace(&dir.join("view.cfg"), |file| {
        file.write_all(data.as_bytes())
    })
}

#[cfg(test)]
#[path = "theme_tests.rs"]
pub mod tests;
