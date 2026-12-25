use super::super::*;
use super::Mark;
use crate::{chapters, darlings::Darling};

fn read(html: &str) -> Chapter {
    Chapter::parse(html).unwrap_or_else(|| panic!("not read: {html}"))
}
fn note(words: &str) -> Mark {
    Mark::Note(words.into())
}
fn flag(id: &str) -> Mark {
    Mark::Flag(id.into())
}
// As NEO writes them.
const NOTE: &str = "<span class=\"fn\" data-note=\"One\" contenteditable=\"false\">\u{200b}</span>";
const FLAG: &str = r#"<span class="ph-mark" data-sid="s-1" contenteditable="false">⚑</span>"#;

#[test]
fn a_footnote_is_read_with_its_words() {
    let words = "A \"quoted\" & note";
    for tag in [
        r#"<span class="fn" data-note="A &quot;quoted&quot; &amp; note" contenteditable="false">"#,
        r#"<span class="fn" contenteditable="false" data-note="A &quot;quoted&quot; &amp; note">"#,
        r#"<span data-note="A &quot;quoted&quot; &amp; note" class="fn">"#,
        "<span class=\"fn\"\n data-note='A \"quoted\" &amp; note'>",
        r#"<SPAN class="fn" DATA-NOTE="A &quot;quoted&quot; &amp; note">"#,
        r#"<span hidden class="fn" lang=en data-note="A &quot;quoted&quot; &amp; note">"#,
    ] {
        let html = format!("<p>The{tag}\u{200b}</span> scale</p>");
        let chapter = read(&html);
        assert_eq!(chapter.marks(), [((0, 3), note(words))], "{html}");
        assert_eq!(chapter.html(), html);
    }
}
#[test]
fn an_attribute_is_not_taken_from_the_words_of_another() {
    let tag = r#"<span class="fn" title="see data-note=x" data-note="a > b = c">"#;
    let chapter = read(&format!("<p>{tag}\u{200b}</span></p>"));
    assert_eq!(chapter.marks(), [((0, 0), note("a > b = c"))]);
    let chapter = read("<p><span class=\"fn\" data-note=One lang=en>\u{200b}</span></p>");
    assert_eq!(chapter.marks(), [((0, 0), note("One"))]);
    // One that is not there is empty.
    for tag in [
        r#"<span class="fn">"#,
        r#"<span class="fn" data-note>"#,
        r#"<span class="fn" data-notes="x">"#,
        r#"<span class="fn" data-note=''>"#,
    ] {
        let chapter = read(&format!("<p>{tag}\u{200b}</span></p>"));
        assert_eq!(chapter.marks(), [((0, 0), note(""))], "{tag}");
    }
}
#[test]
fn marks_are_listed_in_reading_order() {
    let html = format!("<p>മഴ{NOTE}<b>b{FLAG}</b><br>{NOTE}c</p><p>***</p><p>d{FLAG}{NOTE}</p>");
    let line = "മഴ†b".len();
    let all = [
        ((0, "മഴ".len()), note("One")),
        ((0, line), flag("s-1")),
        ((1, 0), note("One")),
        ((3, 1), flag("s-1")),
        ((3, 1 + "⚑".len()), note("One")),
    ];
    assert_eq!(read(&html).marks(), all);
    assert_eq!(read("<p>none</p>").marks(), []);
}
#[test]
fn the_mark_beside_the_caret_is_found() {
    let chapter = read(&format!("<p>ab{NOTE}{FLAG}cd</p><p>{NOTE}</p>"));
    let (first, second) = (((0, 2), note("One")), ((0, 5), flag("s-1")));
    assert_eq!(chapter.mark_at((0, 0)), None);
    assert_eq!(chapter.mark_at((0, 1)), None);
    assert_eq!(chapter.mark_at((0, 2)), Some(first.clone()));
    // Between the two, the one before the caret.
    assert_eq!(chapter.mark_at((0, 5)), Some(first));
    assert_eq!(chapter.mark_at((0, 8)), Some(second));
    assert_eq!(chapter.mark_at((0, 9)), None);
    // Never one of another line.
    assert_eq!(chapter.mark_at((0, 10)), None);
    assert_eq!(chapter.mark_at((1, 0)), Some(((1, 0), note("One"))));
}
#[test]
fn marks_are_no_words_and_no_characters() {
    let html = format!("<p>The{NOTE} scale {FLAG} rose</p>");
    let chapter = read(&html);
    assert_eq!(chapter.count(Unit::Words), 3);
    assert_eq!(chapter.count(Unit::Characters), 12);
    let counted = chapters::counted(&html);
    assert_eq!(progress::count(&counted, Unit::Characters), 12);
    // What the writer typed is counted as before.
    let typed = read("<p>The† ⚑ rose</p>");
    assert_eq!(typed.count(Unit::Characters), 9);
    // A page with nothing but a mark is not an empty one.
    let only = read(&format!("<p>{NOTE}</p>"));
    assert_eq!(only.count(Unit::Characters), 0);
    assert!(!only.is_empty());
}
#[test]
fn gray_lines_are_still_not_counted() {
    let html =
        format!(r#"<p class="ghost" data-sec-id="x">Gray{NOTE}</p><p>മഴ{NOTE} b</p><p>c</p>"#);
    let chapter = read(&html);
    assert_eq!(chapter.counted(), "മഴ b\nc");
    assert_eq!(chapter.said(), "Gray\nമഴ b\nc");
}
#[test]
fn plain_words_have_no_marks() {
    let html = format!("<p>മഴ പെയ്തു{NOTE} തുടങ്ങി{FLAG}.</p><p>Two{NOTE}</p>");
    let words = "മഴ പെയ്തു തുടങ്ങി.\nTwo";
    let chapter = read(&html);
    assert_eq!(chapter.said(), words);
    let (_, passage, _) = chapter.cut((0, 0), (1, "Two†".len())).unwrap();
    assert_eq!(passage.text, words);
    assert!(passage.html.contains(NOTE) && passage.html.contains(FLAG));
    // As NEO reads it in darlings.json.
    let darling = Darling::new(&passage, Some("c1"), "Chapter 1", None, 0);
    assert_eq!((darling.text(), &darling.whole()[..]), (words, words));
    assert_eq!(Darling::of_notes("Chapter 1", &html, 0).text(), words);
}
#[test]
fn a_page_of_marks_does_not_open_with_nothing() {
    let gray = r#"<p class="ghost" data-sec-id="x">Gray</p>"#;
    for (html, first) in [
        (
            format!("<p>{NOTE}</p><p> Two{NOTE} words </p>"),
            "Two words",
        ),
        (format!("{gray}<p><br></p><p>{FLAG}{NOTE}</p>"), "⚑†"),
        (format!("{gray}<p><br></p>"), ""),
        ("<p class=\"litrpg\">HP 10</p>".into(), "HP 10"),
    ] {
        assert_eq!(read(&html).opening(), first, "{html}");
    }
}
#[test]
fn a_long_darling_is_copied_without_marks() {
    let long = format!("<p>{}{NOTE}</p>", "word ".repeat(500));
    let passage = Passage {
        text: read(&long).said(),
        html: long,
        ..Passage::default()
    };
    let darling = Darling::new(&passage, None, "", None, 0);
    assert_eq!(darling.whole(), "word ".repeat(500));
}
#[test]
fn raised_digits_are_one_series() {
    assert_eq!(super::raised(1234567890), "¹²³⁴⁵⁶⁷⁸⁹⁰");
    let html = format!("<p>മഴ{NOTE}<i>b{NOTE}</i><br>{NOTE}c{FLAG}</p><p>d{NOTE}</p>");
    let chapter = read(&html);
    let (page, numbers) = chapter.numbered(9);
    assert_eq!(page.text(), "മഴ⁹b¹⁰\n¹¹c⚑\nd¹²");
    // Only what is shown changed.
    assert_eq!((page.html(), chapter.html()), (html.clone(), html));
    // Every place goes to the page and back, with the same words around it.
    let around = |text: &str, (line, at): Place| {
        let words = text.split('\n').nth(line).unwrap().split_at(at);
        let letters = |c: &char| c.is_alphabetic();
        let left = words.0.chars().rev().take_while(letters).count();
        (left, words.1.chars().take_while(letters).count())
    };
    for (line, words) in chapter.text().split('\n').enumerate() {
        for (at, _) in words.char_indices().chain([(words.len(), ' ')]) {
            let there = numbers.shown((line, at));
            assert_eq!(numbers.bare(there, false), (line, at));
            assert_eq!(numbers.bare(there, true), (line, at));
            let (here, there) = (
                around(&chapter.text(), (line, at)),
                around(&page.text(), there),
            );
            assert_eq!(here, there, "{line} {at}");
        }
    }
    // In the middle of ¹¹ it is on one of its sides.
    assert_eq!(numbers.around((1, 2)), Some(0..4));
    assert_eq!(
        (numbers.around((1, 0)), numbers.around((1, 4))),
        (None, None)
    );
    assert_eq!(numbers.bare((1, 2), false), (1, 0));
    assert_eq!(numbers.bare((1, 2), true), (1, "†".len()));
    assert_eq!(numbers.stretch(1, 0.."†c".len()), 0.."¹¹c".len());
}
#[test]
fn footnotes_in_lines_that_cannot_be_changed_count_too() {
    let odd = format!("<p class=\"litrpg\">HP{NOTE}</p>");
    let html = format!("{NOTE}<p>a{NOTE}</p>{odd}<!-- {NOTE} --><p>b{FLAG}{NOTE}</p>");
    assert_eq!(super::footnotes(&html), 4);
    assert_eq!(super::footnotes("<p>fn</p>"), 0);
    let text = read(&html).numbered(1).0.text();
    assert!(text.contains("a²") && text.ends_with("b⚑⁴"), "{text}");
}
