// A Word file of a book, with NEO's styles. Word sets Malayalam and other Indic scripts
// with properties of their own, so each of those is said twice.
use crate::{
    manuscript::{
        Align, Manuscript, Para, Run, Section, Set, has_malayalam, indic_language, signed, spaced,
        xml,
    },
    typography::{self, is_indic},
    zip,
};
use std::{borrow::Cow, io};

const PROLOG: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";
const W: &str = "xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"";
const MAIN: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml";
const RELATIONS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
// Word hides the first 32 bytes of a font it carries with the digits of this key.
const FONT_KEY: u128 = 0x6E656F66_6C61_7368_8D2F_0D300D1A0D28;
const INDIC: [&str; 13] = [
    "ml", "hi", "mr", "ne", "sa", "ta", "te", "kn", "bn", "gu", "pa", "or", "si",
];
// NEO's countries that write on Letter paper.
const LETTER: [&str; 16] = [
    "US", "CA", "MX", "PH", "CL", "CO", "VE", "GT", "CR", "PA", "DO", "PR", "SV", "HN", "NI", "BZ",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paper {
    Letter,
    A4,
}
impl Paper {
    fn of(country: &str) -> Self {
        if LETTER
            .iter()
            .any(|known| known.eq_ignore_ascii_case(country))
        {
            Self::Letter
        } else {
            Self::A4
        }
    }
    // What the computer's region writes on, and A4 when that is not known.
    pub fn here() -> Self {
        #[cfg(windows)]
        {
            let mut name = [0_u16; 8];
            let size = name.len() as i32;
            // SAFETY: the buffer holds as many units as its size says.
            let used = unsafe {
                windows_sys::Win32::Globalization::GetUserDefaultGeoName(name.as_mut_ptr(), size)
            };
            let used = usize::try_from(used).unwrap_or_default().saturating_sub(1);
            Self::of(&String::from_utf16_lossy(&name[..used.min(name.len())]))
        }
        #[cfg(not(windows))]
        {
            let set = ["LC_ALL", "LC_PAPER", "LANG"].into_iter();
            let set = set.filter_map(|name| std::env::var(name).ok());
            let locale = set.into_iter().find(|locale| !locale.is_empty());
            Self::of(country(&locale.unwrap_or_default()))
        }
    }
}
// The country of a locale such as en_US.UTF-8.
#[cfg(any(not(windows), test))]
fn country(locale: &str) -> &str {
    let after = locale.split_once('_').map_or("", |(_, after)| after);
    after.split(['.', '@']).next().unwrap_or_default()
}

// A language as Word names it.
fn tongue(code: &str) -> String {
    match code {
        "si" => "si-LK".into(),
        code => format!("{code}-IN"),
    }
}
// What a paragraph is set with. The order is the one Word's schema wants.
#[derive(Default)]
struct Setting<'a> {
    style: &'a str,
    keep_next: bool,
    page_break: bool,
    before: u32,
    after: u32,
    line: Option<u32>,
    indent: u32,
    align: &'a str,
    // For every run of it.
    caps: Option<bool>,
    size: u32,
    // The page is set in italic, so its italic words are upright.
    flip: bool,
}
impl Setting<'_> {
    fn properties(&self) -> String {
        let mut out = String::new();
        if !self.style.is_empty() {
            out += &format!("<w:pStyle w:val=\"{}\"/>", self.style);
        }
        if self.keep_next {
            out += "<w:keepNext/>";
        }
        if self.page_break {
            out += "<w:pageBreakBefore/>";
        }
        if self.before > 0 || self.after > 0 {
            out += "<w:spacing";
            if self.before > 0 {
                out += &format!(" w:before=\"{}\"", self.before);
            }
            if self.after > 0 {
                out += &format!(" w:after=\"{}\"", self.after);
            }
            let line = self.line.unwrap_or(360);
            out += &format!(" w:line=\"{line}\" w:lineRule=\"auto\"/>");
        }
        if self.indent > 0 {
            out += &format!("<w:ind w:left=\"{}\"/>", self.indent);
        }
        if !self.align.is_empty() {
            out += &format!("<w:jc w:val=\"{}\"/>", self.align);
        }
        out
    }
}
// The body as it is written, and the footnotes gathered on the way.
#[derive(Default)]
struct Body {
    out: String,
    notes: Vec<String>,
}
// Where the words change between an Indic script and any other. Spaces, marks of
// punctuation and joiners stay with what is before them.
fn stretches(words: &str) -> Vec<(&str, bool)> {
    let mut out = Vec::new();
    let (mut from, mut ours) = (0, None);
    for (at, c) in words.char_indices() {
        let now = is_indic(c);
        if !now && !c.is_alphabetic() {
            continue;
        }
        if let Some(before) = ours.filter(|before| *before != now) {
            out.push((&words[from..at], before));
            from = at;
        }
        ours = Some(now);
    }
    out.push((&words[from..], ours == Some(true)));
    out
}
// Word takes Indic letters from the font for Latin ones unless the run is marked as complex
// script.
fn run(words: &str, properties: String) -> String {
    let mut out = String::new();
    for (words, indic) in stretches(words) {
        let mut own = properties.clone();
        if let Some(code) = indic.then(|| indic_language(words)).flatten() {
            own += &format!("<w:cs/><w:lang w:bidi=\"{}\"/>", tongue(code));
        }
        if !own.is_empty() {
            own = format!("<w:rPr>{own}</w:rPr>");
        }
        out += &format!(
            "<w:r>{own}<w:t xml:space=\"preserve\">{}</w:t></w:r>",
            xml(words)
        );
    }
    out
}
// The properties that a stretch of words has of its own.
fn properties(style: &str, caps: Option<bool>, strike: bool, size: u32, under: bool) -> String {
    let mut out = String::new();
    if !style.is_empty() {
        out += &format!("<w:rStyle w:val=\"{style}\"/>");
    }
    match caps {
        Some(true) => out += "<w:caps/>",
        Some(false) => out += "<w:caps w:val=\"0\"/>",
        None => {}
    }
    if strike {
        out += "<w:strike/>";
    }
    if size > 0 {
        out += &format!("<w:sz w:val=\"{size}\"/><w:szCs w:val=\"{size}\"/>");
    }
    if under {
        out += "<w:u w:val=\"single\"/>";
    }
    out
}
const BREAK: &str = "<w:r><w:br/></w:r>";
impl Body {
    fn paragraph(&mut self, setting: &Setting, runs: &str) {
        let properties = setting.properties();
        self.out += &format!("<w:p><w:pPr>{properties}</w:pPr>{runs}</w:p>");
    }
    fn words(&mut self, setting: &Setting, words: &str) {
        let of_all = properties("", setting.caps, false, setting.size, false);
        self.paragraph(setting, &run(words, of_all));
    }
    // A paragraph of the book.
    fn para(&mut self, setting: &Setting, para: &Para) {
        let mut out = String::new();
        for piece in &para.runs {
            match piece {
                Run::Line => out += BREAK,
                Run::Note(words) => {
                    self.notes.push(words.clone());
                    out += &format!(
                        "<w:r><w:rPr><w:rStyle w:val=\"FootnoteReference\"/></w:rPr>\
                         <w:footnoteReference w:id=\"{}\"/></w:r>",
                        self.notes.len()
                    );
                }
                Run::Text {
                    words,
                    bold,
                    italic,
                    under,
                    strike,
                } => {
                    let italic = *italic != setting.flip;
                    // Character styles, so an editor can find and restyle them all at once.
                    let style = match (*bold, italic) {
                        (true, true) => "StrongEmphasis",
                        (true, false) => "Strong",
                        (false, true) => "Emphasis",
                        (false, false) => "",
                    };
                    let own = properties(style, setting.caps, *strike, setting.size, *under);
                    let words = if para.set == Set::Box {
                        spaced(words)
                    } else {
                        words.clone()
                    };
                    out += &run(&words, own);
                }
            }
        }
        self.paragraph(setting, &out);
    }
    // The lines of a dedication, an epigraph or a part's page: centered and italic.
    fn page_lines(&mut self, paras: &[Para], page_break: bool, before: u32) {
        for (at, para) in paras.iter().enumerate() {
            let signed = signed(&para.text());
            let mut setting = Setting {
                align: "center",
                flip: !signed,
                size: if signed { 20 } else { 0 },
                before: if signed { 240 } else { 0 },
                ..Setting::default()
            };
            if at == 0 {
                setting.page_break = page_break;
                if before > 0 {
                    setting.before = before;
                }
            }
            if para.set == Set::Break {
                setting.size = 0;
                self.words(&setting, "***");
            } else {
                self.para(&setting, para);
            }
        }
    }
    fn contents(&mut self, book: &Manuscript) {
        let title = Setting {
            align: "center",
            page_break: true,
            before: 1200,
            size: 28,
            caps: Some(true),
            ..Setting::default()
        };
        self.words(&title, "Contents");
        self.paragraph(&Setting::default(), "");
        for listed in book.listed() {
            let part = book.sections[listed.at].kind == "part";
            let setting = Setting {
                indent: 480 * listed.level as u32,
                before: if part { 240 } else { 0 },
                caps: part.then_some(true),
                ..Setting::default()
            };
            self.words(&setting, &listed.label);
        }
    }
    fn section(&mut self, section: &Section) {
        // Word's own heading styles, so that its navigation pane shows the book's shape.
        let heading = if section.in_part {
            "Heading2"
        } else {
            "Heading1"
        };
        match section.kind {
            "copyright" => {
                for (at, para) in section.paras.iter().enumerate() {
                    let setting = Setting {
                        page_break: at == 0,
                        before: if at == 0 { 6000 } else { 0 },
                        after: 120,
                        size: 18,
                        ..Setting::default()
                    };
                    self.para(&setting, para);
                }
            }
            "dedication" => self.page_lines(&section.paras, true, 3600),
            "epigraph" => self.page_lines(&section.paras, true, 3200),
            "part" => {
                let mut runs = run(&section.heading, String::new());
                if !section.own.is_empty() {
                    let own = properties("", Some(false), false, 48, false);
                    runs += &[BREAK, BREAK, &run(&section.own, own)].concat();
                }
                let setting = Setting {
                    style: heading,
                    before: 3600,
                    after: 480,
                    ..Setting::default()
                };
                self.paragraph(&setting, &runs);
                self.page_lines(&section.paras, false, 0);
            }
            _ => self.story(section, heading),
        }
    }
    fn story(&mut self, section: &Section, heading: &str) {
        let styled = |style| Setting {
            style,
            ..Setting::default()
        };
        if section.heading.is_empty() {
            // A story without a heading still starts on a page of its own.
            let fresh = Setting {
                page_break: true,
                ..Setting::default()
            };
            self.paragraph(&fresh, "");
        } else {
            self.words(&styled(heading), &section.heading);
            self.paragraph(&Setting::default(), "");
        }
        let boxed = |at: Option<usize>| {
            let para = at.and_then(|at| section.paras.get(at));
            para.is_some_and(|para| para.set == Set::Box)
        };
        for (at, para) in section.paras.iter().enumerate() {
            let align = match para.align {
                Align::Center => "center",
                Align::Right => "right",
                Align::Natural => "",
            };
            let style = match para.set {
                Set::Box => {
                    // Lines in a row share the style's border, which Word draws as one box.
                    let top = !boxed(at.checked_sub(1));
                    let end = !boxed(Some(at + 1));
                    let setting = Setting {
                        style: "LitRPG",
                        keep_next: !end,
                        before: if top { 240 } else { 0 },
                        after: if end { 240 } else { 0 },
                        line: Some(240),
                        ..Setting::default()
                    };
                    self.para(&setting, para);
                    continue;
                }
                Set::Break => {
                    self.words(&styled("SceneBreak"), "***");
                    continue;
                }
                Set::Blank => "BodyText",
                Set::Poetry => "Poetry",
                Set::Flush => "BodyTextNoIndent",
                Set::Prose if align.is_empty() => "BodyText",
                Set::Prose => "BodyTextNoIndent",
            };
            let setting = Setting {
                align,
                ..styled(style)
            };
            self.para(&setting, para);
        }
    }
}
fn footnotes(notes: &[String]) -> String {
    let separator = |id: i32, kind: &str| {
        format!(
            "<w:footnote w:type=\"{kind}\" w:id=\"{id}\"><w:p><w:pPr><w:spacing w:after=\"0\" \
             w:line=\"240\" w:lineRule=\"auto\"/></w:pPr><w:r><w:{kind}/></w:r></w:p></w:footnote>"
        )
    };
    let mut out = format!("{PROLOG}<w:footnotes {W}>");
    out += &separator(-1, "separator");
    out += &separator(0, "continuationSeparator");
    for (at, words) in notes.iter().enumerate() {
        out += &format!(
            "<w:footnote w:id=\"{}\"><w:p><w:pPr><w:pStyle w:val=\"FootnoteText\"/></w:pPr>\
             <w:r><w:rPr><w:rStyle w:val=\"FootnoteReference\"/></w:rPr><w:footnoteRef/></w:r>\
             {}</w:p></w:footnote>",
            at + 1,
            run(&format!(" {words}"), String::new())
        );
    }
    out + "</w:footnotes>"
}
// The Indic language of the book, or of the first Indic words in it.
fn indic_of(book: &Manuscript) -> Option<String> {
    let primary = book.language.split(['-', '_']).next().unwrap_or_default();
    if INDIC.contains(&primary) {
        return Some(tongue(primary));
    }
    let paras = book.sections.iter().flat_map(|section| &section.paras);
    let mut runs = paras.flat_map(|para| &para.runs);
    let found = runs.find_map(|run| match run {
        Run::Text { words, .. } | Run::Note(words) => indic_language(words),
        Run::Line => None,
    });
    found.map(tongue)
}
fn styles(book: &Manuscript, font: &str, indic: &str) -> String {
    let (font, indic) = (xml(font), xml(indic));
    let fonts = |latin: &str| {
        format!("<w:rFonts w:ascii=\"{latin}\" w:hAnsi=\"{latin}\" w:cs=\"{indic}\"/>")
    };
    let bidi = indic_of(book);
    // An Indic book names its language once, where Word looks for such scripts.
    let primary = book.language.split(['-', '_']).next().unwrap_or_default();
    let mut language = String::from("<w:lang");
    if !INDIC.contains(&primary) {
        language += &format!(" w:val=\"{}\"", xml(&book.language));
    }
    if let Some(bidi) = bidi {
        language += &format!(" w:bidi=\"{bidi}\"");
    }
    language += "/>";
    let size = |half: u32| format!("<w:sz w:val=\"{half}\"/><w:szCs w:val=\"{half}\"/>");
    let wrapped = |name: &str, inner: &str| {
        if inner.is_empty() {
            String::new()
        } else {
            format!("<w:{name}>{inner}</w:{name}>")
        }
    };
    let paragraph = |id: &str, name: &str, set: &str, next: &str, look: &str| {
        format!(
            "<w:style w:type=\"paragraph\" w:styleId=\"{id}\"><w:name w:val=\"{name}\"/>\
             <w:basedOn w:val=\"Normal\"/><w:next w:val=\"{next}\"/><w:qFormat/>{}{}</w:style>\n",
            wrapped("pPr", set),
            wrapped("rPr", look)
        )
    };
    let character = |id: &str, name: &str, look: &str| {
        format!(
            "<w:style w:type=\"character\" w:styleId=\"{id}\"><w:name w:val=\"{name}\"/>\
             <w:qFormat/><w:rPr>{look}</w:rPr></w:style>\n"
        )
    };
    let (bold, italic) = ("<w:b/><w:bCs/>", "<w:i/><w:iCs/>");
    let mut out = format!(
        "{PROLOG}<w:styles {W}>\n<w:docDefaults><w:rPrDefault><w:rPr>{}{}{language}</w:rPr>\
         </w:rPrDefault>\n<w:pPrDefault><w:pPr><w:spacing w:line=\"360\" w:lineRule=\"auto\"/>\
         </w:pPr></w:pPrDefault></w:docDefaults>\n<w:style w:type=\"paragraph\" w:default=\"1\" \
         w:styleId=\"Normal\"><w:name w:val=\"Normal\"/><w:qFormat/></w:style>\n",
        fonts(&font),
        size(24)
    );
    out += &paragraph(
        "BodyText",
        "Body Text",
        "<w:ind w:firstLine=\"480\"/>",
        "BodyText",
        "",
    );
    out += &paragraph(
        "BodyTextNoIndent",
        "Body Text No Indent",
        "",
        "BodyText",
        "",
    );
    let inset = "<w:ind w:left=\"720\" w:right=\"720\"/>";
    out += &paragraph("Poetry", "Poetry", inset, "BodyText", "");
    let mut border = String::from("<w:pBdr>");
    for (side, space) in [("top", 4), ("left", 6), ("bottom", 4), ("right", 6)] {
        border += &format!(
            "<w:{side} w:val=\"single\" w:sz=\"4\" w:space=\"{space}\" w:color=\"999999\"/>"
        );
    }
    border += "</w:pBdr><w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"EDEDED\"/>\
        <w:spacing w:before=\"0\" w:after=\"0\" w:line=\"240\" w:lineRule=\"auto\"/>\
        <w:ind w:left=\"432\" w:right=\"432\"/>";
    let mono = format!("{}{}", fonts("Courier New"), size(20));
    out += &paragraph("LitRPG", "LitRPG", &border, "BodyText", &mono);
    let centered = "<w:jc w:val=\"center\"/>";
    let spaced = |before: u32| format!("<w:spacing w:before=\"{before}\"/>{centered}");
    out += &paragraph("SceneBreak", "Scene Break", &spaced(240), "BodyText", "");
    let look = format!("{bold}{}", size(56));
    out += &paragraph("Title", "Title", &spaced(3000), "Normal", &look);
    let look = format!("{italic}{}", size(32));
    out += &paragraph("Subtitle", "Subtitle", centered, "Normal", &look);
    out += &paragraph("Author", "Author", &spaced(800), "Normal", "");
    for level in 1..=3 {
        out += &format!(
            "<w:style w:type=\"paragraph\" w:styleId=\"Heading{level}\">\
             <w:name w:val=\"heading {level}\"/><w:basedOn w:val=\"Normal\"/>\
             <w:next w:val=\"BodyText\"/><w:uiPriority w:val=\"9\"/><w:qFormat/>\
             <w:pPr><w:keepNext/><w:pageBreakBefore/><w:spacing w:before=\"1200\"/>{centered}\
             <w:outlineLvl w:val=\"{}\"/></w:pPr><w:rPr><w:caps/>{}</w:rPr></w:style>\n",
            level - 1,
            size(28)
        );
    }
    out += &character("Emphasis", "Emphasis", italic);
    out += &character("Strong", "Strong", bold);
    out += &character(
        "StrongEmphasis",
        "Strong Emphasis",
        &[bold, italic].concat(),
    );
    let close = "<w:spacing w:after=\"0\" w:line=\"240\" w:lineRule=\"auto\"/>";
    let name = "FootnoteText";
    out += &paragraph(name, "footnote text", close, name, &size(20));
    let raised = "<w:vertAlign w:val=\"superscript\"/>";
    out += &character("FootnoteReference", "footnote reference", raised);
    out + "</w:styles>"
}
fn relations(all: &[(&str, &str)]) -> String {
    let mut out = format!(
        "{PROLOG}<Relationships \
         xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\n"
    );
    for (at, (kind, target)) in all.iter().enumerate() {
        out += &format!(
            "<Relationship Id=\"rId{}\" Type=\"{RELATIONS}/{kind}\" Target=\"{target}\"/>\n",
            at + 1
        );
    }
    out + "</Relationships>"
}
// Rachana inside the file, so that the Malayalam looks the same where it is not installed.
fn carried(parts: &mut Vec<(String, Cow<'_, [u8]>)>) {
    let digits = format!("{FONT_KEY:032X}");
    let key = format!(
        "{{{}-{}-{}-{}-{}}}",
        &digits[..8],
        &digits[8..12],
        &digits[12..16],
        &digits[16..20],
        &digits[20..]
    );
    let mut font = typography::RACHANA.to_vec();
    // The key's bytes backwards, over and over.
    let hidden = FONT_KEY.to_le_bytes();
    for (byte, with) in font.iter_mut().take(32).zip(hidden.iter().cycle()) {
        *byte ^= with;
    }
    let table = format!(
        "{PROLOG}<w:fonts {W} xmlns:r=\"{RELATIONS}\"><w:font w:name=\"Rachana\">\
         <w:embedRegular r:id=\"rId1\" w:fontKey=\"{key}\"/></w:font></w:fonts>"
    );
    let settings = format!("{PROLOG}<w:settings {W}><w:embedTrueTypeFonts/></w:settings>");
    let mut add = |name: &str, body: Vec<u8>| parts.push((name.to_owned(), Cow::Owned(body)));
    add("word/settings.xml", settings.into_bytes());
    add("word/fontTable.xml", table.into_bytes());
    let linked = relations(&[("font", "fonts/font1.odttf")]);
    add("word/_rels/fontTable.xml.rels", linked.into_bytes());
    add("word/fonts/font1.odttf", font);
}
pub fn pack(book: &Manuscript, font: &str, indic: &str, paper: Paper) -> io::Result<Vec<u8>> {
    if book.sections.is_empty() {
        return Err(io::Error::other(
            "There’s nothing in this book to export yet.",
        ));
    }
    let mut body = Body::default();
    let styled = |style| Setting {
        style,
        ..Setting::default()
    };
    body.words(&styled("Title"), &book.title);
    if !book.subtitle.is_empty() {
        body.words(&styled("Subtitle"), &book.subtitle);
    }
    body.words(&styled("Author"), &book.author);
    // A printed contents page only where the writer put one.
    let mut placed = !book.contents || book.listed().is_empty();
    for section in &book.sections {
        if !placed && !section.front {
            body.contents(book);
            placed = true;
        }
        body.section(section);
    }
    if !placed {
        body.contents(book);
    }
    let (width, height) = match paper {
        Paper::Letter => (12240, 15840),
        Paper::A4 => (11906, 16838),
    };
    let document = format!(
        "{PROLOG}<w:document {W}><w:body>{}<w:sectPr><w:pgSz w:w=\"{width}\" w:h=\"{height}\"/>\
         <w:pgMar w:top=\"1440\" w:right=\"1440\" w:bottom=\"1440\" w:left=\"1440\"/></w:sectPr>\
         </w:body></w:document>",
        body.out
    );
    let noted = !body.notes.is_empty();
    let over = |name: &str, kind: &str| {
        format!("<Override PartName=\"/word/{name}.xml\" ContentType=\"{MAIN}.{kind}+xml\"/>\n")
    };
    let mut kinds = over("document", "document.main") + &over("styles", "styles");
    let mut linked = vec![("styles", "styles.xml")];
    if noted {
        kinds += &over("footnotes", "footnotes");
        linked.push(("footnotes", "footnotes.xml"));
    }
    // Only Rachana is NeoFlash's to hand out.
    let embedded = indic == "Rachana" && has_malayalam(book);
    let mut odd = "";
    if embedded {
        kinds += &over("settings", "settings");
        kinds += &over("fontTable", "fontTable");
        linked.push(("settings", "settings.xml"));
        linked.push(("fontTable", "fontTable.xml"));
        odd = "<Default Extension=\"odttf\" \
             ContentType=\"application/vnd.openxmlformats-officedocument.obfuscatedFont\"/>\n";
    }
    let types = format!(
        "{PROLOG}<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\n\
         <Default Extension=\"rels\" \
         ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\n\
         <Default Extension=\"xml\" ContentType=\"application/xml\"/>\n{odd}{kinds}</Types>"
    );
    let text = |name: &str, body: String| (name.to_owned(), Cow::Owned(body.into_bytes()));
    let mut parts: Vec<(String, Cow<'_, [u8]>)> = vec![
        text("[Content_Types].xml", types),
        text(
            "_rels/.rels",
            relations(&[("officeDocument", "word/document.xml")]),
        ),
        text("word/_rels/document.xml.rels", relations(&linked)),
        text("word/document.xml", document),
        text("word/styles.xml", styles(book, font, indic)),
    ];
    if noted {
        parts.push(text("word/footnotes.xml", footnotes(&body.notes)));
    }
    if embedded {
        carried(&mut parts);
    }
    zip::pack(&parts)
}
#[cfg(test)]
#[path = "word_tests.rs"]
mod tests;
