// The gray lines that an outline's sections put on a page, as NEO's syncGhosts does.
// reference/neo at d01b351, app/tabs.js (MIT, Hugh Howey).
use super::*;

fn mark(para: &Para) -> Option<&str> {
    let (_, after) = para.open.split_once(" data-sec-id=\"")?;
    after.split_once('"').map(|(id, _)| id)
}
fn element_of(tag: &str, words: &str) -> Rc<Para> {
    let words = words.replace('&', "&amp;").replace('<', "&lt;");
    let words = words.replace('>', "&gt;").replace('\u{a0}', "&nbsp;");
    let source = format!("<{tag}>{words}</p>");
    Rc::new(Para::read(tag, &source))
}
fn ghost(id: &str, words: &str) -> Rc<Para> {
    element_of(&format!("p class=\"ghost\" data-sec-id=\"{id}\""), words)
}
fn pause(id: &str) -> Rc<Para> {
    element_of(
        &format!("p class=\"scene-break\" data-sec-brk=\"{id}\""),
        "***",
    )
}

impl Chapter {
    // Whether the writer has words of their own where this section's line was.
    pub fn has_written(&self, section: &str) -> bool {
        let written = |p: &Rc<Para>| p.kind != Kind::Ghost && mark(p) == Some(section);
        self.paras.iter().any(written)
    }
    // The page with a gray line for every section that has words, given as id and words.
    // Written prose is never touched. None when the result could not be read back.
    pub fn with_notes(&self, notes: &[(String, String)]) -> Option<Self> {
        let mut next = self.clone();
        let words = |id: &str| notes.iter().find(|n| n.0 == id).map(|n| n.1.as_str());
        // A gray line whose note is gone or empty leaves; the others take its words.
        let mut i = 0;
        while i < next.paras.len() {
            let para = &next.paras[i];
            let id = mark(para).filter(|_| para.kind == Kind::Ghost);
            let Some(id) = id.map(str::to_owned) else {
                i += 1;
                continue;
            };
            match words(&id).filter(|words| !words.is_empty()) {
                Some(words) => {
                    if para.text != words {
                        let mut new = ghost(&id, words);
                        Rc::make_mut(&mut new).before = para.before.clone();
                        next.paras[i] = new;
                    }
                    i += 1;
                }
                None => i = next.drop_ghost(i),
            }
        }
        // A note with no place yet goes before the next section that is there, or at the end.
        for (i, (id, words)) in notes.iter().enumerate() {
            if words.is_empty() || next.paras.iter().any(|p| mark(p) == Some(id)) {
                continue;
            }
            let after = notes[i + 1..]
                .iter()
                .find_map(|(id, _)| next.paras.iter().position(|p| mark(p) == Some(id)));
            next.place_ghost(after, id, words);
        }
        if next == *self {
            return Some(next);
        }
        next.checked()
    }
    // Takes the gray line here, with the break made for it. Gives where to go on.
    fn drop_ghost(&mut self, at: usize) -> usize {
        let is_break = |i: usize| self.paras.get(i).is_some_and(|p| p.kind == Kind::Break);
        let above = at.checked_sub(1).filter(|i| is_break(*i));
        let below = (at + 1 < self.paras.len()).then_some(at + 1);
        let gone = match (above, below) {
            (Some(above), below) if below.is_none_or(is_break) => above..at + 1,
            (None, Some(below)) if at == 0 && is_break(below) => at..below + 1,
            _ => at..at + 1,
        };
        let start = gone.start;
        *self = self.splice(gone, Vec::new());
        if self.paras.is_empty() {
            self.paras.push(Rc::new(Para::new("<p>", Vec::new())));
        }
        start
    }
    fn place_ghost(&mut self, after: Option<usize>, id: &str, words: &str) {
        if let Some(found) = after {
            // Where that section begins: its break, or the first line.
            let is_break = |i: &usize| self.paras[*i].kind == Kind::Break;
            let start = (0..=found).rev().find(is_break).unwrap_or(0);
            let new = if self.paras[start].kind == Kind::Break {
                [pause(id), ghost(id, words)]
            } else {
                [ghost(id, words), pause(id)]
            };
            self.paras.splice(start..start, new);
            return;
        }
        let filled = self.paras.iter().any(|p| !p.is_blank());
        let ended = self.paras.last().is_some_and(|p| p.kind == Kind::Break);
        if filled && !ended {
            self.paras.push(pause(id));
        }
        self.paras.push(ghost(id, words));
    }
}
