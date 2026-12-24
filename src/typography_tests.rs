use super::*;
#[test]
fn mixed_paragraph_keeps_joiners_marks_digits_and_chillus() {
    let mut high = Indic::new(&("Rachana", 22));
    let s = "Hello മഴ! ക്ഷേത്രം, ന്\u{200d} ൻ ക്\u{200c}ക ൧൨ ABC";
    let runs: Vec<_> = high
        .highlight_line(s)
        .map(|(range, font)| {
            assert_eq!(
                format(&font, &Theme::Light).font,
                Some(Font::with_name("Rachana"))
            );
            &s[range]
        })
        .collect();
    assert_eq!(runs, ["മഴ", "ക്ഷേത്രം", "ന്\u{200d}", "ൻ", "ക്\u{200c}ക", "൧൨"]);
    assert_eq!(high.current_line(), 1);
    assert_eq!(high.highlight_line("English 👩‍💻").count(), 0);
    high.change_line(1);
    assert_eq!(high.current_line(), 1);
    high.change_line(99);
    assert_eq!(high.current_line(), 1);
    high.update(&("Nirmala UI", 22));
    assert_eq!(high.current_line(), 0);
    assert_eq!(
        high.highlight_line("മ").next().unwrap().1.font,
        Font::with_name("Nirmala UI")
    );
}
#[test]
fn settings_allow_only_known_fonts_and_sizes() {
    assert_eq!(decode("unknown\nblah\n0"), ("Georgia", "Rachana", 22, 22));
    assert_eq!(
        decode("Segoe UI\nNirmala UI\n28"),
        ("Segoe UI", "Nirmala UI", 28, 28)
    );
    assert_eq!(decode(""), ("Georgia", "Rachana", 22, 22));
}
#[test]
fn writer_choice_applies_to_indic_runs_only() {
    let words = [
        "हिन्दी",
        "বাংলা",
        "ਪੰਜਾਬੀ",
        "ગુજરાતી",
        "ଓଡ଼ିଆ",
        "தமிழ்",
        "తెలుగు",
        "ಕನ್ನಡ",
        "മലയാളം",
        "සිංහල",
    ];
    let line = format!("English 👩‍💻 {} — café 日本語", words.join(", "));
    for choice in ["Rachana", "Nirmala UI"] {
        let mut high = Indic::new(&(choice, 22));
        let runs: Vec<_> = high
            .highlight_line(&line)
            .map(|(range, font)| {
                assert_eq!(font.font, Font::with_name(choice));
                &line[range]
            })
            .collect();
        assert_eq!(runs, words);
    }
}
// Reproduce the text editor's frame order: layout, IME anchor, font spans,
// then caret painting. The logical cursor alone cannot detect stale pixels.
#[cfg(target_os = "windows")]
#[test]
fn caret_follows_indic_font_reflow_in_both_directions() {
    use iced::advanced::{
        graphics::text as graphics,
        text::{
            Editor as _, Wrapping,
            editor::{Action, Edit, Motion, Selection},
        },
    };
    use iced::{Pixels, Size};
    use std::borrow::Cow;
    graphics::font_system()
        .write()
        .unwrap()
        .load_font(Cow::Borrowed(include_bytes!(
            "../assets/Rachana-Regular.ttf"
        )));
    let sentence = "മഴ പെയ്യുന്ന ഒരു രാത്രിയായിരുന്നു അത്. കേരളം";
    let mut editor = graphics::Editor::with_text(sentence);
    let mut high = Indic::new(&("Nirmala UI", 22));
    let font = Font::with_name("Georgia");
    let bounds = Size::new(470.0, 300.0);
    let layout = |editor: &mut graphics::Editor, high: &mut Indic, size| {
        editor.update(
            bounds,
            font,
            Pixels(22.),
            line_height(22, size),
            Wrapping::WordOrGlyph,
            high,
        );
    };
    layout(&mut editor, &mut high, 22);
    editor.perform(Action::Move(Motion::DocumentEnd));
    let logical = editor.cursor();
    assert_eq!(logical.position.column, sentence.len());
    for (face, size, lines) in [
        ("Nirmala UI", 22, 2),
        ("Rachana", 22, 1),
        ("Rachana", 32, 2),
        ("Rachana", 18, 1),
        ("Nirmala UI", 22, 2),
        ("Rachana", 22, 1),
    ] {
        high.update(&(face, size));
        layout(&mut editor, &mut high, size);
        let _ime_anchor = editor.selection();
        editor.highlight(font, &mut high, |f| format(f, &Theme::Light));
        let Selection::Caret(painted) = editor.selection() else {
            panic!("expected caret")
        };
        assert_eq!(editor.cursor(), logical);
        let runs: Vec<_> = editor.buffer().layout_runs().collect();
        let last = runs.last().unwrap();
        assert_eq!(runs.len(), lines, "{face}, width {}", last.line_w);
        assert!(
            (painted.y - last.line_top).abs() < 0.1 && (painted.x - last.line_w).abs() < 0.1,
            "{face}: caret {painted:?}, expected ({}, {})",
            last.line_w,
            last.line_top
        );
    }
    editor.perform(Action::Edit(Edit::Insert('!')));
    assert_eq!(editor.line(0).unwrap().text, format!("{sentence}!"));
}

#[test]
fn mixed_runs_use_independent_sizes_on_one_baseline() {
    use iced::advanced::{
        graphics::text as graphics,
        text::{Editor as _, Wrapping},
    };
    use iced::{Pixels, Size};
    graphics::font_system()
        .write()
        .unwrap()
        .load_font(std::borrow::Cow::Borrowed(include_bytes!(
            "../assets/Rachana-Regular.ttf"
        )));
    let mut editor = graphics::Editor::with_text("ABCമഴXYZ");
    let mut high = Indic::new(&("Rachana", 28));
    let font = Font::with_name("Georgia");
    for (english, indic) in [(22, 28), (22, 36), (16, 36), (36, 16), (32, 16), (22, 22)] {
        high.update(&("Rachana", indic));
        editor.update(
            Size::new(680., 300.),
            font,
            Pixels(f32::from(english)),
            line_height(english, indic),
            Wrapping::WordOrGlyph,
            &mut high,
        );
        editor.highlight(font, &mut high, |span| format(span, &Theme::Light));
        let runs: Vec<_> = editor.buffer().layout_runs().collect();
        assert_eq!(runs.len(), 1);
        let run = &runs[0];
        assert!((run.line_height - f32::from(english.max(indic)) * 1.65).abs() < 0.01);
        assert!(run.glyphs.iter().any(|g| g.start == 3));
        for glyph in run.glyphs {
            let expected = if (3.."ABCമഴ".len()).contains(&glyph.start) {
                indic
            } else {
                english
            };
            assert_eq!(glyph.font_size, f32::from(expected));
        }
    }
}
