use crate::{document::canonical, editor::Editor, markup::Passage};

#[derive(Clone, Debug)]
pub struct Carried {
    #[cfg(windows)]
    sequence: Option<std::num::NonZeroU32>,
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
                #[cfg(windows)]
                sequence: None,
                words: canonical(&passage.text),
                passage: Some(passage),
                cut_from_story: false,
            });
        }
        editor.content.selection().map(|words| Self {
            #[cfg(windows)]
            sequence: None,
            words: canonical(&words),
            passage: None,
            cut_from_story: false,
        })
    }

    pub fn matches(&self, pasted: &str) -> bool {
        #[cfg(windows)]
        if self.sequence.is_none() || self.sequence != sequence() {
            return false;
        }
        self.words == canonical(pasted)
    }
}

// Puts words on the clipboard and gives the number it has with them.
#[cfg(windows)]
fn stamped<Lock>(
    lock: Option<Lock>,
    write: impl FnOnce() -> bool,
    number: impl FnOnce() -> Option<std::num::NonZeroU32>,
) -> Option<Option<std::num::NonZeroU32>> {
    let lock = lock?;
    let written = write();
    // Windows adds its own formats on closing, so the number is read after it.
    drop(lock);
    written.then(number)
}

#[cfg(windows)]
fn sequence() -> Option<std::num::NonZeroU32> {
    #[cfg(test)]
    return std::num::NonZeroU32::new(1);
    #[cfg(not(test))]
    clipboard_win::raw::seq_num()
}

impl crate::App {
    pub fn copy_plain(&mut self, words: String) -> iced::Task<crate::Msg> {
        self.carried = None;
        iced::clipboard::write(words)
    }

    pub fn copy_passage(&mut self, copy: Carried) -> iced::Task<crate::Msg> {
        #[cfg(all(windows, not(test)))]
        {
            let mut copy = copy;
            let written = stamped(
                clipboard_win::Clipboard::new_attempts(10).ok(),
                || clipboard_win::raw::set_string(&copy.words).is_ok(),
                sequence,
            );
            if let Some(number) = written {
                copy.sequence = number;
                self.carried = Some(copy);
                return iced::Task::none();
            }
            self.copy_plain(copy.words)
        }
        #[cfg(any(not(windows), test))]
        {
            #[cfg(windows)]
            let copy = Carried {
                sequence: sequence(),
                ..copy
            };
            let task = iced::clipboard::write(copy.words.clone());
            self.carried = Some(copy);
            task
        }
    }
}

#[cfg(test)]
pub fn seed_copy(app: &mut crate::App) {
    let mut editor = Editor::styled(crate::markup::Chapter::parse("<p><b>old</b></p>").unwrap());
    editor
        .content
        .perform(iced::widget::text_editor::Action::SelectAll);
    let _ = app.copy_passage(Carried::selected(&editor).unwrap());
    assert!(app.carried.is_some());
}

#[cfg(test)]
#[path = "carried_tests.rs"]
mod tests;
