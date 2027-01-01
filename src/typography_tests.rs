use super::*;
#[test]
fn mixed_paragraph_keeps_joiners_marks_digits_and_chillus() {
    let mut high = Indic::new(&("Rachana", 22));
    let s = "Hello മഴ! ക്ഷേത്രം, ന്\u{200d} ൻ ക്\u{200c}ക ൧൨ ABC";
    let runs: Vec<_> = high
        .highlight_line(s)
        .map(|(range, font)| {
            assert_eq!(
                format(&(font, Ink::Page), &Theme::Light).font,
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
        editor.highlight(font, &mut high, |f| format(&(*f, Ink::Page), &Theme::Light));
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
        editor.highlight(font, &mut high, |span| {
            format(&(*span, Ink::Page), &Theme::Light)
        });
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

fn look(english: &'static str, indic: &'static str, html: &str) -> Look {
    let chapter = crate::markup::Chapter::parse(html).unwrap();
    Look {
        english,
        size: 22,
        indic,
        indic_size: 28,
        styles: std::rc::Rc::new(chapter.all_styles()),
        page: 0,
    }
}
#[test]
fn styles_choose_faces_that_exist() {
    use iced::font::{Style, Weight};
    let html = "<p>x<i>Hello മഴ, ⚑ 漢 é—</i><b>ക്ഷ bold</b></p><p><b><i>b</i></b></p>";
    let lines = ["xHello മഴ, ⚑ 漢 é—ക്ഷ bold", "b"];
    let mut page = Page::new(&look("Georgia", "Rachana", html));
    let mut runs = Vec::new();
    for line in lines {
        for (range, face) in page.highlight_line(line) {
            let font = format(&face, &Theme::Light).font.unwrap();
            let slant = font.style == Style::Italic;
            runs.push((
                line[range].to_owned(),
                font.weight == Weight::Bold,
                slant,
                f32::from(face.0.size),
            ));
            let indic = font.family == Font::with_name("Rachana").family;
            assert_eq!(indic, runs.last().unwrap().0.chars().all(is_indic));
            assert!(!indic || (!slant && font.weight == Weight::Normal));
        }
    }
    let run = |s: &str, bold, italic, size| (s.to_owned(), bold, italic, size);
    assert_eq!(
        runs,
        [
            run("Hello ", false, true, 22.),
            run("മഴ", false, false, 28.),
            run(", ", false, true, 22.),
            run(" ", false, true, 22.),
            run(" é—", false, true, 22.),
            run("ക്ഷ", false, false, 28.),
            run(" bold", true, false, 22.),
            run("b", true, true, 22.),
        ]
    );
    assert_eq!(page.current_line(), 2);
    assert_eq!(page.highlight_line("past the end").count(), 0);
    // Nirmala UI has a bold face but no italic one.
    let mut page = Page::new(&look("Nirmala UI", "Rachana", "<p><b><i>b</i></b></p>"));
    let font = page.highlight_line("b").next().unwrap().1.0.font;
    assert_eq!((font.weight, font.style), (Weight::Bold, Style::Normal));
}
#[test]
fn only_changed_lines_are_drawn_again() {
    let first = look("Georgia", "Rachana", "<p>a</p><p>b</p><p>c</p>");
    let mut page = Page::new(&first);
    for line in ["a", "b", "c"] {
        page.highlight_line(line);
    }
    assert!(first == first.clone());
    let second = look("Georgia", "Rachana", "<p>a</p><p><i>b</i></p><p>c</p>");
    assert!(first != second);
    page.update(&second);
    assert_eq!(page.current_line(), 1);
    page.change_line(9);
    assert_eq!(page.current_line(), 1);
    page.update(&look(
        "Georgia",
        "Nirmala UI",
        "<p>a</p><p><i>b</i></p><p>c</p>",
    ));
    assert_eq!(page.current_line(), 0);
    // Another chapter starts from its first line, even when it looks the same.
    let mut other = look("Georgia", "Nirmala UI", "<p>a</p>");
    page.update(&other);
    page.highlight_line("a");
    other.page = 1;
    page.update(&other);
    assert_eq!(page.current_line(), 0);
}
#[cfg(target_os = "windows")]
#[test]
fn styled_words_are_shaped_with_real_letters_and_the_caret_follows() {
    use iced::advanced::{
        graphics::text as graphics,
        text::{
            Editor as _, Wrapping,
            editor::{Action, Motion, Selection},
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
    let text = "The rain began again. മഴ ക്ഷ ⚑† fell on us";
    let mut editor = graphics::Editor::with_text(text);
    let plain = format!("<p>{text}</p>");
    let bold = format!("<p><b>{text}</b></p>");
    let slanted = format!("<p><i>{text}</i></p>");
    let font = Font::with_name("Georgia");
    let mut page = Page::new(&look("Georgia", "Rachana", &plain));
    let mut widths = Vec::new();
    let mut rows = Vec::new();
    // First as wide as it likes, then with room for the plain words only.
    let mut room = 9999.;
    for html in [&plain, &plain, &bold, &slanted, &bold, &plain] {
        page.update(&look("Georgia", "Rachana", html));
        editor.update(
            Size::new(room, 400.),
            font,
            Pixels(22.),
            line_height(22, 28),
            Wrapping::WordOrGlyph,
            &mut page,
        );
        editor.perform(Action::Move(Motion::DocumentEnd));
        let _ime_anchor = editor.selection();
        editor.highlight(font, &mut page, |face| format(face, &Theme::Light));
        let Selection::Caret(painted) = editor.selection() else {
            panic!("expected caret")
        };
        let runs: Vec<_> = editor.buffer().layout_runs().collect();
        let last = runs.last().unwrap();
        assert!((painted.y - last.line_top).abs() < 0.1 && (painted.x - last.line_w).abs() < 0.1);
        if room == 9999. {
            room = last.line_w + 1.;
            continue;
        }
        rows.push(runs.len());
        let glyphs = || runs.iter().flat_map(|run| run.glyphs);
        assert!(
            glyphs().all(|g| g.glyph_id != 0),
            "a missing letter in {html}"
        );
        let rain = text.find("മഴ").unwrap();
        let indic: Vec<_> = glyphs()
            .filter(|g| is_indic(text[g.start..].chars().next().unwrap()))
            .map(|g| (g.font_id, g.glyph_id))
            .collect();
        assert!(glyphs().any(|g| g.start == rain) && !indic.is_empty());
        let english = glyphs().find(|g| g.start == 0).unwrap();
        widths.push((english.font_id, indic));
    }
    // Malayalam keeps its face and letters, and English changes and comes back.
    assert!(widths.iter().all(|(_, indic)| *indic == widths[0].1));
    assert!(widths[0].0 != widths[1].0 && widths[1].0 != widths[2].0);
    assert_eq!(widths[0].0, widths[4].0);
    assert!(rows[1] > rows[0], "bold should have wrapped: {rows:?}");
}
// Ink outside the page is never cleared, so it would stay after the text moves.
#[test]
fn half_visible_lines_stay_inside_the_page() {
    use iced::advanced::{
        graphics::text as graphics,
        renderer::{Headless, Renderer as _},
        text::{
            Editor as _, Renderer as _, Wrapping,
            editor::{Action, Edit},
        },
    };
    use iced::{Color, Pixels, Point, Rectangle, Size};
    let page = Rectangle::new(Point::new(20.0, 40.0), Size::new(200.0, 85.0));
    let mut editor = graphics::Editor::with_text(&["gÅgÅgÅ"; 12].join("\n"));
    let mut high = Indic::new(&("Nirmala UI", 22));
    let mut layout = |editor: &mut graphics::Editor| {
        editor.update(
            page.size(),
            Font::with_name("Georgia"),
            Pixels(22.),
            line_height(22, 22),
            Wrapping::WordOrGlyph,
            &mut high,
        );
    };
    let mut renderer = iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
        Font::DEFAULT,
        Pixels(16.),
        Some("tiny-skia"),
    ))
    .unwrap();
    layout(&mut editor);
    // From the top, and with the last line at the bottom edge.
    for end in [false, true] {
        if end {
            editor.perform(Action::Move(
                iced::advanced::text::editor::Motion::DocumentEnd,
            ));
            editor.perform(Action::Edit(Edit::Insert('g')));
            layout(&mut editor);
        }
        assert!(graphics::editor::scroll_at_edge(|| editor.perform(
            Action::Scroll {
                lines: if end { 1 } else { -1 }
            }
        )));
        renderer.reset(Rectangle::with_size(Size::new(240.0, 170.0)));
        renderer.fill_editor(&editor, page.position(), Color::BLACK, page);
        let shot = renderer.screenshot(Size::new(240, 170), 1.0, Color::WHITE);
        let inked: Vec<_> = (0..170_u16)
            .filter(|y| {
                let row = usize::from(*y) * 240 * 4;
                shot[row..row + 240 * 4].iter().any(|part| *part < 200)
            })
            .collect();
        assert!(inked.iter().any(|y| (40..125).contains(y)));
        let outside: Vec<_> = inked.iter().filter(|y| !(40..125).contains(*y)).collect();
        assert!(
            outside.is_empty(),
            "end {end}: ink outside the page, rows {outside:?}"
        );
    }
}
#[test]
fn revisiting_a_scrolled_chapter_reveals_its_unchanged_first_caret() {
    use iced::advanced::{
        graphics::text as graphics,
        text::{Editor as _, Wrapping, editor::Action},
    };
    let mut page = graphics::Editor::with_text(&"മഴ word ".repeat(100));
    let mut high = Indic::new(&("Nirmala UI", 22));
    let mut layout = |editor: &mut graphics::Editor| {
        editor.update(
            iced::Size::new(190., 90.),
            Font::DEFAULT,
            iced::Pixels(22.),
            line_height(22, 22),
            Wrapping::WordOrGlyph,
            &mut high,
        );
    };
    layout(&mut page);
    let start = page.cursor();
    assert!(!graphics::editor::scroll_at_edge(
        || page.perform(Action::Scroll { lines: 3 })
    ));
    layout(&mut page);
    assert!(page.buffer().scroll().vertical > 0.);
    page.move_to(start);
    layout(&mut page);
    assert_eq!(page.buffer().scroll().vertical, 0.);
}
// A page grows when a box below it closes, and is then scrolled by a part of a line.
#[test]
fn the_last_line_on_a_page_that_grew_has_its_look() {
    use iced::Pixels;
    use iced::advanced::{
        graphics::text as graphics,
        text::{
            Editor as _, Wrapping,
            editor::{Action, Edit, Motion},
        },
    };
    let mut editor = graphics::Editor::with_text(&["word"; 20].join("\n"));
    let mut high = Indic::new(&("Nirmala UI", 22));
    let line = 22. * 1.65;
    let mut layout = |editor: &mut graphics::Editor, height: f32| {
        editor.update(
            iced::Size::new(200., height),
            Font::with_name("Georgia"),
            Pixels(22.),
            line_height(22, 22),
            Wrapping::WordOrGlyph,
            &mut high,
        );
        editor.highlight(Font::DEFAULT, &mut high, |font| {
            format(&(*font, Ink::Page), &Theme::Light)
        });
        high.current_line()
    };
    for (small, large) in (20..60).flat_map(|small| (20..100).map(move |large| (small, large))) {
        let (small, large) = (small as f32 * line / 10., large as f32 * line / 10.);
        layout(&mut editor, small);
        editor.perform(Action::Move(Motion::DocumentEnd));
        editor.perform(Action::Edit(Edit::Insert('g')));
        layout(&mut editor, small);
        editor.perform(Action::Edit(Edit::Backspace));
        assert_eq!(layout(&mut editor, large), 20, "from {small} to {large}");
    }
}
#[test]
fn a_gray_line_is_drawn_gray_from_end_to_end() {
    let html = r#"<p class="ghost" data-sec-id="x">a മഴ b</p>"#;
    let mut page = Page::new(&look("Georgia", "Rachana", html));
    let line = "a മഴ b";
    let runs: Vec<_> = page.highlight_line(line).collect();
    let words: Vec<_> = runs.iter().map(|(range, _)| &line[range.clone()]).collect();
    assert_eq!(words, ["a ", "മഴ", " b"]);
    for theme in [Theme::Light, crate::theme::theme(true)] {
        let night = theme != Theme::Light;
        for (_, face) in &runs {
            assert_eq!(
                format(face, &theme).color,
                Some(crate::theme::palette(night).soft)
            );
        }
    }
}

// The page's own highlighter, as the writer sees it: 0.11.0 lost the size here.
#[test]
fn the_page_gives_each_script_its_own_size() {
    use iced::advanced::{
        graphics::text as graphics,
        text::{Editor as _, Wrapping},
    };
    let text = "ABCമഴ, note";
    let mut look = look("Georgia", "Rachana", "<p>ABCമഴ<i>, note</i></p>");
    let font = Font::with_name("Georgia");
    for (english, indic) in [(22, 28), (36, 16), (22, 22)] {
        (look.size, look.indic_size) = (english, indic);
        let mut page = Page::new(&look);
        let mut editor = graphics::Editor::with_text(text);
        editor.update(
            iced::Size::new(680., 300.),
            font,
            iced::Pixels(f32::from(english)),
            line_height(english, indic),
            Wrapping::WordOrGlyph,
            &mut page,
        );
        editor.highlight(font, &mut page, |span| format(span, &Theme::Light));
        let runs: Vec<_> = editor.buffer().layout_runs().collect();
        assert_eq!(runs.len(), 1);
        for glyph in runs[0].glyphs {
            let of_indic = (3.."ABCമഴ".len()).contains(&glyph.start);
            let expected = if of_indic { indic } else { english };
            assert_eq!(glyph.font_size, f32::from(expected), "{english} {indic}");
        }
    }
}
#[test]
fn a_mark_has_one_font_and_the_accent_colour() {
    let note = r#"<span class="fn" data-note="n"></span>"#;
    let flag = r#"<span class="ph-mark" data-sid="s">⚑</span>"#;
    let html = format!("<p>മഴ{note}<b>b{note}</b>{flag}</p><p class=\"ghost\">g{note}</p>");
    let chapter = crate::markup::Chapter::parse(&html).unwrap().numbered(9).0;
    // Nirmala UI has only three of the raised digits.
    for (english, font) in [("Georgia", "Georgia"), ("Nirmala UI", "Segoe UI")] {
        let look = Look {
            styles: std::rc::Rc::new(chapter.all_styles()),
            ..look(english, "Rachana", "<p>x</p>")
        };
        let lines = ["മഴ⁹b¹⁰⚑", "g¹¹"];
        let all = runs(&look, &lines);
        for (line, runs, marks, ink) in [
            (lines[0], &all[0], "⁹¹⁰⚑", Ink::Accent),
            (lines[1], &all[1], "¹¹", Ink::Soft),
        ] {
            for run in runs {
                let words = &line[run.range.clone()];
                let mark = words.chars().all(|c| marks.contains(c));
                assert!(mark || !words.contains(|c| marks.contains(c)), "{words}");
                if mark {
                    assert_eq!(run.face.font, Font::with_name(font), "{words}");
                    assert_eq!((run.ink, f32::from(run.face.size)), (ink, 22.));
                } else {
                    assert!(run.ink != Ink::Accent);
                }
            }
        }
    }
}
// A field counts letters with their signs, and asks where one of them is.
#[test]
fn the_caret_of_a_field_is_between_the_right_letters() {
    use iced::advanced::{Text, graphics::text as graphics, text, text::Paragraph as _};
    graphics::font_system()
        .write()
        .unwrap()
        .load_font(std::borrow::Cow::Borrowed(RACHANA));
    let place = |words: &str| {
        graphics::Paragraph::with_text(Text {
            content: words,
            bounds: iced::Size::INFINITE,
            size: 27.into(),
            line_height: Default::default(),
            font: Font::with_name("Rachana"),
            align_x: text::Alignment::Default,
            align_y: iced::alignment::Vertical::Top,
            shaping: text::Shaping::Advanced,
            wrapping: text::Wrapping::None,
        })
    };
    let letters =
        |words: &str| unicode_segmentation::UnicodeSegmentation::graphemes(words, true).count();
    let mut wrong = Vec::new();
    for line in [
        "മലയാളം എഴുത്ത് ഉപകരണങ്ങൾ",
        "കൊച്ചി ന്റെ സ്ത്രീ ക്ഷേത്രം",
        "Rain മഴ, and more",
        "हिन्दी में लिखो",
        "cafe\u{301} 👩‍💻 x",
    ] {
        let all = place(line);
        let at = |count| all.grapheme_position(0, count).unwrap().x;
        assert_eq!(at(0), 0.);
        // No letter is behind the one before it.
        let count = letters(line);
        for i in 0..count {
            if at(i + 1) < at(i) {
                wrong.push(format!("{line}: {} is behind {i}", i + 1));
            }
        }
        // After every word, and at the end, it is where those words end.
        for (end, _) in line
            .char_indices()
            .filter(|(_, c)| *c == ' ')
            .chain([(line.len(), ' ')])
        {
            let before = &line[..end];
            let (is, should) = (at(letters(before)), place(before).min_width());
            if (is - should).abs() > 1. {
                wrong.push(format!("{before}| at {is:.1}, not {should:.1}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
