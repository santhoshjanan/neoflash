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
        uuid: "0000-id".into(),
        cover: None,
        sections,
        contents: false,
    }
}
fn made(book: &Manuscript) -> Vec<(String, Vec<u8>)> {
    unpack(&pack(book, "2026-12-29T10:00:00Z").unwrap())
}
fn part(all: &[(String, Vec<u8>)], name: &str) -> String {
    let found = all.iter().find(|(known, _)| known == name);
    let (_, body) = found.unwrap_or_else(|| panic!("no {name}"));
    String::from_utf8_lossy(body).into_owned()
}
fn names(all: &[(String, Vec<u8>)]) -> Vec<&str> {
    all.iter().map(|(name, _)| &name[..]).collect()
}
fn has(page: &str, wanted: &str) {
    assert!(page.contains(wanted), "{wanted}\n---\n{page}");
}
// Each value that follows these words.
fn values<'a>(page: &'a str, before: &str) -> Vec<&'a str> {
    let after = page.split(before).skip(1);
    after.map(|rest| rest.split('"').next().unwrap()).collect()
}
fn small() -> Manuscript {
    book(vec![
        section("chapter", "Chapter 1", "<p>One</p>"),
        section("chapter", "Chapter 2", "<p>Two</p>"),
    ])
}

#[test]
fn the_type_comes_first_and_as_it_is() {
    let data = pack(&small(), "now").unwrap();
    assert_eq!(&data[30..58], b"mimetypeapplication/epub+zip");
    has(
        &part(&unpack(&data), "META-INF/container.xml"),
        "full-path=\"OEBPS/content.opf\"",
    );
}
#[test]
fn every_part_is_listed_once() {
    let mut given = small();
    given
        .sections
        .insert(0, section("dedication", "", "<p>For A.</p>"));
    given.sections[0].front = true;
    let all = made(&given);
    let opf = part(&all, "OEBPS/content.opf");
    let mut listed: Vec<_> = values(&opf, " href=\"")
        .into_iter()
        .filter(|name| !name.contains("#"))
        .take(values(&opf, "<item id=\"").len())
        .map(|name| format!("OEBPS/{name}"))
        .collect();
    let mut held: Vec<_> = names(&all)
        .into_iter()
        .filter(|name| name.starts_with("OEBPS/") && *name != "OEBPS/content.opf")
        .map(str::to_owned)
        .collect();
    listed.sort();
    held.sort();
    assert_eq!(listed, held);
    // Front pages are read before the contents, and the story after them.
    assert_eq!(
        values(&opf, "<itemref idref=\""),
        ["titlepage", "ch1", "nav", "ch2", "ch3"]
    );
    has(&opf, "type=\"text\" title=\"Beginning\" href=\"ch2.xhtml\"");
    let nav = part(&all, "OEBPS/nav.xhtml");
    let links = |page: &str, before: &str| {
        let mut all = values(page, before);
        all.retain(|link| link.starts_with("ch"));
        all.dedup();
        all.iter().map(|link| link.to_string()).collect::<Vec<_>>()
    };
    assert_eq!(links(&nav, "<a href=\""), ["ch2.xhtml", "ch3.xhtml"]);
    let ncx = part(&all, "OEBPS/toc.ncx");
    assert_eq!(links(&ncx, "<content src=\""), ["ch2.xhtml", "ch3.xhtml"]);
    has(&ncx, "content=\"urn:uuid:0000-id\"");
    has(
        &opf,
        "<dc:identifier id=\"bookid\">urn:uuid:0000-id</dc:identifier>",
    );
    has(
        &opf,
        "<meta property=\"dcterms:modified\">2026-12-29T10:00:00Z</meta>",
    );
    // One entry is no list to read.
    let one = made(&book(vec![section("chapter", "", "<p>x</p>")]));
    has(
        &part(&one, "OEBPS/content.opf"),
        "<itemref idref=\"nav\" linear=\"no\"/>",
    );
    let Err(said) = pack(&book(Vec::new()), "now") else {
        panic!("an empty book was made");
    };
    assert_eq!(
        said.to_string(),
        "There’s nothing in this book to export yet."
    );
}
#[test]
fn chapters_are_listed_under_their_parts() {
    let mut given = book(vec![
        section("part", "Part I", "<p>A verse</p>"),
        section("chapter", "Chapter 1 — Holston", "<p>x</p>"),
        section("acknowledgments", "Acknowledgments", "<p>Thanks</p>"),
    ]);
    given.sections[0].own = "The Sea".into();
    given.sections[1].own = "Holston".into();
    given.sections[1].in_part = true;
    let all = made(&given);
    let nav = part(&all, "OEBPS/nav.xhtml").replace('\n', "");
    has(
        &nav,
        "<li><a href=\"ch1.xhtml\">Part I: The Sea</a><ol>\
         <li><a href=\"ch2.xhtml\">Chapter 1 — Holston</a></li></ol></li>\
         <li><a href=\"ch3.xhtml\">Acknowledgments</a></li>",
    );
    let first = part(&all, "OEBPS/ch1.xhtml");
    has(&first, "<section epub:type=\"part\" class=\"part\">");
    has(
        &first,
        "<h1><span class=\"pl\">Part I</span><span class=\"pt\">The Sea</span></h1>",
    );
    has(
        &part(&all, "OEBPS/ch2.xhtml"),
        "<h1>Chapter 1 — <span class=\"own\">Holston</span></h1>",
    );
    has(
        &part(&all, "OEBPS/ch3.xhtml"),
        "epub:type=\"acknowledgments\"",
    );
}
#[test]
fn paragraphs_are_set_as_neo_sets_them() {
    let story = "<p>One <b><i><u><s>all</s></u></i></b></p><p>Two<br>lines</p>\
        <p class=\"scene-break\">***</p><p>— Said</p><p><br></p>\
        <p class=\"poetry\">Verse</p><p class=\"flush\">Flush</p>\
        <p style=\"text-align: center\">Mid</p><p style=\"text-align: right\">End</p>\
        <p class=\"litrpg\">HP   10</p><p class=\"litrpg\"><br></p><p class=\"litrpg\">MP</p>";
    let all = made(&book(vec![
        section("prologue", "Prologue", story),
        section("epigraph", "", "<p class=\"poetry\">Sung</p><p>— Anon</p>"),
        section("copyright", "", "<p>— Mine</p>"),
    ]));
    let page = part(&all, "OEBPS/ch1.xhtml");
    has(&page, "<section epub:type=\"prologue\">");
    has(
        &page,
        "<p class=\"first\">One <strong><em><u><s>all</s></u></em></strong></p>",
    );
    has(&page, "<p>Two<br/>lines</p>");
    has(
        &page,
        "<p class=\"brk\">* * *</p>\n<p class=\"first dialogue\">— Said</p>",
    );
    has(&page, "<p class=\"blank\">&#160;</p>");
    has(
        &page,
        "<p class=\"poetry\">Verse</p>\n<p class=\"flush\">Flush</p>",
    );
    has(
        &page,
        "<p class=\"center\">Mid</p>\n<p class=\"right\">End</p>",
    );
    has(&page, "<p class=\"litrpg lt-top\">HP \u{a0} 10</p>");
    has(
        &page,
        "<p class=\"litrpg\">&#8203;</p>\n<p class=\"litrpg lt-end\">MP</p>",
    );
    let epigraph = part(&all, "OEBPS/ch2.xhtml");
    has(
        &epigraph,
        "<p class=\"poetry\">Sung</p>\n<p class=\"attr\">— Anon</p>",
    );
    has(&epigraph, "<title>Epigraph</title>");
    has(&part(&all, "OEBPS/ch3.xhtml"), "<p>— Mine</p>");
    let style = part(&all, "OEBPS/style.css");
    has(&style, "p.litrpg { font-family: monospace;");
    assert!(!style.contains("@font-face"));
}
#[test]
fn footnotes_lead_there_and_back() {
    let note = |words: &str| format!("<span class=\"fn\" data-note=\"{words}\">\u{200b}</span>");
    let all = made(&book(vec![
        section(
            "chapter",
            "Chapter 1",
            &format!("<p>a{}b{}</p>", note("first"), note("second")),
        ),
        section(
            "chapter",
            "Chapter 2",
            &format!("<p>c{}</p>", note("third")),
        ),
    ]));
    let (one, two) = (part(&all, "OEBPS/ch1.xhtml"), part(&all, "OEBPS/ch2.xhtml"));
    for (page, n, words) in [(&one, 1, "first"), (&one, 2, "second"), (&two, 3, "third")] {
        has(
            page,
            &format!(
                "<sup class=\"fnref\"><a epub:type=\"noteref\" href=\"#fn{n}\" id=\"fnr{n}\">{n}</a></sup>"
            ),
        );
        has(
            page,
            &format!(
                "<aside epub:type=\"footnote\" id=\"fn{n}\" class=\"footnote\"><p><a href=\"#fnr{n}\">{n}</a>\u{2002}{words}</p></aside>"
            ),
        );
    }
    assert!(one.find("<div class=\"notes\">") < one.find("</section>"));
    assert!(one.find("<p class=\"first\">") < one.find("<div class=\"notes\">"));
}
#[test]
fn special_letters_are_safe() {
    let odd = "A & <B> \"C\" 'D' \u{1f600}\u{1}";
    let safe = "A &amp; &lt;B&gt; &quot;C&quot; &apos;D&apos; \u{1f600}";
    let note =
        "<span class=\"fn\" data-note=\"A &amp; &lt;B&gt; &quot;C&quot; 'D' &#128512;\">x</span>";
    let mut given = book(vec![section(
        "chapter",
        odd,
        &format!("<p>A &amp; &lt;B&gt; \"C\" 'D' \u{1f600}{note}</p>"),
    )]);
    (given.title, given.author, given.subtitle) = (odd.into(), odd.into(), odd.into());
    let all = made(&given);
    let page = part(&all, "OEBPS/ch1.xhtml");
    has(&page, &format!("<h1>{safe}</h1>"));
    has(&page, &format!("<p class=\"first\">{safe}<sup"));
    has(&page, &format!("</a>\u{2002}{safe}</p></aside>"));
    has(
        &part(&all, "OEBPS/content.opf"),
        &format!("<dc:title>{safe}</dc:title>"),
    );
    let title = part(&all, "OEBPS/title.xhtml");
    has(
        &title,
        &format!("<h2>{safe}</h2>\n<p class=\"sub\">{safe}</p>"),
    );
    has(&title, &format!("<p class=\"auth\">{safe}</p>"));
}
#[test]
fn only_a_malayalam_book_has_the_font() {
    let english = made(&small());
    assert!(!names(&english).iter().any(|name| name.contains("fonts/")));
    has(
        &part(&english, "OEBPS/ch1.xhtml"),
        "xml:lang=\"en\" lang=\"en\"",
    );
    has(&part(&english, "OEBPS/content.opf"), "xml:lang=\"en\"");

    let mixed = |language: &str| {
        let mut given = book(vec![section("chapter", "അധ്യായം", "<p>English</p><p>മഴ</p>")]);
        given.language = language.into();
        given.sections[0].paras[if language == "en" { 1 } else { 0 }].language =
            Some(if language == "en" { "ml" } else { "en" });
        made(&given)
    };
    let all = mixed("en");
    assert!(names(&all).contains(&"OEBPS/fonts/Rachana-Regular.ttf"));
    assert!(names(&all).contains(&"OEBPS/fonts/Rachana-License.txt"));
    let page = part(&all, "OEBPS/ch1.xhtml");
    has(&page, "<h1 lang=\"ml\" xml:lang=\"ml\">അധ്യായം</h1>");
    has(
        &page,
        "<p class=\"first\">English</p>\n<p lang=\"ml\" xml:lang=\"ml\">മഴ</p>",
    );
    let style = part(&all, "OEBPS/style.css");
    has(&style, "src: url(\"fonts/Rachana-Regular.ttf\")");
    has(&style, "p[lang=\"ml\"]");
    // In a Malayalam book each Malayalam paragraph says so itself.
    let page = part(&mixed("ml"), "OEBPS/ch1.xhtml");
    has(
        &page,
        "<p class=\"first\" lang=\"en\" xml:lang=\"en\">English</p>",
    );
    has(&page, "<p lang=\"ml\" xml:lang=\"ml\">മഴ</p>");
}
#[test]
fn no_cover_leaves_no_trace() {
    let all = made(&small());
    for (name, body) in &all {
        let body = String::from_utf8_lossy(body);
        if name.ends_with("opf") || name.ends_with("xhtml") {
            assert!(!body.contains("cover"), "{name}: {body}");
        }
    }
    let mut given = small();
    given.cover = Some((vec![1, 2, 3], "jpg"));
    let all = made(&given);
    assert_eq!(
        all.iter().find(|p| p.0 == "OEBPS/cover.jpg").unwrap().1,
        [1, 2, 3]
    );
    let opf = part(&all, "OEBPS/content.opf");
    has(
        &opf,
        "href=\"cover.jpg\" media-type=\"image/jpeg\" properties=\"cover-image\"",
    );
    has(&opf, "<meta name=\"cover\" content=\"cover-image\"/>");
    has(&opf, "<itemref idref=\"cover\" linear=\"no\"/>");
    has(
        &part(&all, "OEBPS/cover.xhtml"),
        "<img src=\"cover.jpg\" alt=\"Rain\"/>",
    );
}

// For acceptance: makes the EPUB of a book in a made-up library, for tools/check-export.py.
//   NEOFLASH_COPY=<library>/<book> NEOFLASH_OUT=<file> cargo test epub_of_a_book -- --ignored
#[test]
#[ignore = "needs a made-up book and a place for the file"]
fn epub_of_a_book() {
    let var = |name| PathBuf::from(std::env::var_os(name).expect("both variables are set"));
    let folder = var("NEOFLASH_COPY");
    let name = folder.file_name().unwrap().to_str().unwrap().to_owned();
    let mut book = Book::open(folder.parent().unwrap(), &name).unwrap();
    let uuid = book.keep_uuid();
    let data = pack(&book.manuscript(uuid).unwrap(), "2026-12-29T10:00:00Z").unwrap();
    std::fs::write(var("NEOFLASH_OUT"), data).unwrap();
}
