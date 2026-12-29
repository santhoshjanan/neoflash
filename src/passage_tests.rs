use super::super::*;
use super::Passage;

fn read(html: &str) -> Chapter {
    Chapter::parse(html).unwrap_or_else(|| panic!("not read: {html}"))
}
// Every place on the page where the caret can stand.
fn places(chapter: &Chapter) -> Vec<Place> {
    let text = chapter.text();
    let lines = text.split('\n').enumerate();
    let places = |(i, line): (usize, &str)| {
        let starts = line.grapheme_indices(true).map(|(at, _)| at);
        let all: Vec<_> = starts.chain([line.len()]).map(|at| (i, at)).collect();
        all
    };
    lines.flat_map(places).collect()
}
const FLAG: &str = r#"<span class="ph-mark" data-sid="s1" contenteditable="false">⚑</span>"#;
const FOOTNOTE: &str =
    "<span class=\"fn\" data-note=\"a > b\" contenteditable=\"false\">\u{200b}</span>";

// Cuts between every two places, and puts the passage back where it was. The place is
// also found again from the words around it. Answers with those that were refused.
fn every_pair(html: &str) -> Vec<(Place, Place)> {
    let chapter = read(html);
    let all = places(&chapter);
    let mut refused = Vec::new();
    for (i, a) in all.iter().enumerate() {
        for b in &all[i + 1..] {
            let Ok((rest, passage, at)) = chapter.cut(*a, *b) else {
                refused.push((*a, *b));
                continue;
            };
            // Both files are read again, as after a restart.
            let rest = read(&rest.html());
            let (back, start, end) = rest.put(at, &passage).unwrap();
            assert_eq!(back.html(), html, "{a:?} to {b:?}: {passage:?}");
            assert!(start <= end, "{a:?} to {b:?}");
            let (before, _) = rest.around(at);
            let plain = rest.plain();
            let offsets = plain.match_indices(&before).map(|(i, _)| i + before.len());
            let found = offsets.map(|offset| rest.spot(offset, passage.gap));
            let same = |place| rest.put(place, &passage).unwrap().0.html() == html;
            assert!(
                found.into_iter().any(same),
                "{a:?} to {b:?} is not found again: {passage:?} in {}",
                rest.html()
            );
        }
    }
    refused
}

#[test]
fn a_passage_returns_character_for_character() {
    let html = format!(
        "<p>He <i>was</i></p><p>മഴ <i>പെ</i>😀</p><p class=\"scene-break\">***</p>\
         <p><br></p><p><br></p><p class=\"ghost\" data-sec-id=\"x1\">No</p>\
         <p>a{FOOTNOTE}b</p><p style=\"text-align: right;\"><b>x<i>y</i></b></p>"
    );
    // Refused: part of the gray line, and the end of a line alone. A footnote goes along.
    let chapter = read(&html);
    let text = chapter.text();
    let size: Vec<_> = text.split('\n').map(str::len).collect();
    let mut expected = Vec::new();
    let all = places(&chapter);
    for (i, a) in all.iter().enumerate() {
        for b in &all[i + 1..] {
            let inside = |p: &Place| p.0 == 5 && p.1 > 0 && p.1 < size[5];
            let end = b.0 == a.0 + 1 && a.1 > 0 && a.1 == size[a.0] && b.1 == 0 && size[b.0] > 0;
            if inside(a) || inside(b) || end {
                expected.push((*a, *b));
            }
        }
    }
    assert_eq!(every_pair(&html), expected);
    for html in [
        "<p>one</p>",
        "<p>a</p><p><br></p>",
        "<p><br></p><p>a</p>",
        "<p>a</p><p><br></p><p><br></p><p>b</p><p><br></p>",
        "<p class=\"poetry\">a<br>b<br>c</p><p class=\"flush\">d<br><br>e</p>",
        "<p>a</p>\n<!-- kept -->\n<p>b</p>\n<p>c</p>\n",
        "\n<p>a</p>\n<p class=\"scene-break\">***</p>\n<p>b</p>\n",
        "<p>a</p><p class=\"litrpg\">H <font color=\"red\">9</font></p>",
        "<p>a</p>loose<p>b</p>",
        "<p>a&nbsp;b &amp; c</p>",
    ] {
        for (a, b) in every_pair(html) {
            // Only the end of a line, or part of what is kept as it is.
            let chapter = read(html);
            let kept = |p: Place| chapter.paras[chapter.locate(p).0].kind != Kind::Prose;
            assert!(
                kept(a) || kept(b) || a.0 + 1 == b.0 && b.1 == 0,
                "{a:?} {b:?} {html}"
            );
        }
    }
}
#[test]
fn what_leaves_and_what_stays() {
    let html = "<p>One two</p><p>Three</p><p>Four five</p>";
    for (a, b, rest, passage, text, joins, at) in [
        // Words inside a paragraph, as NEO keeps them.
        (
            (0, 3),
            (0, 7),
            "<p>One</p><p>Three</p><p>Four five</p>",
            " two",
            " two",
            [true, true],
            (0, 3),
        ),
        // A whole paragraph takes its line along.
        (
            (1, 0),
            (1, 5),
            "<p>One two</p><p>Four five</p>",
            "<p>Three</p>",
            "Three",
            [false, false],
            (1, 0),
        ),
        // The end of the line above is not a part of it.
        (
            (0, 7),
            (2, 0),
            "<p>One two</p><p>Four five</p>",
            "<p>Three</p>",
            "Three",
            [false, false],
            (1, 0),
        ),
        (
            (0, 3),
            (2, 4),
            "<p>One five</p>",
            "<p> two</p><p>Three</p><p>Four</p>",
            " two\nThree\nFour",
            [true, true],
            (0, 3),
        ),
        // The last paragraph leaves an empty one.
        (
            (2, 0),
            (2, 9),
            "<p>One two</p><p>Three</p><p><br></p>",
            "<p>Four five</p>",
            "Four five",
            [false, false],
            (2, 0),
        ),
    ] {
        let (kept, out, place) = read(html).cut(b, a).unwrap();
        assert_eq!(kept.html(), rest);
        assert_eq!((&out.html[..], &out.text[..]), (passage, text));
        assert_eq!((out.joins, place), (joins, at), "{text}");
    }
    // Nothing but the end of a line.
    assert_eq!(read(html).cut((0, 7), (1, 0)), Err(Protected));
    assert_eq!(read(html).cut((1, 2), (1, 2)), Err(Protected));
}
#[test]
fn part_of_what_cannot_be_written_back_stays() {
    let gray = "<p class=\"ghost\">A note</p><p>e</p>";
    let game = "<p class=\"litrpg\">HP</p><p>e</p>";
    for html in [gray, game] {
        let chapter = read(html);
        assert_eq!(chapter.cut((0, 1), (1, 1)), Err(Protected), "{html}");
        let whole = chapter.text().find('\n').unwrap();
        let (_, passage, _) = chapter.cut((0, 0), (0, whole)).unwrap();
        assert_eq!(passage.html, html.strip_suffix("<p>e</p>").unwrap());
    }
    // A flag goes with the words around it, and a copy leaves it where it is.
    let chapter = read(&format!("<p>ab{FLAG}cd</p>"));
    let end = "ab⚑cd".len();
    let cut = chapter.lifted((0, 0), (0, end), true).unwrap();
    assert!(cut.html.contains("ph-mark"));
    let copy = chapter.copied((0, 0), (0, end)).unwrap();
    assert!(!copy.html.contains("ph-mark"));
}
#[test]
fn a_passage_can_go_where_it_was_not() {
    let whole = |html: &str| Passage {
        html: html.into(),
        text: String::new(),
        joins: [false; 2],
        gap: 0,
        line: false,
    };
    let part = |html: &str| Passage {
        joins: [true; 2],
        ..whole(html)
    };
    let put = |html: &str, at: Place, passage: &Passage| {
        let (chapter, start, end) = read(html).put(at, passage).unwrap();
        (chapter.html(), start, end)
    };
    let html = "<p>ab</p><p>cd</p>";
    // A whole paragraph never splits another one.
    assert_eq!(
        put(html, (0, 1), &whole("<p>x</p><p>y</p>")),
        ("<p>ab</p><p>x</p><p>y</p><p>cd</p>".into(), (1, 0), (2, 1))
    );
    assert_eq!(
        put(html, (0, 0), &whole("<p>x</p>")).0,
        "<p>x</p><p>ab</p><p>cd</p>"
    );
    assert_eq!(
        put(html, (1, 1), &part("<i>x</i>")),
        ("<p>ab</p><p>c<i>x</i>d</p>".into(), (1, 1), (1, 2))
    );
    // Half paragraphs open the one they come into.
    let halves = part("<p>x</p><p>y</p>");
    assert_eq!(put(html, (0, 1), &halves).0, "<p>ax</p><p>yb</p><p>cd</p>");
    let upper = Passage {
        joins: [true, false],
        ..halves.clone()
    };
    assert_eq!(
        put(html, (0, 1), &upper).0,
        "<p>ax</p><p>y</p><p>b</p><p>cd</p>"
    );
    let lower = Passage {
        joins: [false, true],
        ..halves.clone()
    };
    assert_eq!(
        put(html, (0, 1), &lower).0,
        "<p>a</p><p>x</p><p>yb</p><p>cd</p>"
    );
    // Not into a break, or a gray line.
    let pause = "<p class=\"scene-break\">***</p><p>a</p>";
    assert_eq!(
        put(pause, (0, 3), &part("x")).0,
        "<p class=\"scene-break\">***</p><p>x</p><p>a</p>"
    );
    // An empty chapter's line is used.
    assert_eq!(put("", (0, 0), &whole("<p>x</p>")).0, "<p>x</p>");
    assert_eq!(put("<p><br></p>", (0, 0), &part("x")).0, "<p>x</p>");
    // Words written since on the line that was left stay a paragraph of their own.
    let (_, last, at) = read(html).cut((1, 0), (1, 2)).unwrap();
    assert_eq!(
        put("<p>ab</p><p>new</p>", at, &last).0,
        "<p>ab</p><p>cd</p><p>new</p>"
    );
    // What NeoFlash cannot read is not put anywhere.
    for broken in ["<p>x", "<font>x</font>"] {
        assert_eq!(read(html).put((0, 1), &part(broken)), Err(Protected));
    }
}
#[test]
fn the_words_around_are_neos() {
    // NEO counts a footnote's hidden character, and nothing between paragraphs.
    let chapter = read(&format!(
        "<p>One{FOOTNOTE}</p><p class=\"ghost\">A note</p><p>two<br>three</p>"
    ));
    assert_eq!(chapter.plain(), "One\u{200b}A notetwothree");
    assert_eq!(
        chapter.around((2, 3)),
        ("One\u{200b}A notetwo".into(), "three".into())
    );
    // At most 60 UTF-16 units, and no half of an emoji.
    let long = format!("<p>{}|c{}</p>", "a😀".repeat(30), "😀b".repeat(30));
    let bar = read(&long).text().find('|').unwrap();
    let (before, after) = read(&long).around((0, bar));
    assert_eq!(before, "a😀".repeat(20));
    assert!(after.starts_with("|c😀b"));
    assert_eq!(after.encode_utf16().count(), 59);
}
#[test]
fn a_spot_is_found_when_the_lines_have_changed() {
    let chapter = read("<p>ab</p><p><br></p><p>cd</p>");
    assert_eq!(chapter.finds("bc"), [1]);
    assert_eq!(chapter.finds(""), Vec::<usize>::new());
    assert_eq!(read("<p>aaa</p>").finds("aa"), [0, 1]);
    for (offset, gap, place) in [
        (1, 0, (0, 1)),
        (1, 2, (0, 1)),
        (2, 0, (0, 2)),
        (2, 1, (1, 0)),
        (2, 2, (2, 0)),
        // There was one more empty line then.
        (2, 3, (2, 0)),
        (4, 5, (2, 2)),
        (0, 1, (0, 0)),
        (0, 0, (0, 0)),
    ] {
        assert_eq!(chapter.spot(offset, gap), place, "{offset} {gap}");
    }
}
