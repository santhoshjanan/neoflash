use super::*;

fn read(html: &str) -> Chapter {
    Chapter::parse(html).unwrap_or_else(|| panic!("not read: {html}"))
}
// Each line's bold and italic words, as "b:word" and "i:word".
fn styled(chapter: &Chapter) -> Vec<String> {
    let mut out = Vec::new();
    for (i, line) in chapter.text().split('\n').enumerate() {
        for run in chapter.styles(i).into_iter().filter(|run| !run.mark) {
            let kind = match (run.bold, run.italic) {
                (true, true) => "bi",
                (true, false) => "b",
                (false, true) => "i",
                _ if run.gray => "g",
                _ => panic!("a run without a style"),
            };
            out.push(format!("{kind}:{}", &line[run.range]));
        }
    }
    out
}
const FOOTNOTE: &str =
    "<span class=\"fn\" data-note=\"a > b\" contenteditable=\"false\">\u{200b}</span>";
const FLAG: &str = r#"<span class="ph-mark" data-sid="s1" contenteditable="false">⚑</span>"#;
const GHOST: &str = r#"<p class="ghost" data-sec-id="x1">A <b>note</b></p>"#;

#[test]
fn an_untouched_chapter_is_written_back_exactly() {
    for (html, text) in [
        ("<p>One.</p><p>Two <i>three</i>.</p>", "One.\nTwo three."),
        (
            "<p>It&#39;s &quot;so&quot; &amp; &lt;x&gt;&nbsp;y</p>",
            "It's \"so\" & <x>\u{a0}y",
        ),
        (&format!("<p>a{FOOTNOTE}b{FLAG}</p>"), "a†b⚑"),
        (&format!("{GHOST}<p>a</p>{GHOST}"), "A note\na\nA note"),
        (
            r#"<p class="poetry">a<br>b</p><p class="flush">c</p>"#,
            "a\nb\nc",
        ),
        (r#"<p style="text-align: justify;" data-x="1">a</p>"#, "a"),
        (
            r#"<p class="litrpg">HP <font color="red">9</font></p>"#,
            "HP 9",
        ),
        ("<p>a</p>\r\n<!-- note -->\r\n<p>b\r\nc</p>\r\n", "a\nb\nc"),
        ("<p>a</p>loose words<p>b</p>", "a\nloose words\nb"),
        ("<P CLASS=\"flush\">a<BR/>b</P>", "a\nb"),
        ("<p>a<br></p><p><br></p><p>b<br><br></p>", "a\n\nb\n"),
        ("<p class=\"scene-break\">***</p><p>x</p>", "***\nx"),
        ("<p>caf&eacute;</p><p class='odd'>q</p>", "caf&eacute;\nq"),
        ("\u{feff}<p>a</p>", "a"),
        ("just words", "just words"),
        ("<p>a &amp;lt; b < c</p>", "a &lt; b < c"),
        ("", ""),
        (GHOST, "A note"),
    ] {
        let chapter = read(html);
        assert_eq!(chapter.html(), html);
        assert_eq!(chapter.text(), text, "{html}");
    }
    for broken in [
        "<p>open",
        "<p>a<p>b</p></p>",
        "<p>a <i",
        "<script>'<p>x</p>'</script>",
        "<p class=\"ghost\">a",
    ] {
        assert!(Chapter::parse(broken).is_none(), "{broken}");
    }
}
#[test]
fn editing_one_paragraph_leaves_the_others_byte_for_byte() {
    let (first, last) = ("<p >It&#39;s</p>\r\n", "<P data-a='1'>&quot;c&quot;</P> ");
    let mut chapter = read(&format!("{first}<p>b&#39;s</p>{last}"));
    chapter.replace((1, 0), (1, 1), "B&").unwrap();
    assert_eq!(chapter.html(), format!("{first}<p>B&amp;'s</p>{last}"));
}
#[test]
fn styles_survive_typing_inside_beside_and_across_them() {
    for (html, from, to, text, result) in [
        ("<p>x<i>ab</i>y</p>", 2, 2, "-", "<p>x<i>a-b</i>y</p>"),
        ("<p>x<i>ab</i>y</p>", 3, 3, "-", "<p>x<i>ab-</i>y</p>"),
        ("<p>x<i>ab</i>y</p>", 1, 1, "-", "<p>x-<i>ab</i>y</p>"),
        ("<p>x<em>ab</em>y</p>", 1, 3, "-", "<p>x<em>-</em>y</p>"),
        (
            "<p>x<b>ab</b><i>cd</i>y</p>",
            2,
            4,
            "",
            "<p>x<b>a</b><i>d</i>y</p>",
        ),
        (
            "<p><b>a<i>b</i></b><i>c</i></p>",
            3,
            3,
            "d",
            "<p><b>a<i>b</i></b><i>cd</i></p>",
        ),
        (
            "<p>a<u>b<sub>c</sub></u>d</p>",
            4,
            4,
            "e",
            "<p>a<u>b<sub>c</sub></u>de</p>",
        ),
        ("<p><i>ab</i></p>", 0, 2, "", "<p><br></p>"),
    ] {
        let mut chapter = read(html);
        chapter.replace((0, from), (0, to), text).unwrap();
        assert_eq!(chapter.html(), result, "{html}");
    }
    // An i inside an i is upright, as NEO shows it.
    assert_eq!(
        styled(&read(
            "<p>a<b>b<i>c<i>d</i></i></b></p><p><i>e</i></p><p><i>f<br>g</i>h</p>"
        )),
        ["b:b", "bi:c", "b:d", "i:e", "i:f", "i:g"]
    );
}
#[test]
fn bold_and_italic_can_be_switched() {
    use Style::*;
    for (html, from, to, style, result) in [
        ("<p>abc</p>", 1, 2, Italic, "<p>a<i>b</i>c</p>"),
        ("<p>a<i>b</i>c</p>", 0, 3, Bold, "<p><b>a<i>b</i>c</b></p>"),
        ("<p>a<i>b</i>c</p>", 0, 3, Italic, "<p><i>abc</i></p>"),
        (
            "<p><em>abc</em></p>",
            1,
            2,
            Italic,
            "<p><em>a</em>b<em>c</em></p>",
        ),
        (
            "<p><strong>a</strong><u>b</u></p>",
            0,
            1,
            Bold,
            "<p>a<u>b</u></p>",
        ),
        ("<p><i>a<i>b</i></i></p>", 1, 2, Italic, "<p><i>ab</i></p>"),
        ("<p>a<b>b</b></p>", 1, 1, Bold, "<p>a<b>b</b></p>"),
    ] {
        let mut chapter = read(html);
        chapter.toggle((0, from), (0, to), style).unwrap();
        assert_eq!(chapter.html(), result, "{html}");
    }
    let html = "<p>a</p><p class=\"scene-break\">***</p><p>b</p>";
    let mut chapter = read(html);
    chapter.toggle((0, 0), (2, 1), Bold).unwrap();
    assert_eq!(
        chapter.html(),
        "<p><b>a</b></p><p class=\"scene-break\">***</p><p><b>b</b></p>"
    );
    chapter.toggle((2, 1), (0, 0), Bold).unwrap();
    assert_eq!(chapter.html(), html);
    let mut chapter = read("<p>a</p><p class=\"litrpg\">b</p>");
    let before = chapter.clone();
    assert!(chapter.toggle((0, 0), (1, 1), Bold).is_err() && chapter == before);
}
#[test]
fn pasted_markup_is_only_text() {
    let mut chapter = read("<p>[]</p>");
    chapter
        .replace((0, 1), (0, 1), "<b>x</b> & y\r\nz\u{a0}")
        .unwrap();
    assert_eq!(
        chapter.html(),
        "<p>[&lt;b&gt;x&lt;/b&gt; &amp; y</p><p>z&nbsp;]</p>"
    );
    assert_eq!(chapter.text(), "[<b>x</b> & y\nz\u{a0}]");
}
#[test]
fn a_flag_cannot_be_lost_and_a_footnote_goes_whole() {
    let mut chapter = read(&format!("<p>ab{FOOTNOTE}cd</p><p>e</p>"));
    chapter.replace((0, 1), (0, 6), "x").unwrap();
    assert_eq!(chapter.html(), "<p>axd</p><p>e</p>");
    for mark in [FLAG] {
        let mut chapter = read(&format!("<p>ab{mark}cd</p><p>e</p>"));
        let before = chapter.clone();
        // The mark is three bytes long on the page.
        for (from, to) in [
            ((0, 1), (0, 6)),
            ((0, 2), (0, 5)),
            ((0, 0), (1, 1)),
            ((0, 0), (1, 0)),
        ] {
            assert!(chapter.replace(from, to, "x").is_err() && chapter == before);
            assert!(chapter.replace(from, to, "").is_err() && chapter == before);
        }
        chapter.replace((0, 1), (0, 2), "B").unwrap();
        chapter.replace((0, 5), (0, 5), "C").unwrap();
        chapter.replace((0, 2), (0, 2), "\n").unwrap();
        assert_eq!(chapter.html(), format!("<p>aB</p><p>{mark}Ccd</p><p>e</p>"));
    }
}
const HIDDEN: &str = "<!-- n -->";
#[test]
fn hidden_notes_outlive_the_lines_around_them() {
    let mut chapter = read(&format!("<p>a</p>{HIDDEN}<p>b</p><p>c</p>"));
    chapter.replace((0, 1), (1, 1), "").unwrap();
    assert_eq!(chapter.html(), format!("<p>a</p>{HIDDEN}<p>c</p>"));
    chapter.replace((0, 1), (1, 1), "").unwrap();
    assert_eq!(chapter.html(), format!("<p>a</p>{HIDDEN}"));
    chapter.replace((0, 0), (0, 1), "x\ny").unwrap();
    assert_eq!(chapter.html(), format!("<p>x</p><p>y</p>{HIDDEN}"));

    // A new line above keeps the note with the line it belongs to.
    let mut chapter = read(&format!("<p>a</p>{HIDDEN}<p>b</p>"));
    chapter.replace((1, 0), (1, 0), "\n").unwrap();
    assert_eq!(
        chapter.html(),
        format!("<p>a</p><p><br></p>{HIDDEN}<p>b</p>")
    );
}
#[test]
fn a_section_break_goes_whole() {
    const BREAK: &str = "<p class=\"scene-break\">***</p>";
    let html = format!("<p>a</p>{BREAK}<p class=\"flush\">b</p>");
    for (from, to, result, range) in [
        // Backspace after it, and Delete before it.
        (
            (1, 3),
            (2, 0),
            "<p>a</p><p class=\"flush\">b</p>",
            ((1, 0), (2, 0)),
        ),
        (
            (0, 1),
            (1, 0),
            "<p>a</p><p class=\"flush\">b</p>",
            ((0, 1), (1, 3)),
        ),
        (
            (1, 2),
            (1, 3),
            "<p>a</p><p><br></p><p class=\"flush\">b</p>",
            ((1, 0), (1, 3)),
        ),
        ((0, 0), (2, 1), "<p><br></p>", ((0, 0), (2, 1))),
        (
            (1, 1),
            (2, 1),
            "<p>a</p><p class=\"flush\"><br></p>",
            ((1, 0), (2, 1)),
        ),
        (
            (0, 0),
            (1, 2),
            "<p><br></p><p class=\"flush\">b</p>",
            ((0, 0), (1, 3)),
        ),
    ] {
        let mut chapter = read(&html);
        assert_eq!(chapter.replace(from, to, "").unwrap(), range);
        assert_eq!(chapter.html(), result);
    }
    for (from, to, text) in [
        ((1, 1), (1, 1), "x"),
        ((1, 3), (1, 3), "x"),
        ((1, 0), (1, 0), "x"),
        ((1, 1), (1, 2), "x"),
        ((1, 1), (1, 1), "\n"),
        ((0, 0), (1, 2), "x"),
        ((1, 1), (2, 1), "x"),
    ] {
        let mut chapter = read(&html);
        let before = chapter.clone();
        assert!(chapter.replace(from, to, text).is_err() && chapter == before);
    }
    let mut chapter = read(&html);
    chapter.replace((1, 3), (1, 3), "\nnew").unwrap();
    chapter.replace((1, 0), (1, 0), "old\n").unwrap();
    assert_eq!(
        chapter.html(),
        format!("<p>a</p><p>old</p>{BREAK}<p>new</p><p class=\"flush\">b</p>")
    );
    // An empty line beside it goes first.
    let mut chapter = read(&format!("{BREAK}<p><br></p>"));
    chapter.replace((0, 3), (1, 0), "").unwrap();
    assert_eq!(chapter.html(), BREAK);
}
#[test]
fn unknown_formatting_is_read_only_where_it_stands() {
    for odd in [
        r#"<p class="litrpg">HP</p>"#,
        r#"<p><font color="red">HP</font></p>"#,
        "<p><b>H<i>P</b></i></p>",
        "<p><b class=\"x\">HP</b></p>",
        "<p>HP&hearts;</p>",
        "<p>HP&copy it</p>",
        "<p>H<!-- c -->P</p>",
        "<p class=odd>HP</p>",
        "<p>HP&#13;</p>",
        "<p>HP&#x99;</p>",
        "<p>HP<span class=\"fn\">x</p>",
        "HP",
    ] {
        let html = format!("<p>a</p>{odd}<p>b</p>");
        let mut chapter = read(&html);
        let end = chapter.text().split('\n').nth(1).unwrap().len();
        let before = chapter.clone();
        for (from, to, text) in [
            ((1, 1), (1, 1), "x"),
            ((1, 0), (1, 1), ""),
            ((0, 0), (2, 1), ""),
            ((0, 1), (1, 0), ""),
            ((1, end), (2, 0), ""),
            ((1, end), (1, end), "x"),
        ] {
            assert!(
                chapter.replace(from, to, text).is_err() && chapter == before,
                "{odd}"
            );
        }
        chapter.replace((0, 1), (0, 1), "A").unwrap();
        chapter.replace((2, 0), (2, 0), "B").unwrap();
        chapter.replace((1, end), (1, end), "\nnew").unwrap();
        assert_eq!(chapter.html(), format!("<p>aA</p>{odd}<p>new</p><p>Bb</p>"));
    }
    // Loose words cannot run together, because the paragraph between them holds them apart.
    let mut chapter = read("one<p>a</p>two");
    assert!(chapter.replace((0, 3), (1, 1), "").is_err());
}
#[test]
fn paragraphs_split_and_join_as_in_neo() {
    for (html, at, result) in [
        (
            r#"<p id="a" data-x="1" style="text-align: justify;">ab</p>"#,
            1,
            r#"<p id="a" data-x="1" style="text-align: justify;">a</p><p style="text-align: justify;">b</p>"#,
        ),
        (
            r#"<p class="poetry" style="text-align: right;">ab</p>"#,
            1,
            r#"<p class="poetry" style="text-align: right;">a</p><p>b</p>"#,
        ),
        ("<p>x<i>ab</i></p>", 2, "<p>x<i>a</i></p><p><i>b</i></p>"),
        (r#"<p id="a">ab</p>"#, 0, r#"<p><br></p><p id="a">ab</p>"#),
        (
            r#"<p id="a">ab&#39;</p>"#,
            3,
            r#"<p id="a">ab&#39;</p><p><br></p>"#,
        ),
        ("", 0, "<p><br></p><p><br></p>"),
    ] {
        let mut chapter = read(html);
        chapter.replace((0, at), (0, at), "\n").unwrap();
        assert_eq!(chapter.html(), result, "{html}");
    }
    let mut chapter = read(r#"<p class="flush">a</p><p class="poetry"><i>b</i><br>c</p>"#);
    chapter.replace((0, 1), (1, 0), "").unwrap();
    assert_eq!(chapter.html(), r#"<p class="flush">a<i>b</i><br>c</p>"#);
    assert_eq!(chapter.text(), "ab\nc");
    chapter.replace((0, 2), (1, 0), " ").unwrap();
    assert_eq!(chapter.html(), r#"<p class="flush">a<i>b</i> c</p>"#);
}
#[test]
fn neos_caret_is_found_among_hidden_notes() {
    let html = format!(
        "{GHOST}<p>മഴ 👩 x</p>{GHOST}{GHOST}<p class=\"poetry\">ab<br>c{FOOTNOTE}d</p><p>&amp;b</p>"
    );
    let chapter = read(&html);
    for (paragraph, units, place) in [
        (0, 5, (0, 5)),
        (1, 0, (1, 0)),
        (1, 2, (1, "മഴ".len())),
        // Inside a letter or a surrogate pair, the caret goes before it.
        (1, 4, (1, "മഴ ".len())),
        (1, 5, (1, "മഴ 👩".len())),
        (1, 99, (1, "മഴ 👩 x".len())),
        (2, 1, (2, 1)),
        (4, 1, (4, 1)),
        (4, 2, (4, 2)),
        (4, 3, (5, 1)),
        (4, 4, (5, "c†".len())),
        (4, 5, (5, "c†d".len())),
        (5, 1, (6, 1)),
        (99, 9, (6, 2)),
    ] {
        assert_eq!(
            chapter.place(paragraph, units),
            place,
            "{paragraph} {units}"
        );
    }
    assert_eq!(read("<p>കെ</p>").place(0, 1), (0, 0));
    assert_eq!(read("").place(3, 3), (0, 0));
    assert_eq!(read(&format!("<p>a</p>{GHOST}")).place(1, 0), (1, 0));
}
#[test]
fn malayalam_code_points_are_unchanged() {
    let sheet = include_str!("../docs/testing.md").replace("\r\n", "\n");
    let sheet = sheet.split("## Malayalam review sheet").nth(1).unwrap();
    let both = "ന്\u{200d} ൻ ക്\u{200c}ഷ";
    let sheet = format!("{sheet}\n{both}");
    let mut chapter = read("<p>x</p>");
    chapter.replace((0, 0), (0, 1), &sheet).unwrap();
    assert_eq!(chapter.text(), sheet);
    let mut again = read(&chapter.html());
    assert_eq!(again.text(), sheet);
    let last = sheet.split('\n').count() - 1;
    again
        .toggle((last, 0), (last, both.len()), Style::Italic)
        .unwrap();
    assert!(again.html().ends_with(&format!("<p><i>{both}</i></p>")));
}
#[test]
fn any_edit_keeps_text_and_file_in_step() {
    let start = format!(
        "{GHOST}<p>It&#39;s <i>മഴ</i> <b>and <i>ക്ഷ</i></b>.</p><p class=\"poetry\">one<br>two</p>\
         <p class=\"scene-break\">***</p>\r\n<p style=\"text-align: right;\">a{FOOTNOTE}b</p>{GHOST}\
         <p class=\"litrpg\">HP 9</p><!-- n --><p>loose</p>words<p><br></p>"
    );
    let words = [
        "",
        "",
        "",
        "x",
        "മ",
        "\n",
        "a\nb",
        "ക്ഷ ",
        "<i>&",
        "\u{a0}",
        "***",
        "\n\n",
    ];
    for seed in 1..=20_u64 {
        let mut state = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15);
        let mut random = |below: usize| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 16) as usize % below
        };
        let mut chapter = read(if seed % 2 == 0 { &start } else { "" });
        let (mut text, mut done, mut splits) = (chapter.text(), 0, 0);
        for step in 0..100 {
            let spots: Vec<usize> = text
                .char_indices()
                .map(|(i, _)| i)
                .chain([text.len()])
                .collect();
            let a = random(spots.len());
            let b = (a + random(6)).min(spots.len() - 1);
            let place = |at: usize| {
                let line = text[..at].matches('\n').count();
                (line, at - text[..at].rfind('\n').map_or(0, |i| i + 1))
            };
            let at = |(line, column): Place| {
                let start: usize = text.split('\n').take(line).map(|l| l.len() + 1).sum();
                start + column
            };
            let (from, to) = (place(spots[a]), place(spots[b]));
            let before = chapter.clone();
            let what = format!(
                "seed {seed}, step {step}: {from:?} {to:?} in {}",
                before.html()
            );
            if random(5) == 0 {
                let style = if random(2) == 0 {
                    Style::Bold
                } else {
                    Style::Italic
                };
                if chapter.toggle(from, to, style).is_err() {
                    assert_eq!(chapter, before, "{what}");
                }
            } else {
                let word = words[random(words.len())];
                match chapter.replace(to, from, word) {
                    Ok((from, to)) => {
                        let (from, to) = (at(from), at(to));
                        text.replace_range(from..to, word);
                        done += 1;
                    }
                    Err(Protected) => assert_eq!(chapter, before, "{what}"),
                }
            }
            // Splitting anywhere and joining again loses nothing but empty lines.
            if let Some((upper, lower)) = chapter.split((from.0, 0))
                && let Some((whole, _)) = upper.joined(&lower)
            {
                let words = |c: &Chapter| -> String {
                    let text = c.text().replace("***", "");
                    text.chars().filter(|c| !c.is_whitespace()).collect()
                };
                assert_eq!(words(&whole), words(&chapter), "{what}");
                let notes = |c: &Chapter| c.html().matches(HIDDEN).count();
                assert_eq!(notes(&whole), notes(&chapter), "{what}");
                splits += 1;
            }
            assert_eq!(chapter.text(), text, "{what}");
            let again = read(&chapter.html());
            assert_eq!(again.html(), chapter.html(), "{what}");
            assert_eq!(again.text(), text, "{what} became {}", chapter.html());
            assert_eq!(styled(&again), styled(&chapter), "{what}");
            // A footnote is there as long as its number is on the page.
            let (notes, shown) = (chapter.html().matches(FOOTNOTE).count(), text.matches('†'));
            assert_eq!(notes, shown.count(), "{what}");
            for kept in [HIDDEN, "<p class=\"litrpg\">HP 9</p>", "words"] {
                if seed % 2 == 0 {
                    assert_eq!(
                        chapter.html().matches(kept).count(),
                        start.matches(kept).count(),
                        "{what}"
                    );
                }
            }
        }
        assert!(done > 25, "seed {seed} made only {done} changes");
        assert!(splits > 30, "seed {seed} made only {splits} splits");
    }
}
// Presses Enter as the page does, and gives the upper and, after a split, the lower text.
fn press(html: &str, mut at: Place, times: usize) -> (String, Option<String>) {
    let mut chapter = read(html);
    for run in 1..=times {
        match chapter.enter(at, run) {
            Enter::Nothing => {}
            Enter::Line => {
                chapter.replace(at, at, "\n").unwrap();
                at = (at.0 + 1, 0);
            }
            Enter::Plain => chapter = chapter.make_plain(at).unwrap(),
            Enter::Break => (chapter, at) = chapter.make_break(at).unwrap(),
            Enter::Split => {
                let (upper, lower) = chapter.split(at).unwrap();
                assert_eq!(run, times);
                return (upper.html(), Some(lower.html()));
            }
        }
        assert_eq!(read(&chapter.html()).text(), chapter.text());
    }
    (chapter.html(), None)
}
#[test]
fn one_two_and_three_enters_match_neo() {
    let justified = "<p style=\"text-align: justify;\">";
    for (html, at, one, two, three) in [
        (
            "<p>One two</p>".to_owned(),
            4,
            "<p>One </p><p>two</p>".to_owned(),
            format!("<p>One </p>{PAUSE}<p>two</p>"),
            ("<p>One </p>".to_owned(), "<p>two</p>".to_owned()),
        ),
        (
            "<p>One</p>".into(),
            3,
            "<p>One</p><p><br></p>".into(),
            format!("<p>One</p>{PAUSE}<p><br></p>"),
            ("<p>One</p>".into(), "<p><br></p>".into()),
        ),
        (
            format!("{justified}One</p>"),
            3,
            format!("{justified}One</p>{justified}<br></p>"),
            format!("{justified}One</p>{PAUSE}{justified}<br></p>"),
            (
                format!("{justified}One</p>"),
                format!("{justified}<br></p>"),
            ),
        ),
        (
            "<p>a <i>b c</i></p>".into(),
            4,
            "<p>a <i>b </i></p><p><i>c</i></p>".into(),
            format!("<p>a <i>b </i></p>{PAUSE}<p><i>c</i></p>"),
            ("<p>a <i>b </i></p>".into(), "<p><i>c</i></p>".into()),
        ),
    ] {
        assert_eq!(press(&html, (0, at), 1), (one, None));
        assert_eq!(press(&html, (0, at), 2), (two, None));
        assert_eq!(press(&html, (0, at), 3), (three.0, Some(three.1)));
    }
    // A single press never makes a break beside words, and a held key never does.
    let two = read("<p>One</p><p>two</p>");
    assert_eq!(two.enter((1, 0), 1), Enter::Line);
    assert_eq!(two.enter((1, 1), 2), Enter::Line);
    assert_eq!(two.enter((0, 0), 2), Enter::Line);
    assert_eq!(two.enter((1, 0), 0), Enter::Line);
    let empty = read("<p>One</p><p><br></p>");
    assert_eq!(empty.enter((1, 0), 1), Enter::Break);
    assert_eq!(empty.enter((1, 0), 0), Enter::Line);
    assert_eq!(read("").enter((0, 0), 3), Enter::Line);
}
#[test]
fn enter_on_a_break_or_in_poetry_follows_neo() {
    let pause = read(&format!("<p>a</p>{PAUSE}<p>b</p>"));
    for column in [0, 3] {
        assert_eq!(pause.enter((1, column), 1), Enter::Nothing);
    }
    let last = read(PAUSE);
    assert_eq!(
        (last.enter((0, 3), 1), last.enter((0, 0), 1)),
        (Enter::Line, Enter::Nothing)
    );
    let poem = "<p>a</p><p class=\"poetry\">b</p><p class=\"poetry\"><br></p>";
    let chapter = read(poem);
    assert_eq!(chapter.enter((1, 0), 3), Enter::Line);
    assert_eq!(chapter.enter((2, 0), 1), Enter::Plain);
    assert!(
        press(poem, (2, 0), 1)
            .0
            .ends_with("poetry\">b</p><p><br></p>")
    );
}
#[test]
fn a_split_keeps_untouched_paragraphs_exactly() {
    let above = format!("{GHOST}<p >It&#39;s</p>");
    let below = format!(
        "{GHOST}<p>&quot;b&quot;</p><!-- c -->\r\n<p class=\"litrpg\">HP 9</p><p>d{FOOTNOTE}{FLAG}</p>{GHOST}"
    );
    let chapter = read(&format!("{above}{PAUSE}{below}"));
    assert_eq!(chapter.enter((3, 0), 3), Enter::Split);
    let (upper, lower) = chapter.split((3, 0)).unwrap();
    assert_eq!((upper.html(), lower.html()), (above, below));
}
#[test]
fn a_split_leaves_no_empty_lines_at_the_seam() {
    let blank = "<p><br></p>";
    let html = format!("<p>a</p>{blank}{blank}{PAUSE}{blank}{GHOST}{blank}<p>b</p>{blank}");
    let (upper, lower) = read(&html).split((4, 0)).unwrap();
    assert_eq!(upper.html(), "<p>a</p>");
    assert_eq!(lower.html(), format!("{GHOST}{blank}<p>b</p>{blank}"));
    let (upper, lower) = read("<p>b</p>").split((0, 0)).unwrap();
    assert_eq!(
        (upper.html(), lower.html()),
        (blank.into(), "<p>b</p>".into())
    );
    let (upper, lower) = read(&format!("{blank}{PAUSE}{blank}"))
        .split((2, 0))
        .unwrap();
    assert_eq!((upper.html(), lower.html()), (blank.into(), blank.into()));
}
#[test]
fn joining_undoes_a_split() {
    for (above, below) in [
        ("<p>a</p>".to_owned(), "<p>b</p>".to_owned()),
        (
            format!("<p>a{FOOTNOTE}</p>{GHOST}"),
            format!("{GHOST}<p>b</p>"),
        ),
        (
            "<p class=\"poetry\">a<br>b</p>".into(),
            "<p class=\"litrpg\">HP</p>\r\n".into(),
        ),
        ("<p>a</p>loose".into(), "<p>b</p>words".into()),
    ] {
        let whole = read(&format!("{above}{below}"));
        let line = read(&above).text().split('\n').count();
        let (joined, at) = read(&above).joined(&read(&below)).unwrap();
        assert_eq!((joined.html(), at), (whole.html(), line));
        let (upper, lower) = joined.split((line, 0)).unwrap();
        assert_eq!(upper.joined(&lower).unwrap().0.html(), whole.html());
    }
    // These words would run together into one line.
    assert!(read("<p>a</p>one").joined(&read("two<p>b</p>")).is_none());
    assert_eq!(read("").joined(&read("<p>b</p>")).unwrap().1, 0);
}
#[test]
fn a_new_chapter_is_aligned_like_the_story() {
    let para = |align: &str, words: &str| format!("<p style=\"text-align: {align};\">{words}</p>");
    for (html, expected) in [
        (
            para("justify", "a") + "<p>b</p>" + &para("justify", "c"),
            Some("justify"),
        ),
        (para("right", "a") + "<p>b</p>", Some("")),
        ("<p>b</p>".to_owned() + &para("center", "a"), Some("center")),
        (para("start", "a"), Some("")),
        ("<p class=\"poetry\">a</p>".into(), None),
        (format!("{PAUSE}{}", para("right", "<br>")), None),
    ] {
        assert_eq!(read(&html).alignment(), expected, "{html}");
    }
    assert_eq!(Chapter::blank("").html(), "<p><br></p>");
    let blank = Chapter::blank("justify").html();
    assert_eq!(blank, "<p style=\"text-align: justify;\"><br></p>");
}
#[test]
fn hidden_notes_and_marks_are_not_empty() {
    for empty in ["", "<p><br></p>", "<p> &nbsp;</p><p></p>", GHOST] {
        assert!(read(empty).is_empty(), "{empty}");
    }
    for full in [
        format!("<p>{FOOTNOTE}</p>"),
        format!("<p>{FLAG}</p>"),
        PAUSE.into(),
        "<p class=\"litrpg\"></p>".into(),
        "<p>മ</p>".into(),
    ] {
        assert!(!read(&full).is_empty(), "{full}");
    }
}
#[test]
fn malayalam_splits_only_between_whole_letters() {
    let line = "“നീ എവിടെയാണ്?” ശ്വാസോച്ഛ്വാസം ന്\u{200d} ൻ ക്\u{200c}ഷ";
    let html = format!("<p>{line}</p>");
    for (at, _) in line.grapheme_indices(true).skip(1) {
        let (upper, lower) = press(&html, (0, at), 3);
        let words = read(&upper).text() + &read(&lower.unwrap()).text();
        assert_eq!(words, line);
    }
}

const NOTE: &str = r#"<p class="ghost" data-sec-id="x1">Note</p>"#;
#[test]
fn a_gray_line_is_shown_and_saved_unchanged() {
    let html = format!("<p>a</p>{NOTE}");
    let chapter = read(&html);
    assert_eq!((chapter.text().as_str(), chapter.html()), ("a\nNote", html));
    assert!(chapter.styles(1)[0].gray && chapter.styles(0).is_empty());
}
#[test]
fn typing_on_a_gray_line_makes_it_prose() {
    let start = format!("<p>a</p>{NOTE}");
    let mut chapter = read(&start);
    let range = chapter.replace((1, 2), (1, 2), "W").unwrap();
    assert_eq!(range, ((1, 0), (1, 4)));
    assert_eq!(chapter.html(), r#"<p>a</p><p data-sec-id="x1">W</p>"#);

    // A new line beside it is not writing on it.
    let mut chapter = read(&start);
    chapter.replace((1, 4), (1, 4), "\n").unwrap();
    assert!(chapter.html().starts_with(&start), "{}", chapter.html());

    // Bold for a selection passes over the gray line.
    let mut chapter = read(&start);
    chapter.toggle((0, 0), (1, 4), Style::Bold).unwrap();
    assert_eq!(chapter.html(), format!("<p><b>a</b></p>{NOTE}"));
    assert!(chapter.toggle((1, 0), (1, 4), Style::Bold).is_err());

    // Taking letters away leaves the rest as the writer's own.
    let mut chapter = read(&start);
    chapter.replace((1, 0), (1, 1), "").unwrap();
    assert_eq!(chapter.html(), r#"<p>a</p><p data-sec-id="x1">ote</p>"#);
}
#[test]
fn ghost_lines_are_not_counted() {
    assert_eq!(read(&format!("<p>one two</p>{NOTE}")).count(Unit::Words), 2);
    assert!(read(NOTE).is_empty());
}
#[test]
fn gray_lines_take_the_places_neo_gives_them() {
    let notes = |all: &[(&str, &str)]| -> Vec<(String, String)> {
        let own = all.iter().map(|(a, b)| (a.to_string(), b.to_string()));
        own.collect()
    };
    let gray =
        |id: &str, words: &str| format!("<p class=\"ghost\" data-sec-id=\"{id}\">{words}</p>");
    let pause = |id: &str| format!("<p class=\"scene-break\" data-sec-brk=\"{id}\">***</p>");
    // A note that comes before a section already on the page goes above it.
    let one = read("").with_notes(&notes(&[("b", "B & <b>")])).unwrap();
    let b = gray("b", "B &amp; &lt;b&gt;");
    assert!(one.html().ends_with(&b), "{}", one.html());
    let two = one
        .with_notes(&notes(&[("a", "A"), ("b", "B & <b>")]))
        .unwrap();
    assert!(
        two.html()
            .starts_with(&format!("{}{}", gray("a", "A"), pause("a")))
    );
    assert!(two.html().ends_with(&b));
    // Above a section with a break of its own, the new one brings its break too.
    let start = read(&format!("<p>x</p>{}{}", pause("c"), gray("c", "C")));
    let both = start.with_notes(&notes(&[("a", "A"), ("c", "C")])).unwrap();
    let order = format!(
        "<p>x</p>{}{}{}{}",
        pause("a"),
        gray("a", "A"),
        pause("c"),
        gray("c", "C")
    );
    assert_eq!(both.html(), order);
    // The first line's break leaves with it, and a page is never left without a line.
    let top = read(&format!("{}{}<p>y</p>", gray("a", "A"), pause("a")));
    assert_eq!(top.with_notes(&[]).unwrap().html(), "<p>y</p>");
    let alone = read(&gray("a", "A"));
    assert_eq!(alone.with_notes(&[]).unwrap().html(), "<p><br></p>");
    assert!(!alone.has_written("a"));
    assert!(read("<p data-sec-id=\"a\">mine</p>").has_written("a"));
}
fn page(html: &str) -> Chapter {
    Chapter::of_notes(html).unwrap()
}
#[test]
fn words_outside_a_paragraph_can_be_changed() {
    let html = "Ask <b>Appu</b><p>Tide</p>";
    let mut notes = page(html);
    assert_eq!(
        (notes.html(), notes.text()),
        (html.into(), "Ask Appu\nTide".into())
    );
    notes.replace((0, 8), (0, 8), "!").unwrap();
    assert_eq!(notes.html(), "<p>Ask <b>Appu!</b></p><p>Tide</p>");
    // The line stays as it is while another one changes.
    let mut notes = page(html);
    notes.replace((1, 4), (1, 4), "s").unwrap();
    assert_eq!(notes.html(), "Ask <b>Appu</b><p>Tides</p>");
    notes.toggle((0, 0), (0, 3), Style::Italic).unwrap();
    assert_eq!(notes.html(), "<p><i>Ask</i> <b>Appu</b></p><p>Tides</p>");
    // A chapter is read as before.
    let mut chapter = read(html);
    assert_eq!(chapter.replace((0, 8), (0, 8), "!"), Err(Protected));
}
#[test]
fn a_page_that_neo_emptied_is_empty() {
    for html in ["", "<br>", "<p><br></p>"] {
        let mut notes = page(html);
        assert!(notes.is_empty(), "{html}");
        assert_eq!((notes.html(), notes.text()), (html.into(), String::new()));
        notes.replace((0, 0), (0, 0), "മഴ").unwrap();
        assert_eq!(notes.html(), "<p>മഴ</p>");
    }
}
#[test]
fn loose_lines_never_run_together() {
    // The paragraph between them goes.
    let mut notes = page("One<p>x</p>Two");
    notes.replace((0, 3), (1, 1), "").unwrap();
    assert_eq!(notes.text(), "One\nTwo");
    assert_eq!(page(&notes.html()).text(), "One\nTwo");
    let mut notes = page("One<p>x</p><ul><li>Two</li></ul>");
    notes.replace((0, 3), (1, 1), "").unwrap();
    assert_eq!(notes.html(), "<p>One</p><ul><li>Two</li></ul>");
}
#[test]
fn what_is_not_known_on_a_page_stays() {
    let odd = "<ul><li>Salt</li></ul><p><img src=\"a.png\"></p><p><a href=\"x\">y</a></p>";
    let mut notes = page(&format!("Ask{odd}<p>Tide</p>"));
    let last = notes.text().matches('\n').count();
    notes.replace((last, 4), (last, 4), "s").unwrap();
    assert_eq!(notes.html(), format!("Ask{odd}<p>Tides</p>"));
    assert_eq!(notes.replace((0, 0), (0, 0), "x"), Err(Protected));
    // Spaces and comments around loose words are not words.
    let html = "\n  Ask\n  <p>Tide</p><!-- a -->\n";
    let mut notes = page(html);
    assert_eq!(
        (notes.html(), notes.text()),
        (html.into(), "Ask\nTide".into())
    );
    notes.replace((0, 3), (0, 3), "!").unwrap();
    assert_eq!(notes.html(), "\n  <p>Ask!</p>\n  <p>Tide</p><!-- a -->\n");
}
#[test]
fn a_changed_page_reads_the_same_again() {
    let pages = [
        "One<p>two</p>മഴ <i>x</i><p>four</p>",
        "<br><p>two</p>three<br>four",
        "One<ul><li>Two</li></ul><p>x</p>Three<p><br></p>",
    ];
    let mut changed = 0;
    for html in pages {
        let whole = page(html);
        let text = whole.text();
        let mut places = Vec::new();
        for (line, words) in text.split('\n').enumerate() {
            let all = words.char_indices().map(|(i, _)| i).chain([words.len()]);
            places.extend(all.map(|column| (line, column)));
        }
        for (i, from) in places.iter().enumerate() {
            for to in &places[i..] {
                for new in ["", "a", "\n", "a\nb"] {
                    let mut notes = whole.clone();
                    if notes.replace(*from, *to, new).is_ok() {
                        let again = page(&notes.html());
                        assert_eq!(again.text(), notes.text(), "{html} {from:?} {to:?} {new:?}");
                        changed += 1;
                    }
                }
            }
        }
    }
    assert!(changed > 1_000, "{changed}");
}
