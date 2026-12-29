// The box at the foot of the window where a footnote or a sticky note is written, and
// what becomes of one that leaves the page.
// Rules follow reference/neo at d01b351, app/footnotes.js (MIT, Hugh Howey).
use super::*;
use darlings::{Darling, Edit as Move};
use history::{Caret, Step};
use markup::{Chapter, DAGGER, FLAG, Mark, Passage, Place};
use stickies::Sticky;
use text_editor::{Action, Cursor, Edit, Position};

// The name of its field.
pub const BOX: &str = "jot";
// The size of its words, whatever the size of the story's.
const SIZE: u16 = 17;
// The box with these words, and the caret after them.
fn written(words: &str) -> Editor {
    let last = words.split('\n').count() - 1;
    let end = words.len() - words.rfind('\n').map_or(0, |at| at + 1);
    studio::at(Editor::new(words), last, end)
}

const WHERE: &str = "A footnote goes into the story. Click into a line of it first.";
const UNFLAGGED: &str = "A sticky note goes into the story. Click into a line of it first.";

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
    // None for a footnote, whose words are in the chapter.
    flag: Option<Flag>,
}
// A sticky note's words are in the list beside the book.
struct Flag {
    sticky: Sticky,
    // What the list holds now. None until a new one is in it.
    kept: Option<String>,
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
    // Leaves a flag at the caret, or at the end of the selection. Beside one it opens
    // that note.
    pub fn sticky(&mut self) -> Task<Msg> {
        let page = self.editor.chapter().filter(|_| self.writing());
        let Some(before) = page.filter(|_| self.book.is_some()).cloned() else {
            return self.settle();
        };
        let (a, b) = self.editor.selected();
        // Just past a flag, or past the space after it, as the box leaves the caret.
        let spaced = || {
            let text = before.text();
            let line = text.split('\n').nth(b.0)?;
            line.get(..b.1)?
                .ends_with(' ')
                .then(|| before.mark_at((b.0, b.1 - 1)))?
        };
        let beside = match before.mark_at(b) {
            Some((at, Mark::Flag(id))) => Some((at, id)),
            _ => match spaced() {
                Some((at, Mark::Flag(id))) => Some((at, id)),
                _ => None,
            },
        };
        self.refused = None;
        if a == b
            && let Some((at, id)) = beside
        {
            self.open_flag(at, &id, before, false);
            return self.settle();
        }
        let id = self.flag_id();
        let added = before
            .add_mark(b, &Mark::Flag(id.clone()))
            .and_then(|(mut next, past)| {
                let (_, past) = next.replace(past, past, " ")?;
                Ok((next, past))
            });
        let Ok((next, past)) = added else {
            self.say(UNFLAGGED.into());
            return self.settle();
        };
        let from = self.editor.cursor();
        self.editor.become_chapter(next, caret(past));
        self.open_flag(b, &id, before, true);
        if let Some(jotter) = &mut self.jotter {
            jotter.from = from;
        }
        Task::batch([self.changed(), self.settle()])
    }
    pub fn book_dir(&self) -> Option<PathBuf> {
        let open = self.book.as_ref()?;
        Some(open.dir.join(&open.folder))
    }
    // The box for the flag at this place, with the words that the list holds for it.
    fn open_flag(&mut self, at: Place, id: &str, before: Chapter, new: bool) {
        let chapter = self.on_page().unwrap_or_default().to_owned();
        let known = match self.book_dir().map(|dir| stickies::list(&dir)) {
            Some(Ok(all)) => all.into_iter().find(|sticky| sticky.id() == id),
            // A new one is kept in the box until the list can be written.
            _ if new => None,
            Some(Err(error)) => return self.say(error.to_string()),
            None => None,
        };
        // A note that the list does not hold is written when the box closes.
        let kept = known.as_ref().map(|sticky| sticky.text().to_owned());
        let sticky = known.unwrap_or_else(|| Sticky::new(id, &chapter));
        let words = sticky.text().to_owned();
        self.open_jotter(at, "", before, new);
        if let Some(jotter) = &mut self.jotter {
            jotter.page = written(&words);
            jotter.flag = Some(Flag { sticky, kept });
        }
    }
    // The caret goes past this flag, and its note opens.
    pub fn go_to_flag(&mut self, id: &str) {
        let Some(before) = self.editor.chapter().cloned() else {
            return;
        };
        let flag = |(_, mark): &(Place, Mark)| *mark == Mark::Flag(id.into());
        let Some((at, _)) = before.marks().into_iter().find(flag) else {
            return;
        };
        self.editor.move_to(caret((at.0, at.1 + FLAG.len())));
        self.open_flag(at, id, before, false);
    }
    // Opens the box again with words that were recovered.
    pub fn reopen_flag(&mut self, id: &str, words: &str) {
        let Some(before) = self.editor.chapter().cloned() else {
            return;
        };
        let flag = |(_, mark): &(Place, Mark)| *mark == Mark::Flag(id.into());
        let Some((at, _)) = before.marks().into_iter().find(flag) else {
            return;
        };
        self.open_flag(at, id, before.clone(), false);
        if self.jotter.is_none() {
            self.open_flag(at, id, before, true);
        }
        if let Some(jotter) = &mut self.jotter {
            jotter.page = written(words);
        }
    }
    // The id and words of a note that the list does not hold yet.
    pub fn unsaved_note(&self) -> Option<(String, String)> {
        let jotter = self.jotter.as_ref()?;
        let flag = jotter.flag.as_ref()?;
        let words = jotter.page.text();
        (flag.kept.as_ref() != Some(&words)).then(|| (flag.sticky.id().into(), words))
    }
    // Writes it into the list. The chapter with its flag is saved first.
    pub fn save_note(&mut self) -> Result<(), String> {
        if self.unsaved_note().is_none() {
            return Ok(());
        }
        let Some(open) = &self.book else {
            return Err("The book cannot be reached.".into());
        };
        let (dir, ready) = (open.dir.join(&open.folder), open.book.ready());
        let Some(jotter) = &mut self.jotter else {
            return Ok(());
        };
        let words = jotter.page.text();
        let Some(flag) = &mut jotter.flag else {
            return Ok(());
        };
        let sticky = flag.sticky.clone().with_text(&words);
        let edit = stickies::Edit::Put {
            at: usize::MAX,
            sticky: sticky.clone(),
        };
        ready
            .and_then(|()| stickies::change(&dir, &[edit], &mut |_| Ok(())))
            .map_err(|error| error.to_string())?;
        (flag.sticky, flag.kept) = (sticky, Some(words));
        Ok(())
    }
    pub fn write_stickies(&mut self, edits: &[stickies::Edit]) {
        let Some(dir) = self.book_dir().filter(|_| !edits.is_empty()) else {
            return;
        };
        if let Err(error) = stickies::change(&dir, edits, &mut |_| Ok(())) {
            self.refused = Some(error.to_string());
        }
    }
    fn flag_id(&self) -> String {
        let now = u128::try_from((self.moment)()).unwrap_or_default();
        chapters::id("s", now, 3)
    }
    // The flags of a passage that is about to be pasted, each with the words of its
    // note. One whose id the book already has gets an id of its own, as in NEO.
    pub fn own_flags(&self, passage: &mut Passage) -> Vec<(String, String)> {
        let flags = passage.paper().map(|paper| paper.flags());
        let flags = flags.unwrap_or_default();
        let (Some(dir), Some(open)) = (self.book_dir(), &self.book) else {
            return Vec::new();
        };
        let all = stickies::list(&dir).unwrap_or_default();
        let on_page = self.editor.chapter().map(Chapter::flags);
        let mut taken = on_page.unwrap_or_default();
        let others = open.book.entries.iter().filter(|e| e.id != open.current);
        let others: Vec<_> = others.filter_map(|e| open.book.file_of(&e.id)).collect();
        let mut arrivals = Vec::new();
        let mut from = 0;
        for id in flags {
            let mark = format!("data-sid=\"{id}\"");
            let used = taken.contains(&id) || others.iter().any(|html| html.contains(&mark));
            let note = all.iter().find(|note| note.id() == id);
            let words = note.map_or("", |note| note.text()).to_owned();
            let Some(at) = passage.html[from..].find(&mark).map(|at| from + at) else {
                continue;
            };
            let new = if used { self.flag_id() } else { id };
            let marked = format!("data-sid=\"{new}\"");
            passage.html.replace_range(at..at + mark.len(), &marked);
            from = at + marked.len();
            taken.push(new.clone());
            arrivals.push((new, words));
        }
        arrivals
    }
    // Flags that an edit took off the page take their notes along, and a flag that
    // arrived without a note of its own gets one, in the same step. The page is saved
    // first.
    pub fn follow_flags(&mut self, gone: Vec<String>, arrivals: Vec<(String, String)>) {
        if gone.is_empty() && arrivals.is_empty() {
            return;
        }
        let (Some(dir), Some(here)) = (self.book_dir(), self.on_page().map(str::to_owned)) else {
            return;
        };
        // A list that cannot be read is left as it is, and the page changes all the same.
        let Ok(all) = stickies::list(&dir) else {
            return;
        };
        let on_page = self.editor.chapter().map(Chapter::flags);
        let on_page = on_page.unwrap_or_default();
        let mut edits: Vec<_> = gone
            .iter()
            .map(|id| stickies::Edit::Drop { id: id.clone() })
            .collect();
        let new = arrivals
            .into_iter()
            .filter(|(id, _)| on_page.contains(id) && !all.iter().any(|note| note.id() == id));
        edits.extend(new.map(|(id, words)| stickies::Edit::Put {
            at: usize::MAX,
            sticky: stickies::Sticky::new(&id, &here).with_text(&words),
        }));
        if edits.is_empty() {
            return;
        }
        let Ok(back) = stickies::undo(&dir, &edits) else {
            return;
        };
        if self.modified() && !self.save_book() {
            return;
        }
        self.write_stickies(&edits);
        self.history.noted(edits, back);
        match gone.len() {
            0 => {}
            1 => self.say("Sticky note removed. Ctrl+Z brings it back.".into()),
            n => self.say(format!(
                "{n} sticky notes removed. Ctrl+Z brings them back."
            )),
        }
    }
    // A note says which chapter its flag is in. That follows the page whenever a
    // chapter is written, so it is not a step of its own.
    pub fn point_notes(&mut self, ids: &[String]) {
        let (Some(dir), Some(open)) = (self.book_dir(), &self.book) else {
            return;
        };
        // A chapter that has left the book keeps its file, which no longer says anything.
        let listed = ids.iter().filter(|id| open.book.lists(id));
        let pages = listed.filter_map(|id| {
            let chapter = open.book.file_of(id).and_then(Chapter::parse)?;
            Some((id, chapter.flags()))
        });
        let pages: Vec<_> = pages.filter(|(_, flags)| !flags.is_empty()).collect();
        if pages.is_empty() {
            return;
        }
        // A list that cannot be read or written is tried again with the next change.
        let Ok(all) = stickies::list(&dir) else {
            return;
        };
        let mut moves = Vec::new();
        for (id, flags) in pages {
            for note in all.iter().filter(|note| note.chapter() != Some(id)) {
                if flags.iter().any(|flag| flag == note.id()) {
                    let sticky = note.clone().with_chapter(id);
                    moves.push(stickies::Edit::Put {
                        at: usize::MAX,
                        sticky,
                    });
                }
            }
        }
        if !moves.is_empty() {
            let _ = stickies::change(&dir, &moves, &mut |_| Ok(()));
        }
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
            flag: None,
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
            Msg::JotDone
            | Msg::Footnote
            | Msg::Sticky
            | Msg::Key(Key::Named(Named::Escape), ..) => {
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
            // The buttons beside "Not saved". The box stays for them.
            | Msg::SaveAs
            | Msg::Retry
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
            // Sent as the window opens, over a box that was recovered.
            | Msg::Scaled(_)
            | Msg::Opened(_)
            | Msg::Chosen(_)
            | Msg::Bar(_)
            | Msg::MenuHeight(_)
            | Msg::Minimize
            | Msg::Maximize
            | Msg::Unsaid
            | Msg::Exported(..)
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
                // A note that could not be saved keeps its box. Closing the window goes
                // on, and asks as for any other unsaved words.
                if self.jotter.is_some() && !matches!(msg, Msg::Close) {
                    return Some(self.settle());
                }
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
        // A footnote is one line. A sticky note may have more.
        let one = jotter.flag.is_none();
        jotter.page.apply(match action {
            Action::Edit(Edit::Paste(words)) if one => {
                Action::Edit(Edit::Paste(one_line(&words).into()))
            }
            Action::Edit(Edit::Enter | Edit::Insert('\n' | '\t')) if one => {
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
        if jotter.flag.is_none()
            && let Some(next) = chapter.set_note(jotter.at, &jotter.page.text())
        {
            let cursor = self.editor.cursor();
            self.editor.become_chapter(next, cursor);
        }
        self.changed()
    }
    // Back to the sentence, just past the number. A footnote without words goes. All that
    // was done in the box is one step.
    fn close_jotter(&mut self) {
        if self.jotter.as_ref().is_some_and(|j| j.flag.is_some()) {
            return self.close_flag();
        }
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
    // The chapter and then the note are saved. The box stays when they cannot be. A new
    // flag and its note are one step, and an empty note keeps its flag.
    fn close_flag(&mut self) {
        if self.modified() && !self.save_book() {
            return;
        }
        let Some(jotter) = self.jotter.take() else {
            return;
        };
        let (Some(chapter), Some(flag)) = (self.editor.chapter(), jotter.flag) else {
            return;
        };
        let past = (jotter.at.0, jotter.at.1 + FLAG.len());
        let text = chapter.text();
        let line = text.split('\n').nth(past.0).unwrap_or_default();
        let space = line.get(past.1..).is_some_and(|rest| rest.starts_with(' '));
        self.editor
            .move_to(caret((past.0, past.1 + usize::from(space))));
        self.reveal = 2;
        if jotter.new {
            let id = flag.sticky.id().to_owned();
            self.note(jotter.before, jotter.from, false);
            let put = stickies::Edit::Put {
                at: usize::MAX,
                sticky: flag.sticky,
            };
            self.history
                .noted(vec![put], vec![stickies::Edit::Drop { id }]);
        }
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
        let (label, hint) = match jotter.flag {
            Some(_) => ("Sticky note".to_owned(), "What needs doing here?"),
            None => (format!("Footnote {}", self.editor.number_at(jotter.at)), ""),
        };
        let indic = u32::from(SIZE) * u32::from(self.indic_size) / u32::from(self.size.max(1));
        let indic = u16::try_from(indic).unwrap_or(SIZE);
        let words = text_editor(&jotter.page.content)
            .id(BOX)
            .placeholder(hint)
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
            small(label, colours.accent),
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
        Key::Named(Named::Enter) if key.modifiers.shift() => {
            return here.then_some(text_editor::Binding::Enter);
        }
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
