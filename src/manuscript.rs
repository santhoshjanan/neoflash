// A book as sections, paragraphs and runs, for any export. It only reads, and it reads
// the chapter files and not the page's model, which protects what it does not know.
use crate::{
    chapters::Book,
    markup::attribute,
    neo::{self, classes, decode, next_tag},
    pictures,
    snapshots::Version,
    typography::is_indic,
};
use serde_json::Value;
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};
use unicode_script::{Script, UnicodeScript};

pub struct Manuscript {
    pub title: String,
    pub subtitle: String,
    pub author: String,
    pub language: String,
    pub uuid: String,
    // The picture, and png, jpg or webp.
    pub cover: Option<(Vec<u8>, &'static str)>,
    pub sections: Vec<Section>,
    pub contents: bool,
}
pub struct Section {
    // As in neo::KINDS.
    pub kind: &'static str,
    pub heading: String,
    // The writer's own title, at the end of the heading. A part's is shown under it.
    pub own: String,
    pub in_part: bool,
    pub front: bool,
    pub paras: Vec<Para>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Set {
    Prose,
    Flush,
    Poetry,
    Box,
    Break,
    Blank,
}
#[derive(Debug)]
pub struct Para {
    pub set: Set,
    pub align: Align,
    pub runs: Vec<Run>,
    pub language: Option<&'static str>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Natural,
    Center,
    Right,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Run {
    Text {
        words: String,
        bold: bool,
        italic: bool,
        under: bool,
        strike: bool,
    },
    Line,
    Note(String),
}
// Elements that end a paragraph, as NEO lists them, and the paragraph itself.
const BLOCKS: &str = "p div section article header footer main aside nav blockquote figure \
    figcaption address li ul ol dl dd dt table thead tbody tfoot tr td th caption pre h1 h2 h3 h4 \
    h5 h6";
const FRONT: [&str; 3] = ["copyright", "dedication", "epigraph"];
const STORY: [&str; 4] = ["chapter", "unnumbered", "prologue", "epilogue"];
const EN_DASH: [&str; 7] = ["de", "nl", "pl", "ro", "fr", "it", "hu"];
// Each script that names a language, with the language taken when nothing says which.
const SCRIPTS: [(Script, &str); 20] = [
    (Script::Latin, "en"),
    (Script::Malayalam, "ml"),
    (Script::Devanagari, "hi"),
    (Script::Tamil, "ta"),
    (Script::Telugu, "te"),
    (Script::Kannada, "kn"),
    (Script::Bengali, "bn"),
    (Script::Gujarati, "gu"),
    (Script::Gurmukhi, "pa"),
    (Script::Oriya, "or"),
    (Script::Sinhala, "si"),
    (Script::Cyrillic, "ru"),
    (Script::Greek, "el"),
    (Script::Arabic, "ar"),
    (Script::Hebrew, "he"),
    (Script::Thai, "th"),
    (Script::Hangul, "ko"),
    (Script::Hiragana, "ja"),
    (Script::Katakana, "ja"),
    (Script::Han, "zh"),
];

#[derive(Clone, Copy, Default)]
struct Look {
    bold: bool,
    italic: bool,
    under: bool,
    strike: bool,
}
// A paragraph as it is read. Words outside any <p> have no tag.
struct Raw<'a> {
    tag: &'a str,
    runs: Vec<Run>,
}

fn element(tag: &str) -> String {
    let name = tag.trim_start_matches('/');
    let end = name.find(|c: char| !c.is_ascii_alphanumeric());
    name[..end.unwrap_or(name.len())].to_ascii_lowercase()
}
fn has_class(tag: &str, wanted: &str) -> bool {
    classes(tag).split_whitespace().any(|c| c == wanted)
}
// The properties of a tag's style, in small letters.
fn style(tag: &str) -> Vec<(String, String)> {
    let style = attribute(tag, "style").unwrap_or_default().to_lowercase();
    let all = style.split(';').filter_map(|part| part.split_once(':'));
    all.map(|(name, value)| (name.trim().to_owned(), value.trim().to_owned()))
        .collect()
}
// What this element adds to the words in it.
fn look(name: &str, tag: &str) -> Look {
    let style = style(tag);
    let set = |wanted: &str| style.iter().find(|(name, _)| name == wanted);
    let value = |wanted: &str| set(wanted).map_or("", |(_, value)| &value[..]);
    let weight = value("font-weight");
    let lines = [value("text-decoration"), value("text-decoration-line")].join(" ");
    Look {
        bold: matches!(name, "b" | "strong")
            || weight == "bold"
            || weight.parse::<u32>().is_ok_and(|weight| weight >= 600),
        italic: matches!(name, "i" | "em") || value("font-style") == "italic",
        under: matches!(name, "u" | "ins") || lines.contains("underline"),
        strike: matches!(name, "s" | "strike" | "del") || lines.contains("line-through"),
    }
}
// What XML can hold. A line ending in the file is only a space on the page.
fn kept(words: &str) -> String {
    let all = words.chars().filter_map(|c| match c {
        '\n' | '\r' | '\t' => Some(' '),
        c if c < ' ' || matches!(c, '\u{fffe}' | '\u{ffff}') => None,
        c => Some(c),
    });
    all.collect()
}
// A no-break space beside another space, or at an edge, was planted by NEO's old editor.
fn heal(runs: &mut [Run]) {
    let all: Vec<char> = runs.iter().fold(Vec::new(), |mut all, run| {
        if let Run::Text { words, .. } = run {
            all.extend(words.chars());
        }
        all
    });
    let open = |at: Option<usize>| {
        at.and_then(|at| all.get(at))
            .is_none_or(|c| c.is_whitespace())
    };
    let mut at = 0_usize;
    for run in runs {
        let Run::Text { words, .. } = run else {
            continue;
        };
        *words = words
            .chars()
            .map(|c| {
                let stray = c == '\u{a0}' && (open(at.checked_sub(1)) || open(Some(at + 1)));
                at += 1;
                if stray { ' ' } else { c }
            })
            .collect();
    }
}
fn said(runs: &[Run]) -> String {
    let all = runs.iter().map(|run| match run {
        Run::Text { words, .. } => &words[..],
        Run::Line => " ",
        Run::Note(_) => "",
    });
    all.collect()
}
// Whether there is anything to read in it, a footnote too.
fn has_words(para: &Para) -> bool {
    para.set == Set::Break
        || para.runs.iter().any(|run| match run {
            Run::Text { words, .. } => words
                .chars()
                .any(|c| !c.is_whitespace() && !matches!(c, '\u{200b}' | '\u{feff}')),
            Run::Line => false,
            Run::Note(_) => true,
        })
}
fn finish(raw: Option<Raw>, gray: &BTreeSet<String>, all: &mut Vec<Para>) {
    let Some(Raw { tag, mut runs }) = raw else {
        return;
    };
    while runs.last() == Some(&Run::Line) {
        runs.pop();
    }
    heal(&mut runs);
    let words = said(&runs);
    let stars = words.chars().all(|c| c.is_whitespace() || c == '*');
    let planted = attribute(tag, "data-sec-brk").is_some_and(|id| gray.contains(&id));
    let set = if has_class(tag, "scene-break") && stars {
        if planted {
            return;
        }
        runs.clear();
        Set::Break
    } else if has_class(tag, "litrpg") {
        Set::Box
    } else if has_class(tag, "poetry") {
        Set::Poetry
    } else if has_class(tag, "flush") {
        Set::Flush
    } else {
        Set::Prose
    };
    let style = style(tag);
    let aligned = style.iter().find(|(name, _)| name == "text-align");
    let align = match aligned.map(|(_, value)| &value[..]) {
        Some("center") if set != Set::Box => Align::Center,
        Some("right") if set != Set::Box => Align::Right,
        _ => Align::Natural,
    };
    all.push(Para {
        set,
        align,
        runs,
        language: None,
    });
}
fn push(runs: &mut Vec<Run>, new: String, look: Look) {
    if let Some(Run::Text {
        words,
        bold,
        italic,
        under,
        strike,
    }) = runs.last_mut()
        && (*bold, *italic, *under, *strike) == (look.bold, look.italic, look.under, look.strike)
    {
        *words += &new;
        return;
    }
    runs.push(Run::Text {
        words: new,
        bold: look.bold,
        italic: look.italic,
        under: look.under,
        strike: look.strike,
    });
}
// The gray lines of an outline, by their sections.
fn gray_sections(html: &str) -> BTreeSet<String> {
    let tags = html.match_indices('<');
    let tags = tags.filter_map(|(at, _)| next_tag(&html[at..]));
    let gray = tags.filter(|(tag, _)| element(tag) == "p" && has_class(tag, "ghost"));
    gray.filter_map(|(tag, _)| attribute(tag, "data-sec-id"))
        .collect()
}
// How the words come out, as NEO's exports have them. None is ever dropped.
fn read(html: &str) -> Vec<Para> {
    let gray = gray_sections(html);
    let mut all = Vec::new();
    let mut now: Option<Raw> = None;
    let mut open: Vec<(String, Look)> = Vec::new();
    // The element being left out, and how many of its kind are open.
    let mut hidden: Option<(String, usize)> = None;
    let mut rest = html;
    while !rest.is_empty() {
        let Some((tag, after)) = next_tag(rest) else {
            let next = rest.char_indices().skip(1).find(|(_, c)| *c == '<');
            let (text, after) = rest.split_at(next.map_or(rest.len(), |(at, _)| at));
            rest = after;
            let text = kept(&decode(text));
            if hidden.is_some() || text.is_empty() || (now.is_none() && text.trim().is_empty()) {
                continue;
            }
            let in_box = now.as_ref().is_some_and(|raw| has_class(raw.tag, "litrpg"));
            let italics = open.iter().filter(|(_, look)| look.italic).count();
            let look = Look {
                bold: open.iter().any(|(_, look)| look.bold),
                // Italic in italic is upright, but not in a box.
                italic: if in_box {
                    italics > 0
                } else {
                    italics % 2 == 1
                },
                under: open.iter().any(|(_, look)| look.under),
                strike: open.iter().any(|(_, look)| look.strike),
            };
            let raw = now.get_or_insert(Raw {
                tag: "",
                runs: Vec::new(),
            });
            push(&mut raw.runs, text, look);
            continue;
        };
        rest = after;
        let close = tag.starts_with('/');
        let name = element(tag);
        let block = BLOCKS.split_whitespace().any(|block| block == name);
        if let Some((what, depth)) = &mut hidden {
            // A paragraph ends where the next block begins, closed or not.
            if !(what == "p" && block && !close) {
                if *what == name {
                    *depth = if close { *depth - 1 } else { *depth + 1 };
                    if *depth == 0 {
                        hidden = None;
                    }
                }
                continue;
            }
            hidden = None;
        }
        if block {
            finish(now.take(), &gray, &mut all);
            if name == "p" && !close {
                if has_class(tag, "ghost") {
                    hidden = Some((name, 1));
                } else {
                    now = Some(Raw {
                        tag,
                        runs: Vec::new(),
                    });
                }
            }
            continue;
        }
        if close {
            if let Some(at) = open.iter().rposition(|(open, _)| *open == name) {
                open.truncate(at);
            }
            continue;
        }
        if name == "br" {
            match &mut now {
                Some(raw) if !raw.tag.is_empty() => raw.runs.push(Run::Line),
                _ => finish(now.take(), &gray, &mut all),
            }
            continue;
        }
        let note = has_class(tag, "fn");
        if note {
            let raw = now.get_or_insert(Raw {
                tag: "",
                runs: Vec::new(),
            });
            let words = attribute(tag, "data-note").unwrap_or_default();
            raw.runs.push(Run::Note(kept(&words)));
        }
        let void = matches!(
            &name[..],
            "" | "img" | "hr" | "wbr" | "input" | "meta" | "link"
        );
        if void || tag.ends_with('/') {
            continue;
        }
        if note
            || has_class(tag, "ph-mark")
            || has_class(tag, "darling-anchor")
            || has_class(tag, "ghost")
            || matches!(
                &name[..],
                "script" | "style" | "textarea" | "title" | "template"
            )
        {
            hidden = Some((name, 1));
        } else {
            let added = look(&name, tag);
            open.push((name, added));
        }
    }
    finish(now, &gray, &mut all);
    all
}
// The paragraphs of a page. In a story, an empty line is a blank line in the book, one for
// a run of them and none at an end. On other pages it is nothing.
pub fn paras(html: &str, story: bool) -> Vec<Para> {
    let all = read(html);
    let full: Vec<_> = all.iter().map(has_words).collect();
    let boxed: Vec<_> = all.iter().map(|para| para.set == Set::Box).collect();
    // Whether the box goes on to a line with words, that way.
    let goes_on = |mut at: usize, step: isize| loop {
        let Some(next) = at.checked_add_signed(step).filter(|at| *at < all.len()) else {
            return false;
        };
        if !boxed[next] {
            return false;
        }
        if full[next] {
            return true;
        }
        at = next;
    };
    let keep: Vec<_> = (0..all.len())
        .map(|at| {
            full[at]
                || if boxed[at] {
                    goes_on(at, -1) && goes_on(at, 1)
                } else {
                    story
                }
        })
        .collect();
    let mut out: Vec<Para> = Vec::new();
    for ((mut para, keep), full) in all.into_iter().zip(keep).zip(full) {
        if !keep {
            continue;
        }
        if !full && para.set != Set::Box {
            (para.set, para.align) = (Set::Blank, Align::Natural);
            para.runs.clear();
            if out.last().is_none_or(|last| last.set == Set::Blank) {
                continue;
            }
        }
        out.push(para);
    }
    if out.last().is_some_and(|last| last.set == Set::Blank) {
        out.pop();
    }
    out
}

// How many letters of each script, a language's own script standing for its relatives.
fn letters<'a>(paras: impl Iterator<Item = &'a Para>, japanese: bool) -> [usize; SCRIPTS.len()] {
    let mut counts = [0; SCRIPTS.len()];
    let runs = paras.flat_map(|para| &para.runs);
    for run in runs {
        let Run::Text { words, .. } = run else {
            continue;
        };
        for c in words.chars().filter(|c| c.is_alphabetic()) {
            let mut script = c.script();
            if japanese && matches!(script, Script::Han | Script::Katakana) {
                script = Script::Hiragana;
            }
            if let Some(at) = SCRIPTS.iter().position(|(known, _)| *known == script) {
                counts[at] += 1;
            }
        }
    }
    counts
}
fn primary(language: &str) -> String {
    let first = language.split(['-', '_']).next().unwrap_or_default();
    first.to_lowercase()
}
fn script_of(language: &str) -> Script {
    let language = primary(language);
    let other = match &language[..] {
        "mr" | "ne" | "sa" => Some(Script::Devanagari),
        "uk" | "be" | "bg" | "sr" | "mk" | "kk" | "mn" => Some(Script::Cyrillic),
        "fa" | "ur" => Some(Script::Arabic),
        "yi" => Some(Script::Hebrew),
        _ => None,
    };
    let known = SCRIPTS.iter().find(|(_, code)| *code == language);
    other
        .or(known.map(|(script, _)| *script))
        .unwrap_or(Script::Latin)
}
// Names the book's language, and gives each paragraph mostly in another script its own.
fn name_languages(book: &mut Manuscript, chosen: Option<String>) {
    let paras = book.sections.iter().flat_map(|section| &section.paras);
    book.language = chosen.unwrap_or_else(|| {
        let counts = letters(paras, false);
        let most = (0..SCRIPTS.len()).max_by_key(|at| (counts[*at], SCRIPTS.len() - at));
        SCRIPTS[most.unwrap_or_default()].1.to_owned()
    });
    let own = script_of(&book.language);
    for section in &mut book.sections {
        for para in &mut section.paras {
            let counts = letters(std::iter::once(&*para), own == Script::Hiragana);
            let all: usize = counts.iter().sum();
            let mostly = (0..SCRIPTS.len()).find(|at| counts[*at] * 2 > all);
            let other = mostly.map(|at| SCRIPTS[at]);
            para.language = other
                .filter(|(script, _)| *script != own)
                .map(|(_, code)| code);
        }
    }
}
// Text as XML holds it, without the characters it cannot hold.
pub fn xml(words: &str) -> String {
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
// A box keeps the writer's columns: every other space of a run, and one at its start.
pub fn spaced(words: &str) -> String {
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
// The language of the first Indic letter.
pub fn indic_language(words: &str) -> Option<&'static str> {
    let script = words.chars().find(|c| is_indic(*c))?.script();
    let known = SCRIPTS.iter().find(|(known, _)| *known == script);
    known.map(|(_, code)| *code)
}
// A line of the contents: which section, what it says and how far in.
pub struct Listed {
    pub at: usize,
    pub label: String,
    pub level: usize,
}
impl Manuscript {
    // NEO's contents: every section but the pages at the front.
    pub fn listed(&self) -> Vec<Listed> {
        let sections = self.sections.iter().enumerate();
        let listed = sections.filter(|(_, section)| !FRONT.contains(&section.kind));
        listed
            .map(|(at, section)| Listed {
                at,
                label: match section.kind {
                    "part" if !section.own.is_empty() => {
                        format!("{}: {}", section.heading, section.own)
                    }
                    _ if section.heading.is_empty() => self.title.clone(),
                    _ => section.heading.clone(),
                },
                level: usize::from(section.in_part),
            })
            .collect()
    }
}
impl Para {
    // Its words alone.
    pub fn text(&self) -> String {
        said(&self.runs).trim().to_owned()
    }
}
// A verse or a quote under a part's heading that is signed is not the part's title.
pub fn signed(words: &str) -> bool {
    let after = words.strip_prefix("--").or_else(|| words.strip_prefix('-'));
    words.starts_with(['—', '–']) || after.is_some_and(|rest| rest.starts_with(char::is_whitespace))
}
// The writer's own picture, when its name and its bytes are what NEO would have written.
fn cover(dir: &Path, name: &str) -> Option<(Vec<u8>, &'static str)> {
    let path = neo::art_name(name).then(|| dir.join(name))?;
    let kind = pictures::check(&path).ok()?;
    let named = name.ends_with(&format!(".{kind}"));
    named
        .then(|| fs::read(&path).ok())
        .flatten()
        .map(|data| (data, kind))
}
// A book's files as they were read, to be made into its sections.
pub struct Source {
    now: Version,
    meta: Value,
    library: Value,
    dir: PathBuf,
}
impl Book {
    pub fn source(&self) -> Result<Source, String> {
        let read = self.export_source().map_err(|error| error.to_string())?;
        let (now, meta, library, dir) = read;
        Ok(Source {
            now,
            meta,
            library,
            dir: dir.to_owned(),
        })
    }
    #[cfg(test)]
    pub fn manuscript(&self, uuid: String) -> Result<Manuscript, String> {
        Ok(self.source()?.manuscript(uuid))
    }
}
impl Source {
    // The whole book for an export, as its files were read.
    pub fn manuscript(&self, uuid: String) -> Manuscript {
        let Self {
            now,
            meta,
            library,
            dir,
        } = self;
        let chosen = neo::trimmed(&library["spellLanguage"]);
        let titles_alone = library["exportCustomChapterTitles"] == true;
        let headings = neo::chapters(meta);
        let keys: Vec<_> = headings
            .iter()
            .map(|heading| {
                let known = neo::KINDS
                    .into_iter()
                    .find(|(_, name)| *name == heading.kind);
                known.map_or("unnumbered", |(key, _)| key)
            })
            .collect();
        let story = |key: &&str| STORY.contains(key) || *key == "part";
        // The only chapter of a book has no heading, unless the writer named it.
        let solo = keys.iter().filter(|key| story(key)).eq(["chapter"].iter());
        let mut book = Manuscript {
            title: neo::title(meta),
            subtitle: neo::trimmed(&meta["subtitle"]).unwrap_or_default(),
            author: neo::trimmed(&meta["author"]).unwrap_or_else(|| "Anonymous".into()),
            language: String::new(),
            uuid,
            cover: neo::trimmed(&meta["coverImage"]).and_then(|name| cover(dir, &name)),
            sections: Vec::new(),
            contents: false,
        };
        let mut contents_at = None;
        let mut in_part = false;
        for (heading, kind) in headings.into_iter().zip(keys) {
            if kind == "part" {
                in_part = true;
            } else if ["epilogue", "acknowledgments", "about"].contains(&kind) {
                in_part = false;
            }
            if kind == "contents" {
                contents_at.get_or_insert(book.sections.len());
                continue;
            }
            let html = now.texts.get(&heading.id).map_or("", |html| &html[..]);
            let mut paras = paras(html, STORY.contains(&kind));
            let (mut name, mut own) = (heading.name, heading.title);
            if FRONT.contains(&kind) {
                if paras.is_empty() {
                    continue;
                }
                name.clear();
                own.clear();
            } else if ["acknowledgments", "about"].contains(&kind) {
                if paras.is_empty() {
                    continue;
                }
                own.clear();
            } else if kind == "part" {
                let first = paras.first().filter(|para| para.set != Set::Break);
                let title = first.map(|para| said(&para.runs).trim().to_owned());
                own = title.filter(|title| !signed(title)).unwrap_or_default();
                if !own.is_empty() {
                    paras.remove(0);
                }
            } else if kind == "unnumbered" {
                own = neo::trimmed(&meta["chapterTitles"][&heading.id]).unwrap_or_default();
                name.clone_from(&own);
            } else if !own.is_empty() {
                if titles_alone {
                    name.clone_from(&own);
                } else {
                    // The dash follows the language, which may not be known yet.
                    name += " \u{0} ";
                    name += &own;
                }
            }
            if solo && kind == "chapter" && own.is_empty() {
                name.clear();
            }
            book.sections.push(Section {
                kind,
                heading: name,
                own,
                in_part: in_part && STORY.contains(&kind),
                front: false,
                paras,
            });
        }
        book.contents = contents_at.is_some();
        match contents_at {
            Some(at) => book
                .sections
                .iter_mut()
                .take(at)
                .for_each(|s| s.front = true),
            None => {
                let front = book.sections.iter_mut();
                let front = front.take_while(|section| FRONT.contains(&section.kind));
                front.for_each(|section| section.front = true);
            }
        }
        name_languages(&mut book, chosen);
        let dash = if EN_DASH.contains(&&primary(&book.language)[..]) {
            "–"
        } else {
            "—"
        };
        for section in &mut book.sections {
            section.heading = section.heading.replacen('\u{0}', dash, 1);
        }
        book
    }
}
fn in_block(c: char) -> bool {
    ('\u{d00}'..='\u{d7f}').contains(&c)
}
// Whether there is any Malayalam in it, so that a file of it needs the font.
pub fn has_malayalam(book: &Manuscript) -> bool {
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
#[cfg(test)]
#[path = "manuscript_tests.rs"]
mod tests;
