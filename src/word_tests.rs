use super::*;
use crate::{chapters::Book, manuscript::paras, zip::tests::unpack};
use std::path::PathBuf;

fn section(kind: &'static str, heading: &str, html: &str) -> Section {
    let story = ["chapter", "unnumbered", "prologue", "epilogue"].contains(&kind);
    Section {
        kind,
        heading: heading.into(),
        own: String::new(),
        in_part: false,
        front: false,
        paras: paras(html, story),
    }
}
fn book(sections: Vec<Section>) -> Manuscript {
    Manuscript {
        title: "Rain".into(),
        subtitle: String::new(),
        author: "Ann".into(),
        language: "en".into(),
        uuid: "id".into(),
        cover: None,
        sections,
        contents: false,
    }
}
fn made(book: &Manuscript) -> Vec<(String, Vec<u8>)> {
    unpack(&pack(book, "Georgia", "Rachana", Paper::Letter).unwrap())
}
fn part(all: &[(String, Vec<u8>)], name: &str) -> String {
    let found = all.iter().find(|(known, _)| known == name);
    let (_, body) = found.unwrap_or_else(|| panic!("no {name}"));
    String::from_utf8(body.clone()).unwrap()
}
fn document(sections: Vec<Section>) -> String {
    part(&made(&book(sections)), "word/document.xml")
}
fn has(page: &str, wanted: &str) {
    assert!(page.contains(wanted), "{wanted}\n---\n{page}");
}
fn one(html: &str) -> String {
    document(vec![section("chapter", "", html)])
}
fn text(words: &str) -> String {
    format!("<w:r><w:t xml:space=\"preserve\">{words}</w:t></w:r>")
}
fn note(words: &str) -> String {
    format!("<span class=\"fn\" data-note=\"{words}\">\u{200b}</span>")
}

#[test]
fn properties_are_in_the_order_word_wants() {
    let page = one(
        "<p><i><u><s>all</s></u></i><br>next</p><p class=\"flush\">f</p>\
         <p class=\"poetry\" style=\"text-align: right\">v</p>\
         <p style=\"text-align: center\">c</p><p class=\"scene-break\">***</p><p><br></p><p>z</p>",
    );
    has(
        &page,
        &format!(
            "<w:p><w:pPr><w:pStyle w:val=\"BodyText\"/></w:pPr><w:r><w:rPr>\
             <w:rStyle w:val=\"Emphasis\"/><w:strike/><w:u w:val=\"single\"/></w:rPr>\
             <w:t xml:space=\"preserve\">all</w:t></w:r><w:r><w:br/></w:r>{}</w:p>",
            text("next")
        ),
    );
    let styled = |style: &str, more: &str, words: &str| {
        format!(
            "<w:p><w:pPr><w:pStyle w:val=\"{style}\"/>{more}</w:pPr>{}</w:p>",
            text(words)
        )
    };
    has(&page, &styled("BodyTextNoIndent", "", "f"));
    has(&page, &styled("Poetry", "<w:jc w:val=\"right\"/>", "v"));
    has(
        &page,
        &styled("BodyTextNoIndent", "<w:jc w:val=\"center\"/>", "c"),
    );
    has(&page, &styled("SceneBreak", "", "***"));
    has(
        &page,
        "<w:p><w:pPr><w:pStyle w:val=\"BodyText\"/></w:pPr></w:p>",
    );
    has(&page, "<w:pgSz w:w=\"12240\" w:h=\"15840\"/>");
}
#[test]
fn front_pages_and_parts_are_set_as_neo_sets_them() {
    let mut given = book(vec![
        section("copyright", "", "<p>Mine</p><p class=\"scene-break\">*</p>"),
        section("dedication", "", "<p>For <i>you</i></p><p>— Ann</p>"),
        section("epigraph", "", "<p class=\"scene-break\">***</p>"),
        section("part", "Part I", "<p>A verse</p>"),
        section("chapter", "Chapter 1", "<p>x</p>"),
        section("acknowledgments", "Acknowledgments", "<p>Thanks</p>"),
    ]);
    given.subtitle = "Two".into();
    given.contents = true;
    for section in given.sections.iter_mut().take(3) {
        section.front = true;
    }
    given.sections[3].own = "The Sea".into();
    given.sections[4].in_part = true;
    let page = part(&made(&given), "word/document.xml");
    for (style, words) in [("Title", "Rain"), ("Subtitle", "Two"), ("Author", "Ann")] {
        let wanted = format!("<w:pStyle w:val=\"{style}\"/></w:pPr>{}", text(words));
        has(&page, &wanted);
    }
    has(
        &page,
        "<w:pageBreakBefore/><w:spacing w:before=\"6000\" w:after=\"120\" w:line=\"360\" \
         w:lineRule=\"auto\"/></w:pPr><w:r><w:rPr><w:sz w:val=\"18\"/><w:szCs w:val=\"18\"/>\
         </w:rPr><w:t xml:space=\"preserve\">Mine</w:t>",
    );
    // A page set in italic has its italic words upright.
    has(
        &page,
        "<w:jc w:val=\"center\"/></w:pPr><w:r><w:rPr><w:rStyle w:val=\"Emphasis\"/></w:rPr>\
         <w:t xml:space=\"preserve\">For </w:t></w:r><w:r><w:t xml:space=\"preserve\">you</w:t>",
    );
    has(
        &page,
        "<w:sz w:val=\"20\"/><w:szCs w:val=\"20\"/></w:rPr><w:t xml:space=\"preserve\">— Ann",
    );
    has(
        &page,
        &format!(
            "<w:pStyle w:val=\"Heading1\"/><w:spacing w:before=\"3600\" w:after=\"480\" \
             w:line=\"360\" w:lineRule=\"auto\"/></w:pPr>{}<w:r><w:br/></w:r><w:r><w:br/></w:r>\
             <w:r><w:rPr><w:caps w:val=\"0\"/><w:sz w:val=\"48\"/><w:szCs w:val=\"48\"/></w:rPr>",
            text("Part I")
        ),
    );
    has(
        &page,
        &format!(
            "<w:pStyle w:val=\"Heading2\"/></w:pPr>{}",
            text("Chapter 1")
        ),
    );
    // The contents stand between the front pages and the story.
    let at = |words: &str| page.find(words).unwrap_or_else(|| panic!("no {words}"));
    assert!(at(">— Ann<") < at(">Contents<") && at(">Contents<") < at(">A verse<"));
    has(
        &page,
        &format!("<w:ind w:left=\"480\"/></w:pPr>{}", text("Chapter 1")),
    );
    has(&page, ">Part I: The Sea<");
}
#[test]
fn a_chapter_starts_a_page() {
    has(
        &one("<p>x</p>"),
        "<w:p><w:pPr><w:pageBreakBefore/></w:pPr></w:p><w:p><w:pPr><w:pStyle w:val=\"BodyText\"/>",
    );
    let styles = part(
        &made(&book(vec![section("chapter", "One", "<p>x</p>")])),
        "word/styles.xml",
    );
    for level in 1..=3 {
        let at = styles
            .find(&format!("w:styleId=\"Heading{level}\""))
            .unwrap();
        let style = &styles[at..at + styles[at..].find("</w:style>").unwrap()];
        has(style, "<w:pageBreakBefore/>");
    }
    let Err(said) = pack(&book(Vec::new()), "Georgia", "Rachana", Paper::A4) else {
        panic!("an empty book was made");
    };
    assert_eq!(
        said.to_string(),
        "There’s nothing in this book to export yet."
    );
}
#[test]
fn a_box_is_one_box() {
    let page = one(
        "<p class=\"litrpg\">HP   10</p><p class=\"litrpg\"><br></p><p class=\"litrpg\">MP</p>",
    );
    let line = |more: &str, words: &str| {
        format!("<w:p><w:pPr><w:pStyle w:val=\"LitRPG\"/>{more}</w:pPr>{words}</w:p>")
    };
    let space = |before: &str| format!("<w:spacing{before} w:line=\"240\" w:lineRule=\"auto\"/>");
    has(
        &page,
        &[
            line(
                &format!("<w:keepNext/>{}", space(" w:before=\"240\"")),
                &text("HP \u{a0} 10"),
            ),
            line("<w:keepNext/>", ""),
            line(&space(" w:after=\"240\""), &text("MP")),
        ]
        .concat(),
    );
}
#[test]
fn footnotes_are_words_own() {
    let all = made(&book(vec![
        section(
            "chapter",
            "1",
            &format!("<p>a{}b{}</p>", note("first"), note("A &amp; B")),
        ),
        section("chapter", "2", &format!("<p>c{}</p>", note("third"))),
    ]));
    let page = part(&all, "word/document.xml");
    for n in 1..=3 {
        has(
            &page,
            &format!(
                "<w:r><w:rPr><w:rStyle w:val=\"FootnoteReference\"/></w:rPr>\
                 <w:footnoteReference w:id=\"{n}\"/></w:r>"
            ),
        );
    }
    let notes = part(&all, "word/footnotes.xml");
    has(&notes, "<w:footnote w:type=\"separator\" w:id=\"-1\">");
    has(
        &notes,
        "<w:footnote w:type=\"continuationSeparator\" w:id=\"0\">",
    );
    has(&notes, "<w:footnote w:id=\"2\">");
    has(&notes, "> A &amp; B</w:t>");
    has(&part(&all, "[Content_Types].xml"), "footnotes+xml");
    has(
        &part(&all, "word/_rels/document.xml.rels"),
        "Target=\"footnotes.xml\"",
    );

    let none = made(&book(vec![section("chapter", "1", "<p>x</p>")]));
    let names: Vec<_> = none.iter().map(|(name, _)| &name[..]).collect();
    assert_eq!(
        names,
        [
            "[Content_Types].xml",
            "_rels/.rels",
            "word/_rels/document.xml.rels",
            "word/document.xml",
            "word/styles.xml"
        ]
    );
    for name in ["[Content_Types].xml", "word/_rels/document.xml.rels"] {
        assert!(!part(&none, name).contains("footnotes"));
    }
}
#[test]
fn bold_malayalam_is_bold() {
    let all = made(&book(vec![section(
        "chapter",
        "",
        "<p><b>മഴ</b> <b><i>a</i></b></p>",
    )]));
    let styles = part(&all, "word/styles.xml");
    let style = |id: &str| {
        let at = styles.find(&format!("w:styleId=\"{id}\"")).unwrap();
        &styles[at..at + styles[at..].find("</w:style>").unwrap()]
    };
    has(style("Strong"), "<w:b/><w:bCs/>");
    has(style("Emphasis"), "<w:i/><w:iCs/>");
    has(style("StrongEmphasis"), "<w:b/><w:bCs/><w:i/><w:iCs/>");
    has(
        style("Title"),
        "<w:b/><w:bCs/><w:sz w:val=\"56\"/><w:szCs w:val=\"56\"/>",
    );
    has(
        style("Subtitle"),
        "<w:i/><w:iCs/><w:sz w:val=\"32\"/><w:szCs w:val=\"32\"/>",
    );
    let page = part(&all, "word/document.xml");
    has(
        &page,
        "<w:rStyle w:val=\"Strong\"/><w:cs/><w:lang w:bidi=\"ml-IN\"/></w:rPr>",
    );
    has(&page, "<w:rStyle w:val=\"StrongEmphasis\"/></w:rPr>");
}
#[test]
fn each_script_has_its_font() {
    let mut given = book(vec![section("chapter", "", "<p>മഴ</p><p>बारिश</p>")]);
    given.language = "ml".into();
    let all = made(&given);
    let styles = part(&all, "word/styles.xml");
    let fonts = |latin: &str| {
        format!("<w:rFonts w:ascii=\"{latin}\" w:hAnsi=\"{latin}\" w:cs=\"Rachana\"/>")
    };
    has(
        &styles,
        &format!(
            "{}<w:sz w:val=\"24\"/><w:szCs w:val=\"24\"/><w:lang w:bidi=\"ml-IN\"/>",
            fonts("Georgia")
        ),
    );
    has(&styles, &fonts("Courier New"));
    let page = part(&all, "word/document.xml");
    has(
        &page,
        "<w:lang w:bidi=\"ml-IN\"/></w:rPr><w:t xml:space=\"preserve\">മഴ",
    );
    has(
        &page,
        "<w:lang w:bidi=\"hi-IN\"/></w:rPr><w:t xml:space=\"preserve\">बारिश",
    );
    // An English book says which English it is in.
    let english = part(
        &made(&book(vec![section("chapter", "", "<p>x</p>")])),
        "word/styles.xml",
    );
    has(&english, "<w:lang w:val=\"en\"/>");
    // Font names are safe in the file.
    let all = unpack(&pack(&given, "A&B", "<C>", Paper::A4).unwrap());
    has(
        &part(&all, "word/styles.xml"),
        "w:ascii=\"A&amp;B\" w:hAnsi=\"A&amp;B\" w:cs=\"&lt;C&gt;\"",
    );
    has(
        &part(&all, "word/document.xml"),
        "<w:pgSz w:w=\"11906\" w:h=\"16838\"/>",
    );
}
#[test]
fn the_paper_follows_the_region() {
    for country in ["US", "ca", "MX", "PH"] {
        assert_eq!(Paper::of(country), Paper::Letter, "{country}");
    }
    for country in ["IN", "GB", "DE", "", "001"] {
        assert_eq!(Paper::of(country), Paper::A4, "{country}");
    }
    assert_eq!(country("en_US.UTF-8"), "US");
    assert_eq!(country("de_DE@euro"), "DE");
    assert_eq!(country("C"), "");
    let _ = Paper::here();
}

// The font as it was before Word's way of hiding its first 32 bytes.
fn revealed(mut font: Vec<u8>, table: &str) -> Vec<u8> {
    let (_, key) = table.split_once("w:fontKey=\"{").unwrap();
    let digits = key.split_once('}').unwrap().0.replace('-', "");
    let mut key: Vec<u8> = (0..16)
        .map(|at| u8::from_str_radix(&digits[2 * at..2 * at + 2], 16).unwrap())
        .collect();
    key.reverse();
    for (byte, with) in font[..32].iter_mut().zip(key.iter().cycle()) {
        *byte ^= with;
    }
    font
}
#[test]
fn a_malayalam_book_carries_rachana() {
    let all = made(&book(vec![section("chapter", "", "<p>മഴ</p>")]));
    let table = part(&all, "word/fontTable.xml");
    has(&table, "<w:font w:name=\"Rachana\">");
    has(&table, "<w:embedRegular r:id=\"rId1\" w:fontKey=\"{");
    has(
        &part(&all, "word/_rels/fontTable.xml.rels"),
        "relationships/font\" Target=\"fonts/font1.odttf\"",
    );
    let (_, hidden) = all
        .iter()
        .find(|(n, _)| n == "word/fonts/font1.odttf")
        .unwrap();
    assert_ne!(hidden.as_slice(), crate::typography::RACHANA);
    assert!(revealed(hidden.clone(), &table) == crate::typography::RACHANA);
    has(&part(&all, "word/settings.xml"), "<w:embedTrueTypeFonts/>");
    let linked = part(&all, "word/_rels/document.xml.rels");
    has(&linked, "Target=\"settings.xml\"");
    has(&linked, "Target=\"fontTable.xml\"");
    let kinds = part(&all, "[Content_Types].xml");
    has(&kinds, "Extension=\"odttf\"");
    has(&kinds, "PartName=\"/word/settings.xml\"");
    has(&kinds, "PartName=\"/word/fontTable.xml\"");
}
#[test]
fn only_a_book_that_needs_it_carries_a_font() {
    let english = book(vec![section("chapter", "", "<p>rain</p>")]);
    let malayalam = book(vec![section("chapter", "", "<p>മഴ</p>")]);
    // Nirmala UI is Windows' own, and is not NeoFlash's to hand out.
    let other = unpack(&pack(&malayalam, "Georgia", "Nirmala UI", Paper::A4).unwrap());
    for all in [made(&english), other] {
        assert!(
            !all.iter()
                .any(|(n, _)| n.contains("font") || n.contains("settings"))
        );
    }
}

// Word takes Malayalam from the font for Latin letters unless the run says it is complex script.
#[test]
fn indic_words_take_the_indic_font_and_english_keeps_its_own() {
    let page =
        one("<p>\u{201c}rain \u{d2e}\u{d34}, \u{d2a}\u{d46}\u{d2f}\u{d4d}\u{d24}\u{d41} now.</p>");
    let ours = |words: &str| {
        format!(
            "<w:r><w:rPr><w:cs/><w:lang w:bidi=\"ml-IN\"/></w:rPr>\
             <w:t xml:space=\"preserve\">{words}</w:t></w:r>"
        )
    };
    let parts = [
        text("\u{201c}rain "),
        ours("\u{d2e}\u{d34}, \u{d2a}\u{d46}\u{d2f}\u{d4d}\u{d24}\u{d41} "),
        text("now."),
    ];
    has(&page, &parts.concat());
    // A joiner stays with the letters it joins.
    let joined = "\u{d05}\u{d35}\u{d28}\u{d4d}\u{200d}";
    has(&one(&format!("<p>{joined}</p>")), &ours(joined));
}

// For acceptance: makes the Word file of a book in a made-up library.
//   NEOFLASH_COPY=<library>/<book> NEOFLASH_OUT=<file> cargo test word_of_a_book -- --ignored
#[test]
#[ignore = "needs a made-up book and a place for the file"]
fn word_of_a_book() {
    let var = |name| PathBuf::from(std::env::var_os(name).expect("both variables are set"));
    let folder = var("NEOFLASH_COPY");
    let name = folder.file_name().unwrap().to_str().unwrap().to_owned();
    let book = Book::open(folder.parent().unwrap(), &name).unwrap();
    let book = book.manuscript("id".into()).unwrap();
    let data = pack(&book, "Georgia", "Rachana", Paper::here()).unwrap();
    std::fs::write(var("NEOFLASH_OUT"), data).unwrap();
}
