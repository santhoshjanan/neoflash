use crate::{document::canonical, editor::Editor, markup::Passage};

#[derive(Clone, Debug)]
pub struct Carried {
    pub words: String,
    pub passage: Option<Passage>,
    pub cut_from_story: bool,
}

#[derive(Clone, Debug)]
pub enum Transfer {
    Cut,
    Paste { passage: Passage, moved: bool },
}

impl Carried {
    pub fn selected(editor: &Editor) -> Option<Self> {
        if let Some(chapter) = editor.chapter() {
            let (a, b) = editor.selected();
            let passage = chapter.copied(a, b)?;
            return Some(Self {
                words: canonical(&passage.text),
                passage: Some(passage),
                cut_from_story: false,
            });
        }
        editor.content.selection().map(|words| Self {
            words: canonical(&words),
            passage: None,
            cut_from_story: false,
        })
    }

    pub fn matches(&self, pasted: &str) -> bool {
        self.words == canonical(pasted)
    }
}

#[cfg(test)]
#[path = "carried_tests.rs"]
mod tests;
