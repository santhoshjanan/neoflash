// An EPUB 3 file of a book, laid out as NEO lays it out. Its pages are only written.
use crate::{
    manuscript::{Align, Manuscript, Para, Run, Section, Set},
    neo, zip,
};
use std::{borrow::Cow, io};
use unicode_script::{Script, UnicodeScript};

const FONT: &[u8] = include_bytes!("../assets/Rachana-Regular.ttf");
const LICENSE: &[u8] = include_bytes!("../assets/Rachana-License.txt");
const PROLOG: &str = "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n";
const CONTAINER: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
<rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles>
</container>"#;
// NEO's own, without the fonts it brings for a box.
const STYLE: &str = r#"body { font-family: serif; line-height: 1.5; margin: 1em; }
sup.fnref { font-size: 0.7em; line-height: 0; vertical-align: super; }
sup.fnref a, .footnote a { text-decoration: none; }
.notes { margin-top: 2.5em; border-top: 1px solid #999; padding-top: 0.5em; font-size: 0.85em; }
.notes p { text-indent: 0; text-align: left; margin: 0 0 0.4em; }
h1 { text-align: center; font-weight: normal; letter-spacing: 0.2em; text-transform: uppercase; font-size: 1.2em; margin: 3em 0 2em; }
h1 .own { text-transform: none; letter-spacing: 0.03em; }
p { text-indent: 1.2em; margin: 0; text-align: justify; -webkit-hyphens: auto; -epub-hyphens: auto; hyphens: auto; widows: 2; orphans: 2; }
h1, p.brk { -webkit-hyphens: none; -epub-hyphens: none; hyphens: none; }
p.poetry, .dedication p, .epigraph p, .part p, .copyright p { text-align: left; -webkit-hyphens: manual; -epub-hyphens: manual; hyphens: manual; }
p.first, p.brk + p, p.byline + p { text-indent: 0; }
p.first.dialogue:not(.center):not(.right) { text-indent: 1.2em; }
p.center { text-align: center; text-indent: 0; }
p.right { text-align: right; text-indent: 0; }
p.brk { text-align: center; text-indent: 0; margin: 2.5em 0; letter-spacing: 0.5em; }
p.poetry { text-indent: 0; margin: 0 2em; }
p.flush { text-indent: 0 !important; }
p:not(.poetry) + p.poetry, h1 + p.poetry { margin-top: 0.9em; }
p.poetry + p:not(.poetry) { margin-top: 0.9em; }
.copyright { margin-top: 40%; font-size: 0.8em; line-height: 1.5; }
.copyright p { text-indent: 0; margin: 0 0 0.9em; }
.dedication, .epigraph, .part { text-align: center; margin-top: 30%; }
.epigraph { margin-left: 2em; margin-right: 2em; }
.dedication p, .epigraph p, .part p { text-indent: 0; margin: 0 0 0.5em; font-style: italic; }
.dedication em, .epigraph em, .part p em { font-style: normal; }
.dedication p.poetry, .epigraph p.poetry, .part p.poetry { margin: 0 0 0.2em; }
p.attr { font-style: normal; font-size: 0.85em; letter-spacing: 0.05em; margin-top: 1em; }
.part h1 { margin: 0 0 2em; }
.part .pl { display: block; }
.part .pt { display: block; margin-top: 0.8em; font-size: 1.6em; letter-spacing: 0; text-transform: none; }
nav#toc ol { list-style: none; padding-left: 0; }
nav#toc ol ol { padding-left: 1.5em; }
.titlepage { text-align: center; margin-top: 30%; }
.titlepage h2 { font-size: 2em; margin: 0; }
.titlepage .sub { text-align: center; text-indent: 0; font-style: italic; }
.titlepage .auth { text-align: center; text-indent: 0; margin-top: 4em; letter-spacing: 0.3em; text-transform: uppercase; }
.coverimg { text-align: center; margin: 0; padding: 0; }
.coverimg img { max-width: 100%; max-height: 100%; }
p.litrpg { font-family: monospace; font-size: 0.8em; line-height: 1.45; text-indent: 0; text-align: left; -webkit-hyphens: none; -epub-hyphens: none; hyphens: none; white-space: pre-wrap; margin: 0 0.8em; padding: 0 0.6em; background-color: rgba(128, 128, 128, 0.14); border-left: 1px solid rgba(128, 128, 128, 0.6); border-right: 1px solid rgba(128, 128, 128, 0.6); }
p.litrpg.lt-top { margin-top: 1em; padding-top: 0.4em; border-top: 1px solid rgba(128, 128, 128, 0.6); }
p.litrpg.lt-end { margin-bottom: 1em; padding-bottom: 0.4em; border-bottom: 1px solid rgba(128, 128, 128, 0.6); }
"#;
const MALAYALAM_STYLE: &str = r#"@font-face { font-family: "Rachana"; src: url("fonts/Rachana-Regular.ttf"); }
p[lang="ml"], h1[lang="ml"], h2[lang="ml"] { font-family: "Rachana", serif; }
"#;

// Text as XML holds it, without the characters it cannot hold.
fn safe(words: &str) -> String {
    let mut out = String::new();
    for c in words.chars() {
        match c {
            '&' => out += "&amp;",
            '<' => out += "&lt;",
            '>' => out += "&gt;",
            '"' => out += "&quot;",
            '\'' => out += "&apos;",
            '\t' | '\n' | '\r' => out.push(c),
            c if c < ' ' || matches!(c, '\u{fffe}' | '\u{ffff}') => {}
            c => out.push(c),
        }
    }
    out
}
fn in_block(c: char) -> bool {
    ('\u{d00}'..='\u{d7f}').contains(&c)
}
// Whether most of its letters are Malayalam.
fn malayalam(words: &str) -> bool {
    let letters = words.chars().filter(|c| c.is_alphabetic());
    let (mut ours, mut all) = (0, 0);
    for c in letters {
        ours += usize::from(c.script() == Script::Malayalam);
        all += 1;
    }
    ours * 2 > all
}
fn tongue(language: &str) -> String {
    let language = safe(language);
    format!(" lang=\"{language}\" xml:lang=\"{language}\"")
}
// Says which language it is, where the font goes by it.
fn marked(words: &str) -> String {
    if malayalam(words) {
        tongue("ml")
    } else {
        String::new()
    }
}
fn page(language: &str, title: &str, body: &str) -> String {
    let language = safe(language);
    format!(
        "{PROLOG}<!DOCTYPE html>\n<html xmlns=\"http://www.w3.org/1999/xhtml\" \
         xmlns:epub=\"http://www.idpf.org/2007/ops\" xml:lang=\"{language}\" lang=\"{language}\">\n\
         <head><title>{}</title><link rel=\"stylesheet\" type=\"text/css\" href=\"style.css\"/></head>\n\
         <body>{body}</body></html>",
        safe(title)
    )
}
// A box keeps the writer's columns: every other space of a run, and one at its start.
fn spaced(words: &str) -> String {
    let mut before = ' ';
    let all = words.chars().map(|c| {
        before = if c == ' ' && before == ' ' {
            '\u{a0}'
        } else {
            c
        };
        before
    });
    all.collect()
}
fn said(para: &Para) -> String {
    let all = para.runs.iter().map(|run| match run {
        Run::Text { words, .. } => &words[..],
        _ => " ",
    });
    all.collect::<String>().trim().to_owned()
}
// The footnotes of one chapter. Their numbers run through the book.
struct Notes {
    next: usize,
    asides: Vec<String>,
}
impl Notes {
    fn words(&mut self, para: &Para) -> String {
        let mut out = String::new();
        for run in &para.runs {
            match run {
                Run::Line => out += "<br/>",
                Run::Note(words) => {
                    let n = self.next;
                    self.next += 1;
                    out += &format!(
                        "<sup class=\"fnref\"><a epub:type=\"noteref\" href=\"#fn{n}\" \
                         id=\"fnr{n}\">{n}</a></sup>"
                    );
                    self.asides.push(format!(
                        "<aside epub:type=\"footnote\" id=\"fn{n}\" class=\"footnote\">\
                         <p{}><a href=\"#fnr{n}\">{n}</a>\u{2002}{}</p></aside>",
                        marked(words),
                        safe(words)
                    ));
                }
                Run::Text {
                    words,
                    bold,
                    italic,
                    under,
                    strike,
                } => {
                    let mut text = safe(&if para.set == Set::Box {
                        spaced(words)
                    } else {
                        words.clone()
                    });
                    let styles = [
                        (strike, "s"),
                        (under, "u"),
                        (italic, "em"),
                        (bold, "strong"),
                    ];
                    for (_, tag) in styles.into_iter().filter(|style| *style.0) {
                        text = format!("<{tag}>{text}</{tag}>");
                    }
                    out += &text;
                }
            }
        }
        out
    }
}
// Its own language, or Malayalam in a Malayalam book, where the font goes by it.
fn language_of(para: &Para, book: &str) -> String {
    match para.language {
        Some(language) => tongue(language),
        None if book.starts_with("ml") => tongue("ml"),
        None => String::new(),
    }
}
fn class(classes: &[&str]) -> String {
    let all: Vec<_> = classes.iter().copied().filter(|c| !c.is_empty()).collect();
    if all.is_empty() {
        String::new()
    } else {
        format!(" class=\"{}\"", all.join(" "))
    }
}
fn side(para: &Para) -> &'static str {
    match para.align {
        Align::Center => "center",
        Align::Right => "right",
        Align::Natural => "",
    }
}
fn signed(words: &str) -> bool {
    let after = words.strip_prefix("--").or_else(|| words.strip_prefix('-'));
    words.starts_with(['—', '–']) || after.is_some_and(|rest| rest.starts_with(char::is_whitespace))
}
// The paragraphs of a section, set as books set them.
fn lines(section: &Section, book: &str, notes: &mut Notes) -> String {
    let story = [
        "chapter",
        "unnumbered",
        "prologue",
        "epilogue",
        "acknowledgments",
        "about",
    ]
    .contains(&section.kind);
    let boxed = |at: Option<usize>| {
        let para = at.and_then(|at| section.paras.get(at));
        para.is_some_and(|para| para.set == Set::Box)
    };
    // The first paragraph of the text has no indent.
    let mut first = true;
    let mut out = Vec::new();
    for (at, para) in section.paras.iter().enumerate() {
        let lang = language_of(para, book);
        out.push(match para.set {
            Set::Break => {
                first = true;
                "<p class=\"brk\">* * *</p>".into()
            }
            Set::Blank => "<p class=\"blank\">&#160;</p>".into(),
            Set::Box => {
                let top = if boxed(at.checked_sub(1)) {
                    ""
                } else {
                    "lt-top"
                };
                let end = if boxed(Some(at + 1)) { "" } else { "lt-end" };
                let mut words = notes.words(para);
                if words.is_empty() {
                    words = "&#8203;".into();
                }
                format!("<p{}{lang}>{words}</p>", class(&["litrpg", top, end]))
            }
            set => {
                let mut classes = vec![match set {
                    Set::Poetry => "poetry",
                    Set::Flush => "flush",
                    _ => "",
                }];
                if story {
                    if set == Set::Prose && first {
                        classes.push("first");
                        // Speech keeps its indent, in line with the lines that answer it.
                        let dash = ['-', '‐', '‑', '‒', '–', '—', '―'];
                        if said(para).starts_with(dash) {
                            classes.push("dialogue");
                        }
                    }
                    first &= set == Set::Poetry;
                } else if section.kind != "copyright" && signed(&said(para)) {
                    classes.insert(0, "attr");
                }
                classes.push(side(para));
                format!("<p{}{lang}>{}</p>", class(&classes), notes.words(para))
            }
        });
    }
    out.join("\n")
}
fn kind_name(kind: &str) -> &'static str {
    let known = neo::KINDS.into_iter().find(|(key, _)| *key == kind);
    known.map_or("", |(_, name)| name)
}
fn chapter(section: &Section, book: &Manuscript, notes: &mut Notes) -> String {
    let kind = section.kind;
    let body = lines(section, &book.language, notes);
    let heading = &section.heading;
    let own = &section.own;
    let mut inner = match kind {
        "copyright" | "dedication" | "epigraph" => {
            let kinds = match kind {
                "copyright" => "copyright-page",
                kind => kind,
            };
            format!("<section epub:type=\"{kinds}\" class=\"{kind}\">\n{body}\n</section>")
        }
        "part" => {
            let title = if own.is_empty() {
                String::new()
            } else {
                format!("<span class=\"pt\">{}</span>", safe(own))
            };
            let lang = marked(&format!("{heading} {own}"));
            format!(
                "<section epub:type=\"part\" class=\"part\"><h1{lang}>\
                 <span class=\"pl\">{}</span>{title}</h1>\n{body}\n</section>",
                safe(heading)
            )
        }
        kind => {
            let kinds = match kind {
                "prologue" | "epilogue" | "acknowledgments" => kind,
                "about" => "backmatter",
                _ => "chapter",
            };
            // The writer's own title is not set in capitals.
            let before = heading.strip_suffix(&own[..]).filter(|_| !own.is_empty());
            let words = match before {
                Some(before) => {
                    format!("{}<span class=\"own\">{}</span>", safe(before), safe(own))
                }
                None => safe(heading),
            };
            let title = if heading.is_empty() {
                String::new()
            } else {
                format!("<h1{}>{words}</h1>", marked(heading))
            };
            format!("<section epub:type=\"{kinds}\">{title}\n{body}\n</section>")
        }
    };
    if !notes.asides.is_empty() {
        let all = std::mem::take(&mut notes.asides).join("\n");
        let at = inner.rfind("</section>").unwrap_or(inner.len());
        inner.insert_str(at, &format!("<div class=\"notes\">\n{all}\n</div>\n"));
    }
    let name = if heading.is_empty() {
        kind_name(kind)
    } else {
        heading
    };
    let name = if name.is_empty() { &book.title } else { name };
    page(&book.language, name, &inner)
}
// A line of the contents, with what stands under it.
struct Item {
    number: usize,
    label: String,
    level: usize,
    under: Vec<Item>,
}
fn contents(book: &Manuscript) -> Vec<Item> {
    let mut roots: Vec<Item> = Vec::new();
    for (at, section) in book.sections.iter().enumerate() {
        let label = match section.kind {
            "copyright" | "dedication" | "epigraph" => continue,
            "part" if !section.own.is_empty() => format!("{}: {}", section.heading, section.own),
            _ if section.heading.is_empty() => book.title.clone(),
            _ => section.heading.clone(),
        };
        let item = Item {
            number: at + 1,
            label,
            level: usize::from(section.in_part),
            under: Vec::new(),
        };
        match roots.last_mut().filter(|_| item.level > 0) {
            Some(last) => last.under.push(item),
            None => roots.push(item),
        }
    }
    roots
}
fn count(items: &[Item]) -> usize {
    items.iter().map(|item| 1 + count(&item.under)).sum()
}
fn nav_list(items: &[Item]) -> String {
    let all = items.iter().map(|item| {
        let under = if item.under.is_empty() {
            String::new()
        } else {
            format!("\n<ol>\n{}\n</ol>", nav_list(&item.under))
        };
        let (number, label) = (item.number, safe(&item.label));
        format!("<li><a href=\"ch{number}.xhtml\">{label}</a>{under}</li>")
    });
    all.collect::<Vec<_>>().join("\n")
}
fn ncx_points(items: &[Item], order: &mut usize) -> String {
    let mut out = String::new();
    for item in items {
        *order += 1;
        let (number, label, now) = (item.number, safe(&item.label), *order);
        let under = ncx_points(&item.under, order);
        out += &format!(
            "\n<navPoint id=\"ch{number}\" playOrder=\"{now}\"><navLabel><text>{label}</text>\
             </navLabel><content src=\"ch{number}.xhtml\"/>{under}</navPoint>"
        );
    }
    out
}
fn has_malayalam(book: &Manuscript) -> bool {
    let any = |words: &str| words.chars().any(in_block);
    let runs = |para: &Para| {
        para.runs.iter().any(|run| match run {
            Run::Text { words, .. } | Run::Note(words) => any(words),
            Run::Line => false,
        })
    };
    let sections = book.sections.iter().any(|section| {
        any(&section.heading) || any(&section.own) || section.paras.iter().any(runs)
    });
    sections
        || [&book.title, &book.subtitle, &book.author]
            .into_iter()
            .any(|w| any(w))
}
fn item(id: &str, href: &str, kind: &str, more: &str) -> String {
    format!("<item id=\"{id}\" href=\"{href}\" media-type=\"{kind}\"{more}/>")
}
fn refs(numbers: impl Iterator<Item = usize>) -> String {
    numbers
        .map(|n| format!("<itemref idref=\"ch{n}\"/>\n"))
        .collect()
}
pub fn pack(book: &Manuscript, modified: &str) -> io::Result<Vec<u8>> {
    let sections = book.sections.iter().enumerate();
    let front = sections
        .clone()
        .filter(|(_, s)| s.front)
        .map(|(at, _)| at + 1);
    let rest = sections.filter(|(_, s)| !s.front).map(|(at, _)| at + 1);
    let Some(start) = rest.clone().next().or_else(|| front.clone().next()) else {
        return Err(io::Error::other(
            "There’s nothing in this book to export yet.",
        ));
    };
    let language = &book.language;
    let lang = safe(language);
    let (title, author) = (safe(&book.title), safe(&book.author));
    let uuid = format!("urn:uuid:{}", safe(&book.uuid));
    let toc = contents(book);
    let malayalam = has_malayalam(book);
    // The picture, its name in the file, and its kind.
    let cover = book.cover.as_ref().map(|(data, ending)| {
        let kind = match *ending {
            "png" => "image/png",
            "webp" => "image/webp",
            _ => "image/jpeg",
        };
        (data, format!("cover.{ending}"), kind)
    });
    let xhtml = "application/xhtml+xml";
    let mut items = Vec::new();
    let mut extra = Vec::new();
    let mut guide = Vec::new();
    let mut marks = Vec::new();
    if let Some((data, name, kind)) = &cover {
        items.push(item(
            "cover-image",
            name,
            kind,
            " properties=\"cover-image\"",
        ));
        items.push(item("cover", "cover.xhtml", xhtml, ""));
        let body = format!("<div class=\"coverimg\"><img src=\"{name}\" alt=\"{title}\"/></div>");
        extra.push((
            "cover.xhtml".to_owned(),
            Cow::Owned(page(language, "Cover", &body).into_bytes()),
        ));
        extra.push((name.clone(), Cow::Borrowed(&data[..])));
        guide.push("<reference type=\"cover\" title=\"Cover\" href=\"cover.xhtml\"/>".to_owned());
        marks.push("<li><a epub:type=\"cover\" href=\"cover.xhtml\">Cover</a></li>".to_owned());
    }
    items.push(item("titlepage", "title.xhtml", xhtml, ""));
    items.push(item("nav", "nav.xhtml", xhtml, " properties=\"nav\""));
    items.push(item("ncx", "toc.ncx", "application/x-dtbncx+xml", ""));
    items.push(item("css", "style.css", "text/css", ""));
    let mut style = STYLE.to_owned();
    if malayalam {
        style.insert_str(0, MALAYALAM_STYLE);
        items.push(item("font", "fonts/Rachana-Regular.ttf", "font/ttf", ""));
        items.push(item(
            "license",
            "fonts/Rachana-License.txt",
            "text/plain",
            "",
        ));
        extra.push(("fonts/Rachana-Regular.ttf".into(), Cow::Borrowed(FONT)));
        extra.push(("fonts/Rachana-License.txt".into(), Cow::Borrowed(LICENSE)));
    }
    let numbers = 1..=book.sections.len();
    items.extend(numbers.map(|n| item(&format!("ch{n}"), &format!("ch{n}.xhtml"), xhtml, "")));
    guide.push(
        "<reference type=\"toc\" title=\"Table of Contents\" href=\"nav.xhtml\"/>".to_owned(),
    );
    guide.push(format!(
        "<reference type=\"text\" title=\"Beginning\" href=\"ch{start}.xhtml\"/>"
    ));
    marks.push("<li><a epub:type=\"toc\" href=\"nav.xhtml\">Table of Contents</a></li>".to_owned());
    marks.push(format!(
        "<li><a epub:type=\"bodymatter\" href=\"ch{start}.xhtml\">Beginning</a></li>"
    ));
    let (meta, spine) = if cover.is_some() {
        (
            "\n<meta name=\"cover\" content=\"cover-image\"/>",
            "<itemref idref=\"cover\" linear=\"no\"/>\n",
        )
    } else {
        ("", "")
    };
    // One entry is no list to read.
    let linear = if count(&toc) <= 1 {
        " linear=\"no\""
    } else {
        ""
    };
    let package = format!(
        "{PROLOG}<package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" \
         unique-identifier=\"bookid\" xml:lang=\"{lang}\">\n\
         <metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\n\
         <dc:identifier id=\"bookid\">{uuid}</dc:identifier>\n\
         <dc:title>{title}</dc:title>\n<dc:creator>{author}</dc:creator>\n\
         <dc:language>{lang}</dc:language>\n\
         <meta property=\"dcterms:modified\">{}</meta>{meta}\n</metadata>\n\
         <manifest>\n{}\n</manifest>\n\
         <spine toc=\"ncx\">\n{spine}<itemref idref=\"titlepage\"/>\n{}\
         <itemref idref=\"nav\"{linear}/>\n{}</spine>\n\
         <guide>\n{}\n</guide>\n</package>",
        safe(modified),
        items.join("\n"),
        refs(front),
        refs(rest),
        guide.join("\n"),
    );
    let nav = page(
        language,
        "Table of Contents",
        &format!(
            "<nav epub:type=\"toc\" id=\"toc\"><h1>Contents</h1>\n<ol>\n\
             <li><a href=\"title.xhtml\">Title Page</a></li>\n{}\n</ol></nav>\n\
             <nav epub:type=\"landmarks\" hidden=\"\"><ol>\n{}\n</ol></nav>",
            nav_list(&toc),
            marks.join("\n")
        ),
    );
    let ncx = format!(
        "{PROLOG}<ncx xmlns=\"http://www.daisy.org/z3986/2005/ncx/\" version=\"2005-1\" \
         xml:lang=\"{lang}\">\n<head><meta name=\"dtb:uid\" content=\"{uuid}\"/></head>\n\
         <docTitle><text>{title}</text></docTitle>\n<navMap>\n\
         <navPoint id=\"titlepage\" playOrder=\"1\"><navLabel><text>Title Page</text></navLabel>\
         <content src=\"title.xhtml\"/></navPoint>{}\n</navMap></ncx>",
        ncx_points(&toc, &mut 1)
    );
    let subtitle = if book.subtitle.is_empty() {
        String::new()
    } else {
        let words = &book.subtitle;
        format!("<p class=\"sub\"{}>{}</p>\n", marked(words), safe(words))
    };
    let front_page = format!(
        "<div class=\"titlepage\"><h2{}>{title}</h2>\n{subtitle}\
         <p class=\"auth\"{}>{author}</p></div>",
        marked(&book.title),
        marked(&book.author)
    );
    let text = |name: &str, body: String| (name.to_owned(), Cow::Owned(body.into_bytes()));
    let mut parts: Vec<(String, Cow<'_, [u8]>)> = vec![
        // First, and as it is, so that the file says what it is.
        text("mimetype", "application/epub+zip".into()),
        text("META-INF/container.xml", CONTAINER.into()),
        text("OEBPS/content.opf", package),
        text("OEBPS/nav.xhtml", nav),
        text("OEBPS/toc.ncx", ncx),
        text("OEBPS/style.css", style),
        text(
            "OEBPS/title.xhtml",
            page(language, &book.title, &front_page),
        ),
    ];
    let extra = extra.into_iter();
    parts.extend(extra.map(|(name, body)| (format!("OEBPS/{name}"), body)));
    let mut notes = Notes {
        next: 1,
        asides: Vec::new(),
    };
    for (at, section) in book.sections.iter().enumerate() {
        let name = format!("OEBPS/ch{}.xhtml", at + 1);
        parts.push(text(&name, chapter(section, book, &mut notes)));
    }
    zip::pack(&parts)
}
#[cfg(test)]
#[path = "epub_tests.rs"]
mod tests;
