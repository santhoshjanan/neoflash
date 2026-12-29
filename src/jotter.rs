// The box at the foot of the window where a footnote is written, and what becomes of the
// words of one that leaves the page.
// Rules follow reference/neo at d01b351, app/footnotes.js (MIT, Hugh Howey).
use super::*;
use darlings::{Darling, Edit as Move};
use history::{Caret, Step};
use markup::{Chapter, DAGGER, Mark, Place};
use text_editor::{Action, Cursor, Edit, Position};

// The name of its field.
pub const BOX: &str = "jot";
// The size of its words, whatever the size of the story's.
const SIZE: u16 = 17;
const WHERE: &str = "A footnote goes into the story. Click into a line of it first.";

pub struct Jotter {
    // Just before its mark in the chapter.
    at: Place,
    pub page: Editor,
    // Its words when the box opened.
    first: String,
    // The chapter and the caret from before, for one step in the history.
    before: Chapter,
    from: Cursor,
    new: bool,
}

// A footnote is one line. Every line break and tab in it is a space.
fn one_line(words: &str) -> String {
    let breaks = |c: char| matches!(c, '\n' | '\r' | '\t');
    let mut out = String::new();
    for (i, part) in words.split(breaks).filter(|p| !p.is_empty()).enumerate() {
        if i > 0 || words.starts_with(breaks) {
            out.push(' ');
        }
        out += part;
    }
    if words.ends_with(breaks) {
        out.push(' ');
    }
    out
}
fn caret((line, column): Place) -> Cursor {
    Cursor {
        position: Position { line, column },
        selection: None,
    }
}

impl App {
    // Adds a footnote at the caret, or at the end of the selection. Beside a number it
    // opens that one.
    pub fn footnote(&mut self) -> Task<Msg> {
        let page = self.editor.chapter().filter(|_| self.writing());
        let Some(before) = page.filter(|_| self.book.is_some()).cloned() else {
            return self.settle();
        };
        let (a, b) = self.editor.selected();
        if a == b
            && let Some((at, Mark::Note(words))) = before.mark_at(b)
        {
            self.open_jotter(at, &words, before, false);
            return self.settle();
        }
        // NeoFlash's own setting says whether new ones can be made.
        if !self.footnotes {
            return self.settle();
        }
        self.refused = None;
        let Ok((next, _)) = before.add_mark(b, &Mark::Note(String::new())) else {
            self.say(WHERE.into());
            return self.settle();
        };
        let from = self.editor.cursor();
        self.editor.become_chapter(next, from);
        self.open_jotter(b, "", before, true);
        Task::batch([self.changed(), self.settle()])
    }
    fn open_jotter(&mut self, at: Place, words: &str, before: Chapter, new: bool) {
        let first = one_line(words);
        self.jotter = Some(Jotter {
            at,
            page: studio::at(Editor::new(&first), 0, first.len()),
            first,
            before,
            from: self.editor.cursor(),
            new,
        });
        self.focus = None;
        self.held = false;
        self.adding = None;
        self.run = 0;
        self.close_peek();
        // The page is not as tall now, and still shows its caret.
        self.reveal = 2;
    }
    // What a message does while the box is open. None when it goes on as usual, which
    // closes the box first unless it leaves the page as it is.
    pub fn while_jotting(&mut self, msg: &Msg) -> Option<Task<Msg>> {
        use keyboard::{Key, key::Named};
        match msg {
            Msg::Jot(action) => return Some(self.jot(action.clone())),
            Msg::Undo | Msg::Redo => {
                if let Some(jotter) = &mut self.jotter {
                    if matches!(msg, Msg::Undo) {
                        jotter.page.undo();
                    } else {
                        jotter.page.redo();
                    }
                }
                return Some(Task::batch([self.jotted(), self.settle()]));
            }
            // These are for the words of the story.
            Msg::Style(_) | Msg::Darling(darlings::Act::Move) => {}
            Msg::JotDone | Msg::Footnote | Msg::Key(Key::Named(Named::Escape), ..) => {
                // The input method keeps its own Enter and Escape.
                if self.composing {
                    return Some(Task::none());
                }
                self.spent = matches!(msg, Msg::JotDone);
                self.close_jotter();
                return Some(Task::batch([self.changed(), self.settle()]));
            }
            Msg::JotTurn(back) => {
                self.turn_jotter(*back);
                return Some(Task::batch([self.changed(), self.settle()]));
            }
            Msg::Edit(Action::Scroll { .. })
            | Msg::Save
            | Msg::Wake
            | Msg::Cut
            | Msg::Copy
            | Msg::Paste
            | Msg::PastePlain
            | Msg::Pasted(_)
            | Msg::PlainText(_)
            | Msg::SelectAll
            | Msg::Composing(_)
            | Msg::Unfocused
            | Msg::Refocused
            | Msg::Opened(_)
            | Msg::Chosen(_)
            | Msg::Bar(_)
            | Msg::MenuHeight(_)
            | Msg::Minimize
            | Msg::Maximize
            | Msg::Unsaid
            | Msg::Stir(_)
            | Msg::Peek(_)
            | Msg::Over(..)
            | Msg::Out(_)
            | Msg::Edge(_)
            | Msg::Frame
            | Msg::Reveal
            | Msg::Released
            | Msg::EnterReleased
            | Msg::Key(Key::Named(Named::Alt | Named::F10), ..) => return None,
            _ => {
                self.close_jotter();
                self.dirty = self.modified();
                return None;
            }
        }
        Some(self.settle())
    }
    fn jot(&mut self, action: Action) -> Task<Msg> {
        let Some(jotter) = &mut self.jotter else {
            return Task::none();
        };
        let editing = action.is_edit();
        jotter.page.apply(match action {
            Action::Edit(Edit::Paste(words)) => Action::Edit(Edit::Paste(one_line(&words).into())),
            Action::Edit(Edit::Enter | Edit::Insert('\n' | '\t')) => {
                Action::Edit(Edit::Insert(' '))
            }
            action => action,
        });
        if !editing {
            return Task::none();
        }
        self.hush();
        self.jotted()
    }
    // Puts the words into the chapter at once, so that saving and recovery have them.
    fn jotted(&mut self) -> Task<Msg> {
        let Some((jotter, chapter)) = self.jotter.as_ref().zip(self.editor.chapter()) else {
            return Task::none();
        };
        if let Some(next) = chapter.set_note(jotter.at, &jotter.page.text()) {
            let cursor = self.editor.cursor();
            self.editor.become_chapter(next, cursor);
        }
        self.changed()
    }
    // Back to the sentence, just past the number. A footnote without words goes. All that
    // was done in the box is one step.
    fn close_jotter(&mut self) {
        let Some(jotter) = self.jotter.take() else {
            return;
        };
        let Some(chapter) = self.editor.chapter() else {
            return;
        };
        let Jotter {
            at, before, from, ..
        } = jotter;
        let words = jotter.page.text();
        let past = caret((at.0, at.1 + DAGGER.len()));
        self.reveal = 2;
        let next = match words.trim() {
            "" if jotter.new => return self.editor.become_chapter(before, from),
            "" => chapter.without_note(at),
            _ if words == jotter.first => return self.editor.become_chapter(before, past),
            words => chapter.set_note(at, words),
        };
        if let Some(next) = next {
            let to = if words.trim().is_empty() {
                caret(at)
            } else {
                past
            };
            self.editor.become_chapter(next, to);
        }
        self.note(before, from, false);
    }
    // To the next footnote of the chapter, or back. At the last one nothing happens.
    fn turn_jotter(&mut self, back: bool) {
        let at = self.jotter.as_ref().map(|jotter| jotter.at);
        let notes = || {
            self.editor
                .chapter()
                .map(Chapter::notes)
                .unwrap_or_default()
        };
        let all = notes();
        let Some(now) = all.iter().position(|(known, _)| Some(*known) == at) else {
            return;
        };
        let left = if back { now } else { all.len() - now - 1 };
        if left == 0 {
            return;
        }
        self.close_jotter();
        let after = self
            .editor
            .chapter()
            .map(Chapter::notes)
            .unwrap_or_default();
        // One without words is gone now.
        let next = match back {
            true => now - 1,
            false => now + 1 + after.len() - all.len(),
        };
        if let Some((at, words)) = after.into_iter().nth(next)
            && let Some(chapter) = self.editor.chapter().cloned()
        {
            self.editor.move_to(caret(at));
            self.open_jotter(at, &words, chapter, false);
        }
    }
    // The last edit took footnotes off the page. Their words go into Darlings first, in
    // one step with it. None when there were none with words.
    pub fn keep_shed(&mut self) -> Option<Task<Msg>> {
        let shed = std::mem::take(&mut self.editor.shed);
        let words: Vec<_> = shed.iter().map(|words| words.trim()).collect();
        let words: Vec<_> = words
            .into_iter()
            .filter(|words| !words.is_empty())
            .collect();
        if words.is_empty() {
            return None;
        }
        let id = self.on_page()?.to_owned();
        let (before, from) = self.editor.take_step()?;
        let (after, to) = (self.editor.chapter()?.clone(), self.editor.cursor());
        // The page waits until they are safe.
        self.editor.become_chapter(before.clone(), from);
        let html = before.html();
        let same = |app: &Self| {
            app.on_page() == Some(&id) && app.editor.chapter().is_some_and(|c| c.html() == html)
        };
        if !self.ready_to_arrange() || !same(self) {
            let why = "The chapter could not be saved, so the footnote stayed on your page.";
            self.refused = Some(why.into());
            return Some(self.after_arranging());
        }
        let now = (self.moment)();
        let kept = words
            .iter()
            .map(|words| Darling::of_footnote(words, &id, now));
        let kept: Vec<_> = kept.collect();
        let drops = kept.iter().rev().map(|darling| Move::Drop {
            id: darling.id().into(),
        });
        let place = |cursor| Caret {
            id: id.clone(),
            cursor: Some(cursor),
        };
        let mut step = Step {
            notes: Vec::new(),
            chapters: vec![(id.clone(), Some(before), Some(after))],
            edits: Vec::new(),
            back: Vec::new(),
            darlings_back: drops.collect(),
            stickies: Vec::new(),
            stickies_back: Vec::new(),
            darlings: kept
                .into_iter()
                .map(|darling| Move::Add { at: 0, darling })
                .collect(),
            from: place(from),
            to: place(to),
            credit: Vec::new(),
            sprint: None,
            unit: self.unit,
        };
        if self.move_passage(&mut step, true) {
            self.history.add(step);
            self.say(match words.len() {
                1 => "Footnote removed. Its words are in Darlings. Ctrl+Z brings it back.".into(),
                n => format!(
                    "{n} footnotes removed. Their words are in Darlings. Ctrl+Z brings them back."
                ),
            });
        }
        Some(self.after_arranging())
    }
    pub fn jotter_view(&self) -> Option<Element<'_, Msg>> {
        let jotter = self.jotter.as_ref()?;
        let colours = self.paint();
        let small = |words: String, colour| text(words).size(14).color(colour);
        let number = self.editor.number_at(jotter.at);
        let indic = u32::from(SIZE) * u32::from(self.indic_size) / u32::from(self.size.max(1));
        let indic = u16::try_from(indic).unwrap_or(SIZE);
        let words = text_editor(&jotter.page.content)
            .id(BOX)
            .on_action(Msg::Jot)
            .key_binding(binding)
            .font(Font::with_name(self.font))
            .size(f32::from(SIZE))
            .line_height(typography::line_height(SIZE, indic))
            .max_height(130)
            .padding([4, 10])
            .style(move |theme, status| text_editor::Style {
                border: iced::border::color(colours.rule).width(1).rounded(4),
                ..draft_style(theme, status)
            })
            .highlight_with::<typography::Page>(
                typography::Look {
                    english: self.font,
                    size: SIZE,
                    indic: self.indic,
                    indic_size: indic,
                    styles: Default::default(),
                    page: self.pages,
                },
                typography::format,
            );
        let line = row![
            small(format!("Footnote {number}"), colours.accent),
            container(words).width(Fill),
            small("Enter to go back".into(), colours.soft),
        ]
        .spacing(14)
        .align_y(iced::Center);
        let bar = container(line).padding([10, 24]).width(Fill);
        let bar = bar.style(move |_| container::background(colours.bar));
        Some(bar.into())
    }
}
// Enter and Escape go back to the page, and Page Up and Page Down to other footnotes.
fn binding(key: text_editor::KeyPress) -> Option<text_editor::Binding<Msg>> {
    use keyboard::{Key, key::Named};
    let here = matches!(key.status, text_editor::Status::Focused { .. });
    let msg = match key.key {
        Key::Named(Named::Enter | Named::Escape) => Msg::JotDone,
        Key::Named(Named::PageUp) => Msg::JotTurn(true),
        Key::Named(Named::PageDown) => Msg::JotTurn(false),
        _ => return super::binding(key),
    };
    here.then_some(text_editor::Binding::Custom(msg))
}

#[cfg(test)]
#[path = "jotter_tests.rs"]
mod tests;
