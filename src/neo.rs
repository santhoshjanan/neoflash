// Reads a NEO 2 library. Nothing here writes: NEO's own repairs are only imitated in memory.
// Rules follow reference/neo at d01b351, main.js and app/core.js (MIT, Hugh Howey).
use serde_json::Value;
use std::{fs, io, path::Path};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Overview {
    pub shelves: Vec<Shelf>,
    pub unshelved: usize,
    pub missing: usize,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shelf {
    pub name: String,
    pub books: Vec<Entry>,
    // NEO made one book of it, so nothing on it is moved.
    pub bound: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub folder: String,
    pub title: String,
    // The count and goal that the book keeps. What is not a whole number is 0.
    pub words: u64,
    pub goal: u64,
    // Empty where the book names nobody.
    pub author: String,
    // The seed of the cover that was chosen here.
    pub cover: Option<String>,
    // The file of the writer's own picture, where NEO would show it.
    pub picture: Option<String>,
    // It has a picture that is not shown.
    pub hidden: bool,
}
// A cover picture as NEO names it: cover-123.png.
pub fn art_name(name: &str) -> bool {
    let parts = name
        .strip_prefix("cover-")
        .and_then(|rest| rest.split_once('.'));
    parts.is_some_and(|(number, kind)| {
        !number.is_empty()
            && number.bytes().all(|byte| byte.is_ascii_digit())
            && ["png", "jpg", "webp"].contains(&kind)
    })
}
// NEO's own choice between the writer's picture and the covers it draws.
fn art(meta: &Value) -> (Option<String>, bool) {
    let Some(name) = trimmed(&meta["coverImage"]).filter(|name| art_name(name)) else {
        return (None, false);
    };
    let painted = &meta["coverArt"];
    let done = painted["status"] == "done" && trimmed(&painted["file"]).is_some();
    let hidden = match meta["coverMode"].as_str() {
        Some("abstract") => true,
        Some("painted") => done,
        _ => false,
    };
    if hidden {
        (None, true)
    } else {
        (Some(name), false)
    }
}

fn names(dir: &Path) -> io::Result<Vec<String>> {
    let mut names = Vec::new();
    for entry in fs::read_dir(dir)? {
        if let Ok(name) = entry?.file_name().into_string() {
            names.push(name);
        }
    }
    names.sort();
    Ok(names)
}
pub fn recognise(dir: &Path) -> io::Result<()> {
    let found = match names(dir) {
        Ok(names) => names
            .iter()
            .any(|name| name.starts_with("book-") || name.starts_with("library.json")),
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => return Err(error),
        Err(_) => false,
    };
    if found {
        Ok(())
    } else {
        Err(io::Error::other(
            "This is not a NEO library. Choose the folder that contains library.json.",
        ))
    }
}
// The file, then what an interrupted write left, then the version before it.
pub fn json(dir: &Path, name: &str) -> Option<Value> {
    ["", ".tmp", ".bak"].iter().find_map(|spare| {
        let data = fs::read(dir.join(format!("{name}{spare}"))).ok()?;
        serde_json::from_slice::<Value>(&data)
            .ok()
            .filter(Value::is_object)
    })
}
// One plain name, so nothing in a library can point outside it.
pub fn inside(name: &str) -> bool {
    !matches!(name, "" | "." | "..") && !name.contains(['/', '\\', ':', '\0'])
}
pub fn strings(value: &Value) -> Vec<String> {
    let all = value.as_array().into_iter().flatten();
    all.filter_map(|v| v.as_str().map(str::to_owned)).collect()
}
pub fn trimmed(value: &Value) -> Option<String> {
    let text = value.as_str()?.trim();
    (!text.is_empty()).then(|| text.to_owned())
}
pub fn book(dir: &Path, folder: &str) -> Option<Value> {
    if !inside(folder) {
        return None;
    }
    let dir = dir.join(folder);
    json(&dir, "book.json").or_else(|| {
        let files = names(&dir.join("chapters")).ok()?;
        let order: Vec<_> = files
            .iter()
            .filter_map(|name| name.strip_suffix(".html"))
            .collect();
        Some(serde_json::json!({ "chapterOrder": order }))
    })
}
pub fn title(meta: &Value) -> String {
    trimmed(&meta["title"]).unwrap_or_else(|| "Untitled".into())
}

// A shelf as it is shown, also when NEO gave it no name.
pub fn shelf_name(shelf: &Value) -> String {
    trimmed(&shelf["name"]).unwrap_or_else(|| "Untitled".into())
}
pub fn overview(dir: &Path) -> io::Result<Overview> {
    recognise(dir)?;
    let folders: Vec<_> = names(dir)?
        .into_iter()
        .filter(|name| name.starts_with("book-") && dir.join(name).is_dir())
        .collect();
    let listed: Vec<(String, bool, Vec<String>)> = match json(dir, "library.json") {
        Some(library) => library["shelves"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|shelf| {
                let name = shelf_name(shelf);
                let bound = shelf["binding"]["bound"] == true;
                (name, bound, strings(&shelf["bookIds"]))
            })
            .collect(),
        None => vec![("Works in Progress".into(), false, folders.clone())],
    };
    let mut missing = 0;
    let mut shelves = Vec::new();
    for (name, bound, ids) in &listed {
        let mut books = Vec::new();
        for folder in ids.iter().filter(|id| inside(id)) {
            match book(dir, folder) {
                Some(meta) => books.push(Entry {
                    folder: folder.clone(),
                    title: title(&meta),
                    words: meta["wordCount"].as_u64().unwrap_or(0),
                    goal: meta["wordGoal"].as_u64().unwrap_or(0),
                    author: trimmed(&meta["author"]).unwrap_or_default(),
                    cover: trimmed(&meta["neoflashCover"]),
                    picture: art(&meta).0,
                    hidden: art(&meta).1,
                }),
                None => missing += 1,
            }
        }
        shelves.push(Shelf {
            name: name.clone(),
            books,
            bound: *bound,
        });
    }
    let unshelved = folders
        .iter()
        .filter(|folder| !listed.iter().any(|(_, _, ids)| ids.contains(folder)))
        .count();
    Ok(Overview {
        shelves,
        unshelved,
        missing,
    })
}

// Each kind as NEO stores it and as it is shown, in NEO's order.
pub const KINDS: [(&str, &str); 11] = [
    ("copyright", "Copyright"),
    ("dedication", "Dedication"),
    ("epigraph", "Epigraph"),
    ("contents", "Contents"),
    ("prologue", "Prologue"),
    ("part", "Part"),
    ("chapter", "Chapter"),
    ("unnumbered", "Unnumbered Chapter"),
    ("epilogue", "Epilogue"),
    ("acknowledgments", "Acknowledgments"),
    ("about", "About the Author"),
];
fn kind(meta: &Value, order: &[String], id: &str) -> &'static str {
    let stored = &meta["chapterKinds"][id];
    if let Some((stored, name)) = KINDS.into_iter().find(|(known, _)| stored == *known) {
        return if stored == "unnumbered" { "" } else { name };
    }
    // NEO 1 kept these as roles of the first and last chapters.
    let role = |key: &str, at: Option<&String>| {
        order.len() >= 2 && meta[key] == id && at.is_some_and(|c| c == id)
    };
    if role("prologue", order.first()) {
        "Prologue"
    } else if role("epilogue", order.last()) {
        "Epilogue"
    } else {
        "Chapter"
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Heading {
    pub id: String,
    // As NEO's list of kinds has it, and empty for an unnumbered chapter.
    pub kind: &'static str,
    pub name: String,
    pub title: String,
}
// Each chapter in order, named and numbered as in NEO.
pub fn chapters(meta: &Value) -> Vec<Heading> {
    let order = strings(&meta["chapterOrder"]);
    let (mut chapters, mut parts) = (0, 0);
    order
        .iter()
        .map(|id| {
            let kind = kind(meta, &order, id);
            let mut title = trimmed(&meta["chapterTitles"][id]).unwrap_or_default();
            let name = match kind {
                "" if title.is_empty() => "Untitled".into(),
                "" => std::mem::take(&mut title),
                "Chapter" => {
                    chapters += 1;
                    format!("Chapter {chapters}")
                }
                "Part" => {
                    parts += 1;
                    if meta["restartNumbering"] == true {
                        chapters = 0;
                    }
                    format!("Part {}", roman(parts))
                }
                name => name.to_owned(),
            };
            Heading {
                id: id.clone(),
                kind,
                name,
                title,
            }
        })
        .collect()
}
fn roman(mut n: usize) -> String {
    let mut out = String::new();
    for (value, letters) in [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ] {
        while n >= value {
            out += letters;
            n -= value;
        }
    }
    out
}

// The words of a chapter for reading. Never use this for text that will be saved.
pub fn plain_text(html: &str) -> String {
    let mut out = String::new();
    let mut rest = html;
    let (mut started, mut open) = (false, false);
    let mut breaks = 0;
    // The element being left out, and how many of its kind are open.
    let mut hidden: Option<(String, usize)> = None;
    while !rest.is_empty() {
        let Some((tag, after)) = next_tag(rest) else {
            let end = rest
                .char_indices()
                .skip(1)
                .find(|(_, c)| *c == '<')
                .map_or(rest.len(), |(i, _)| i);
            let text = decode(&rest[..end].replace(['\n', '\r', '\t'], " "));
            rest = &rest[end..];
            if hidden.is_none() && (open || !text.trim().is_empty()) {
                out.extend(std::iter::repeat_n('\n', std::mem::take(&mut breaks)));
                out += &text;
            }
            continue;
        };
        rest = after;
        let close = tag.starts_with('/');
        let name = tag.trim_start_matches('/');
        let name = name
            .split(|c: char| !c.is_ascii_alphanumeric())
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        if let Some((what, depth)) = &mut hidden {
            if *what == name {
                *depth = if close { *depth - 1 } else { *depth + 1 };
                if *depth == 0 {
                    hidden = None;
                }
            }
            continue;
        }
        if close {
            open &= name != "p";
            continue;
        }
        let class = classes(tag);
        let has = |wanted: &str| class.split_whitespace().any(|c| c == wanted);
        if (name == "p" && has("ghost")) || has("ph-mark") {
            hidden = Some((name, 1));
        } else if name == "p" {
            if started {
                out.push('\n');
            }
            (started, open) = (true, true);
            breaks = 0;
        } else if name == "br" {
            breaks += 1;
        }
    }
    out
}
// The inside of the tag that starts here and what follows it, or None for text.
pub fn next_tag(rest: &str) -> Option<(&str, &str)> {
    let tag = rest.strip_prefix('<')?;
    if let Some(comment) = tag.strip_prefix("!--") {
        let end = comment.find("-->").map_or(comment.len(), |i| i + 3);
        return Some(("", &comment[end..]));
    }
    if !tag.starts_with(|c: char| c.is_ascii_alphabetic() || c == '/' || c == '!') {
        return None;
    }
    let mut quote = None;
    for (i, c) in tag.char_indices() {
        match (quote, c) {
            (None, '>') => return Some((&tag[..i], &tag[i + 1..])),
            (None, '"' | '\'') => quote = Some(c),
            (Some(open), c) if open == c => quote = None,
            _ => {}
        }
    }
    Some(("", ""))
}
pub fn classes(tag: &str) -> &str {
    let mut rest = tag;
    while let Some((before, value)) = rest.split_once("=\"") {
        let Some((value, after)) = value.split_once('"') else {
            break;
        };
        if before.trim_end().ends_with(" class") {
            return value;
        }
        rest = after;
    }
    ""
}
pub fn decode(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('&') {
        out += before;
        let known = after.split_once(';').and_then(|(name, after)| {
            let c = match name {
                "amp" => '&',
                "lt" => '<',
                "gt" => '>',
                "quot" => '"',
                "nbsp" => '\u{a0}',
                _ => {
                    let code = name.strip_prefix('#')?;
                    let number = match code.strip_prefix(['x', 'X']) {
                        Some(hex) => u32::from_str_radix(hex, 16),
                        None => code.parse(),
                    };
                    char::from_u32(number.ok()?)?
                }
            };
            Some((c, after))
        });
        match known {
            Some((c, after)) => {
                out.push(c);
                rest = after;
            }
            None => {
                out.push('&');
                rest = after;
            }
        }
    }
    out + rest
}
#[cfg(test)]
#[path = "neo_tests.rs"]
pub mod tests;
