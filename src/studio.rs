// Writing in an imported book: one chapter on the page, and the list beside it.
use super::*;
use chapters::{Book, Entry, Reason, Saved};
use iced::widget::{column, mouse_area, scrollable, text::Wrapping, text_input};
use markup::Chapter;
use progress::{Change, Unit};
use std::collections::BTreeMap;

const ROW: f32 = 52.;
const GAP: f32 = 16.;
pub const LIST: f32 = 236.;

pub struct OpenBook {
    pub owner: BookId,
    pub dir: PathBuf,
    pub folder: String,
    pub book: Book,
    // The chapter on the page. Empty in a book without chapters.
    pub current: String,
    // What the chapter's file holds, as far as this window knows.
    saved: String,
    // Why the page cannot be written, as the status shows it.
    pub why: Option<String>,
    // Other chapters opened since the book was, with their undo history.
    pub visited: BTreeMap<String, Editor>,
    // The words of each writing day.
    pub tally: Tally,
    // The day that a snapshot shows the beginning of.
    pub morning: Option<i64>,
    // A goal for this book that could not be saved.
    pub unsaved_goal: Option<u64>,
}
impl OpenBook {
    pub fn goal(&self) -> u64 {
        self.unsaved_goal.unwrap_or(self.book.goal())
    }
    // A chapter whose last change is not in its file yet.
    pub fn show_unsaved(&mut self, id: &str, saved: String) {
        self.current = id.into();
        self.saved = saved;
        self.why = None;
    }
    // A lone chapter goes by the name of its book.
    pub fn label(&self, entry: &Entry) -> String {
        if self.book.lone() == Some(&entry.id) {
            self.book.title.clone()
        } else {
            entry.label()
        }
    }
    pub fn why(&self) -> Option<&str> {
        self.why.as_deref()
    }
    pub fn spot(&self, line: usize, column: usize) -> Spot {
        Spot::Chapter {
            copy: self.dir.clone(),
            folder: self.folder.clone(),
            id: self.current.clone(),
            line,
            column,
        }
    }
}
// Where a recovered chapter belongs while its book cannot be found.
pub struct Lost {
    dir: PathBuf,
    folder: String,
    id: String,
    before: String,
    // Set when it is a page of notes and no chapter.
    page: Option<notes::Page>,
}
impl Lost {
    pub fn notes(dir: PathBuf, folder: String, page: notes::Page, before: String) -> Self {
        Self {
            dir,
            folder,
            id: page.file(),
            before,
            page: Some(page),
        }
    }
    pub fn id(&self) -> &str {
        &self.id
    }
}

impl App {
    pub fn writing(&self) -> bool {
        self.front.is_none() && self.book.as_ref().is_none_or(|open| open.why.is_none())
    }
    // The story's words, counted live for the chapter on the page.
    pub fn words(&self) -> usize {
        let Some(open) = &self.book else {
            return self.editor.words;
        };
        let current = open.book.entries.iter().find(|e| e.id == open.current);
        match current.filter(|e| e.story) {
            Some(entry) => open.book.words() - entry.words + self.editor.words,
            None => open.book.words(),
        }
    }
    // The same in any unit, counted now.
    pub fn words_in(&self, unit: Unit) -> usize {
        let Some(open) = &self.book else {
            return self.editor.count(unit);
        };
        let current = open.book.entries.iter().find(|e| e.id == open.current);
        let page = current.filter(|e| e.story);
        let page = page.map_or(0, |_| self.editor.count(unit));
        open.book.count_without(&open.current, unit) + page
    }
    // A book, counted as the writer wants.
    pub fn open_folder(&self, dir: &Path, folder: &str) -> io::Result<Book> {
        let mut book = Book::open(dir, folder)?;
        let own = self.own_home.as_ref().map(|home| home.join(own::FOLDER));
        if own.is_some_and(|own| own == dir) {
            book = book.own();
        }
        book.set_unit(self.unit);
        Ok(book)
    }
    // A page without a word that belongs to no book and no file.
    pub fn is_blank(&self) -> bool {
        self.book.is_none() && self.doc.path.is_none() && self.editor.text().trim_start().is_empty()
    }
    pub fn modified(&self) -> bool {
        let html = self.editor.chapter().map(Chapter::html);
        match (&self.book, html) {
            _ if self.unsaved_note().is_some() => true,
            _ if self.lost.is_some() => !self.is_blank(),
            (Some(open), Some(html)) => html != open.saved,
            (Some(_), None) => false,
            (None, _) => self.editor.text() != self.doc.text && !self.is_blank(),
        }
    }
    // Everything needed to bring back what is on the page, and a sticky note whose words
    // are not in its list yet.
    pub fn draft(&self) -> Draft {
        let page = self.page_draft();
        match self.unsaved_note() {
            Some((id, words)) => Draft::Flag {
                page: Box::new(page),
                id,
                words,
            },
            None => page,
        }
    }
    fn page_draft(&self) -> Draft {
        let place = self.editor.cursor().position;
        let (line, column) = (place.line, place.column);
        let chapter = self.editor.chapter().map(Chapter::html);
        if let (None, Some(lost), Some(html)) = (&self.book, &self.lost, &chapter)
            && let Some(page) = &lost.page
        {
            return Draft::Notes {
                copy: lost.dir.clone(),
                folder: lost.folder.clone(),
                page: page.clone(),
                before: lost.before.clone(),
                html: html.clone(),
                line,
                column,
            };
        }
        let origin = match (&self.book, &self.lost) {
            (Some(open), _) => Some((&open.dir, &open.folder, &open.current, &open.saved)),
            (None, Some(lost)) => Some((&lost.dir, &lost.folder, &lost.id, &lost.before)),
            _ => None,
        };
        let (Some((copy, folder, id, before)), Some(html)) = (origin, chapter) else {
            return Draft::Text {
                text: self.editor.text(),
                line,
                column,
            };
        };
        Draft::Chapter {
            copy: copy.clone(),
            folder: folder.clone(),
            id: id.clone(),
            before: before.clone(),
            html,
            line,
            column,
        }
    }
    // Puts other text on the page, drawn from its first line.
    pub fn turn(&mut self, mut editor: Editor) -> Editor {
        editor.set_unit(self.unit);
        self.pages += 1;
        self.jotter = None;
        self.front = None;
        self.refused = None;
        self.run = 0;
        self.adding = None;
        self.drag = None;
        self.failed = None;
        self.reveal = 2;
        let old = std::mem::replace(&mut self.editor, editor);
        self.number_page();
        old
    }
    // Footnotes are one series through the book, so those of the page follow from the
    // chapters before it.
    pub fn number_page(&mut self) {
        let open = self.book.as_ref();
        let before = open.map_or(0, |open| open.book.footnotes_before(&open.current));
        self.editor.number(before);
    }
    // Recovery first, then the chapter itself.
    pub fn save_book(&mut self) -> bool {
        if let Some(store) = &self.store {
            // A failed recovery copy must not stop the chapter from being saved.
            let _ = store.write(&self.draft());
        }
        self.save_chapter()
    }
    pub fn save_chapter(&mut self) -> bool {
        // A recovered draft is counted here at the latest.
        self.count(Change::Typed);
        let html = self.editor.chapter().map(Chapter::html);
        let (Some(open), Some(html)) = (&self.book, html) else {
            return false;
        };
        if !open.book.holds(&open.current, &html) {
            self.keep_morning();
        }
        let Some(open) = &mut self.book else {
            return false;
        };
        match open.book.save(&open.current, &html) {
            Ok(saved) => {
                open.saved = html;
                let page = open.current.clone();
                self.point_notes(&[page]);
                // The recovery copy stays until the note is in its list too.
                if let Err(why) = self.save_note() {
                    self.failed = Some(why);
                    self.dirty = true;
                    return false;
                }
                self.dirty = false;
                self.failed = None;
                self.clear_checkpoint();
                if matches!(saved, Saved::KeptBoth { .. }) {
                    self.notice = Some("Saved · Both versions kept");
                }
                self.count(Change::Elsewhere);
                self.keep_days();
                true
            }
            Err(error) => {
                self.failed = Some(error.to_string());
                false
            }
        }
    }
    pub fn read_copied(&mut self, owner: BookId, dir: &Path, folder: &str) -> io::Result<()> {
        let book = self.open_folder(dir, folder)?;
        self.leave_sprint();
        // Coming back to the same book keeps its place and its undo history.
        let same = |open: &OpenBook| open.owner == owner && open.folder == folder;
        let before = self.book.take().filter(same);
        let history = std::mem::take(&mut self.history);
        let fits = |o: &OpenBook| book.is_still(&o.book, history.chapters());
        let history = before.as_ref().is_some_and(fits).then_some(history);
        let mut unsaved_goal = None;
        let (mut visited, mut place, mut tally) = (BTreeMap::new(), None, Tally::of(&book));
        if let Some(mut open) = before {
            visited = std::mem::take(&mut open.visited);
            tally = std::mem::take(&mut open.tally).reopened(&book);
            unsaved_goal = open.unsaved_goal;
            if open.why.is_none() {
                visited.insert(open.current.clone(), std::mem::take(&mut self.editor));
            }
            let known = book.entries.iter().any(|e| e.id == open.current);
            place = known.then_some((open.current, 0, 0));
        }
        // A book opened for the first time since the start returns to its own place.
        let kept = match self.stored(|spot| {
            matches!(spot, Spot::Chapter { copy, folder: f, .. } if copy == dir && f == folder)
        }) {
            Some(Spot::Chapter {
                id, line, column, ..
            }) if place.is_none() && book.entries.iter().any(|e| e.id == id) => {
                Some((id, line, column))
            }
            _ => None,
        };
        let place = place.or_else(|| kept.as_ref().map(|(id, ..)| (id.clone(), 0, 0)));
        let place = place.or_else(|| book.start());
        self.show(Document::default());
        self.history = history.unwrap_or_default();
        self.book = Some(OpenBook {
            owner,
            dir: dir.to_owned(),
            folder: folder.to_owned(),
            book,
            current: String::new(),
            saved: String::new(),
            why: Some("Reading only · This book has no chapters yet.".into()),
            visited,
            tally,
            morning: None,
            unsaved_goal,
        });
        if let Some((id, paragraph, offset)) = place {
            self.load(&id, (paragraph, offset));
        }
        if let Some((_, line, column)) = kept {
            self.move_caret(line, column);
        }
        if self.goals_failed.is_some() {
            self.save_goals();
        }
        // A new book opens on its title page.
        if self.book.as_ref().is_some_and(|o| o.current.is_empty()) && self.may_front() {
            self.show_front();
        }
        Ok(())
    }
    pub fn visit_boundary(&mut self, id: &str, end: bool) {
        if self.on_page() != Some(id) || self.front.is_some() {
            self.open_chapter(id);
        }
        // A failed save must leave the caret and selection exactly where they were.
        if self.on_page() == Some(id) && self.front.is_none() {
            self.move_caret(if end { usize::MAX } else { 0 }, 0);
            self.reveal = 2;
            self.remember();
        }
    }

    pub fn adjacent_chapter(&mut self, forward: bool) {
        let Some(open) = &self.book else { return };
        let entries = &open.book.entries;
        let Some(i) = entries.iter().position(|e| e.id == open.current) else {
            return;
        };
        let next = if forward {
            entries.get(i + 1)
        } else {
            i.checked_sub(1).and_then(|n| entries.get(n))
        };
        if let Some(entry) = next {
            self.visit_boundary(&entry.id.clone(), !forward);
        } else if !forward {
            self.enter_title_from_below();
        }
    }

    // The chapter on the page is saved before another one takes its place.
    pub fn open_chapter(&mut self, id: &str) {
        if self.dirty && !self.save_book() {
            return;
        }
        self.front = None;
        if let Some(open) = &mut self.book
            && open.current != id
        {
            if open.why.is_none() {
                let editor = std::mem::take(&mut self.editor);
                open.visited.insert(open.current.clone(), editor);
            }
            self.load(id, (0, 0));
        }
    }
    // Reads a chapter. Undo ends when another program changed it.
    pub fn fetch(&mut self, id: &str) -> Result<Chapter, (Reason, String)> {
        let Some(open) = &mut self.book else {
            return Err((Reason::Unreadable, String::new()));
        };
        let known = open.book.file_of(id).map(str::to_owned);
        let chapter = open.book.chapter(id);
        if known.is_some_and(|known| !open.book.holds(id, &known)) {
            self.history.clear();
        }
        chapter
    }
    pub fn load(&mut self, id: &str, place: (usize, usize)) {
        let chapter = self.fetch(id);
        let Some(open) = &mut self.book else {
            return;
        };
        open.current = id.into();
        let known = open.visited.remove(id);
        let editor = match chapter {
            Ok(chapter) => {
                open.why = None;
                open.saved = chapter.html();
                let html = |e: &Editor| e.chapter().map(Chapter::html);
                let same = known.filter(|e| html(e).as_ref() == Some(&open.saved));
                same.unwrap_or_else(|| {
                    let (line, column) = chapter.place(place.0, place.1);
                    at(Editor::styled(chapter), line, column)
                })
            }
            Err((reason, text)) => {
                open.saved.clear();
                open.why = Some(match reason {
                    Reason::Contents => "Built from your chapters".into(),
                    _ => format!("Reading only · {reason}"),
                });
                Editor::new(&text)
            }
        };
        self.turn(editor);
        self.dirty = false;
        self.count(Change::Elsewhere);
    }
    // Puts an unsaved chapter back on the page. False when its book already has it.
    pub fn recover(&mut self, draft: Draft) -> bool {
        if let Draft::Flag { page, id, words } = draft {
            self.recover(*page);
            self.reopen_flag(&id, &words);
            return true;
        }
        if matches!(draft, Draft::Notes { .. }) {
            return self.recover_notes(draft);
        }
        let Draft::Chapter {
            copy: dir,
            folder,
            id,
            before,
            html,
            line,
            column,
        } = draft
        else {
            if let Draft::Text { text, line, column } = draft {
                self.turn(at(Editor::new(&text), line, column));
            }
            return true;
        };
        let owner = self.library.copies().find(|(_, known)| *known == dir);
        let owner = owner.map(|(owner, _)| owner);
        let book = self.open_folder(&dir, &folder).ok();
        let found = owner
            .zip(book)
            .filter(|(_, book)| book.entries.iter().any(|e| e.id == id))
            .map(|(owner, mut book)| (owner, book.chapter(&id), book));
        let mut unsaved = true;
        match found {
            // A file that cannot be read now may come back, and saving says why it did not.
            Some((owner, Ok(_) | Err((Reason::Unreadable, _)), mut book)) => {
                unsaved = !book.holds(&id, &html);
                let saved = if unsaved { before } else { html.clone() };
                book.expect(&id, &saved);
                self.lost = None;
                let tally = Tally::of(&book);
                self.book = Some(OpenBook {
                    owner,
                    dir,
                    folder,
                    book,
                    current: id,
                    saved,
                    why: None,
                    visited: BTreeMap::new(),
                    // The words that were not saved are still to be counted.
                    tally,
                    morning: None,
                    unsaved_goal: None,
                });
            }
            _ => {
                self.lost = Some(Lost {
                    dir,
                    folder,
                    id,
                    before,
                    page: None,
                });
            }
        }
        let shown = self.editor.chapter().map(Chapter::html);
        if shown.as_ref() != Some(&html)
            && let Some(chapter) = Chapter::parse(&html)
        {
            self.turn(at(Editor::styled(chapter), line, column));
        }
        unsaved
    }
    // Looks again for the book of a recovered chapter.
    pub fn find_lost(&mut self) {
        let draft = self.draft();
        self.dirty = self.recover(draft);
        self.count(Change::Typed);
        if !self.dirty && !self.notes_unsaved() {
            self.clear_checkpoint();
        }
    }

    // The heading of the chapter on the page: its name, then its title.
    pub fn heading(&self) -> Option<Element<'_, Msg>> {
        let colours = self.paint();
        let open = self.book.as_ref()?;
        let entry = open.book.entries.iter().find(|e| e.id == open.current)?;
        if open.book.lone() == Some(&entry.id) {
            return None;
        }
        let font = |title: &str| {
            Font::with_name(if is_indic(title) {
                self.indic
            } else {
                self.font
            })
        };
        let may_title = self.may_title();
        let title: Option<Element<'_, Msg>> = if may_title {
            let now = self.naming.as_ref().map(|naming| naming.text.clone());
            let now = now.unwrap_or_else(|| self.title_now());
            let focused = matches!(self.focused_control(), Some(Msg::TitleEdit));
            let field = text_input("Title", &now)
                .id("title")
                .on_input(Msg::Title)
                .on_submit(Msg::TitleDone)
                .font(font(&now))
                .size(27)
                .padding([2, 4])
                .style(move |_, status| text_input::Style {
                    background: Color::TRANSPARENT.into(),
                    border: iced::border::color(match status {
                        _ if focused => colours.ink,
                        text_input::Status::Focused { .. } => colours.faint,
                        _ => Color::TRANSPARENT,
                    })
                    .width(if focused { 2 } else { 1 })
                    .rounded(4),
                    icon: colours.soft,
                    placeholder: colours.faint,
                    value: colours.ink,
                    selection: colours.selection,
                });
            Some(field.into())
        } else {
            let title = (!entry.title.is_empty()).then_some(&entry.title);
            title.map(|title| {
                text(title)
                    .font(font(title))
                    .size(27)
                    .color(colours.ink)
                    .into()
            })
        };
        // An unnumbered chapter goes by its title, which is in the field.
        let name = if may_title && entry.kind.is_empty() {
            "Unnumbered Chapter"
        } else {
            &entry.name
        };
        let name = text(name)
            .font(label_font(name))
            .size(14)
            .color(colours.accent);
        let name = container(name).padding([0, if may_title { 4 } else { 0 }]);
        let heading = column![name, title].spacing(6);
        let heading = container(heading).padding(iced::padding::bottom(22));
        Some(heading.into())
    }
    // What the keyboard focus is on, unless a question is in front of it.
    fn focused_control(&self) -> Option<Msg> {
        let focus = self.focus.filter(|_| self.ask.is_none())?;
        self.controls().into_iter().nth(focus).map(|(_, msg)| msg)
    }
    // The list shows while it is kept open, while the pointer or the keyboard
    // is in it, and while something in it is being dragged or added.
    pub fn list_shown(&self) -> bool {
        self.book.is_some()
            && (self.prefs.pinned
                || self.peek
                || self.drag.is_some()
                || self.adding.is_some()
                || self
                    .focused_control()
                    .is_some_and(|msg| shelf::in_list(&msg)))
    }
    pub fn chapter_list(&self) -> Option<Element<'_, Msg>> {
        let colours = self.paint();
        let open = self.book.as_ref()?;
        let list = if self.adding.is_some() {
            self.kind_list()
        } else {
            let edge = |edge| {
                move |zone: Element<'static, Msg>| {
                    mouse_area(zone)
                        .on_enter(Msg::Edge(edge))
                        .on_exit(Msg::Edge(0))
                }
            };
            let pinned = self.prefs.pinned;
            let focused = matches!(self.focused_control(), Some(Msg::KeepChapters));
            let keep = if pinned { "• Keep open" } else { "Keep open" };
            let keep = button(text(keep).size(13).color(colours.soft))
                .padding([4, 8])
                .on_press(Msg::KeepChapters)
                .style(move |theme, status| {
                    let mut style = button::text(theme, status);
                    if focused {
                        style.border = iced::border::color(colours.ink).width(2).rounded(4);
                    }
                    style
                });
            let head = row![
                text("Chapters").size(13).color(colours.soft),
                space().width(Fill),
                keep
            ]
            .align_y(iced::Center);
            let head = container(head).padding([8, 14]);
            column![
                edge(-1)(head.width(Fill).into()),
                scrollable(self.rows(open)).id("chapters").height(Fill),
                edge(1)(space().width(Fill).height(18).into())
            ]
        };
        Some(
            container(list)
                .width(LIST)
                .height(Fill)
                .style(move |_| container::background(colours.list))
                .into(),
        )
    }
    fn rows<'a>(&'a self, open: &'a OpenBook) -> Element<'a, Msg> {
        let colours = self.paint();
        let focus = self.focused_control();
        let in_list = focus.as_ref().is_some_and(shelf::in_list);
        let may_change = self.may_arrange();
        let drag = self.drag.as_ref().filter(|drag| drag.moving);
        let mut in_part = false;
        let mut all: Vec<Element<'a, Msg>> = Vec::new();
        if may_change {
            all.push(self.front_row(open, focus.as_ref()));
            all.push(self.gap(None, focus.as_ref()));
        }
        let mut above: Option<&String> = None;
        for entry in &open.book.entries {
            let now = entry.id == open.current && self.front.is_none();
            let focused = matches!(&focus, Some(Msg::OpenChapter(id)) if *id == entry.id);
            let part = !entry.story && entry.name.starts_with("Part ");
            let back = ["Epilogue", "Acknowledgments", "About the Author"];
            in_part = part || in_part && !back.contains(&&entry.name[..]);
            let held = drag.is_some_and(|drag| drag.id == entry.id);
            let line = |words: String, size: f32, color| {
                let font = label_font(&words);
                let words = text(words).font(font).size(size).color(color);
                container(words.wrapping(Wrapping::None))
                    .width(Fill)
                    .clip(true)
            };
            let strong = match () {
                () if held => colours.faint,
                () if now => colours.accent,
                () => colours.ink,
            };
            let label = column![
                line(
                    match entry.flagged {
                        true => format!("{} ⚑", open.label(entry)),
                        false => open.label(entry),
                    },
                    15.,
                    strong
                ),
                line(
                    entry.preview().into(),
                    13.,
                    if held { colours.faint } else { colours.soft }
                )
            ]
            .spacing(2);
            let row = button(label)
                .width(Fill)
                .height(ROW)
                .padding([7, 10])
                .on_press(Msg::OpenChapter(entry.id.clone()))
                .style(move |_, status| button::Style {
                    background: (now || status == button::Status::Hovered)
                        .then(|| colours.now.into()),
                    border: iced::border::color(if focused {
                        colours.ink
                    } else {
                        Color::TRANSPARENT
                    })
                    .width(2)
                    .rounded(4),
                    ..Default::default()
                });
            let indent = if in_part && !part { 14. } else { 0. };
            let row = container(row).padding(iced::padding::left(indent));
            // Keeps the focused entry in view, or else the chapter on the page.
            let row = if focused || now && !in_list {
                row.id("focus")
            } else {
                row
            };
            let (before, id) = (above.cloned(), entry.id.clone());
            let mut area = mouse_area(row)
                .on_enter(Msg::Over(id.clone(), before.clone()))
                .on_exit(Msg::Out(id.clone()));
            if drag.is_some() {
                area = area.on_move(move |at| {
                    let after = if at.y > ROW / 2. {
                        Some(id.clone())
                    } else {
                        before.clone()
                    };
                    Msg::Over(id.clone(), after)
                });
            }
            all.push(area.into());
            if may_change {
                all.push(self.gap(Some(entry), focus.as_ref()));
            }
            above = Some(&entry.id);
        }
        let spacing = if may_change { 0 } else { 2 };
        column(all).spacing(spacing).padding([4, 12]).into()
    }
    // The title page, which always comes first.
    fn front_row<'a>(&self, open: &OpenBook, focus: Option<&Msg>) -> Element<'a, Msg> {
        let colours = self.paint();
        let now = self.front.is_some();
        let focused = matches!(focus, Some(Msg::TitlePage));
        let label =
            text("Title page")
                .size(15)
                .color(if now { colours.accent } else { colours.ink });
        let name = open.book.title.clone();
        let name = text(name.clone())
            .font(label_font(&name))
            .size(13)
            .color(colours.soft)
            .wrapping(Wrapping::None);
        let row = button(column![label, container(name).width(Fill).clip(true)].spacing(2))
            .width(Fill)
            .height(ROW)
            .padding([7, 10])
            .on_press(Msg::TitlePage)
            .style(move |_, status| button::Style {
                background: (now || status == button::Status::Hovered).then(|| colours.now.into()),
                border: iced::border::color(if focused {
                    colours.ink
                } else {
                    Color::TRANSPARENT
                })
                .width(2)
                .rounded(4),
                ..Default::default()
            });
        let row = container(row);
        if focused || now && !focus.is_some_and(shelf::in_list) {
            row.id("focus").into()
        } else {
            row.into()
        }
    }
    // The space after an entry, or before the first: a faint +, or the line that
    // shows where a dragged entry goes.
    fn gap(&self, entry: Option<&Entry>, focus: Option<&Msg>) -> Element<'_, Msg> {
        let colours = self.paint();
        let after = entry.map(|entry| entry.id.clone());
        let focused = matches!(focus, Some(Msg::AddAt(known)) if *known == after);
        let drag = self.drag.as_ref().filter(|drag| drag.moving);
        let spot = drag.and_then(|drag| drag.spot.as_ref());
        let row = format!("+{}", after.as_deref().unwrap_or_default());
        let inside: Element<'_, Msg> = if spot.is_some_and(|(_, known)| *known == after) {
            let line = space().width(Fill).height(3);
            let line = container(line).style(move |_| container::background(colours.accent));
            container(line).center_y(GAP).into()
        } else if drag.is_some() {
            space().width(Fill).height(GAP).into()
        } else {
            let plus = text("+").size(14).line_height(1.).width(Fill).center();
            button(plus)
                .width(Fill)
                .height(GAP)
                .padding(0)
                .on_press(Msg::AddAt(after.clone()))
                .style(move |_, status| {
                    let hovered = status == button::Status::Hovered;
                    button::Style {
                        background: hovered.then(|| colours.now.into()),
                        text_color: if hovered || focused {
                            colours.ink
                        } else {
                            colours.faint
                        },
                        border: iced::border::color(if focused {
                            colours.ink
                        } else {
                            Color::TRANSPARENT
                        })
                        .width(2)
                        .rounded(4),
                        ..Default::default()
                    }
                })
                .into()
        };
        let area = mouse_area(inside)
            .on_enter(Msg::Over(row.clone(), after))
            .on_exit(Msg::Out(row));
        if focused {
            container(area).id("focus").into()
        } else {
            area.into()
        }
    }
    // The eleven kinds, in place of the chapters while one is being added.
    fn kind_list(&self) -> iced::widget::Column<'_, Msg> {
        let colours = self.paint();
        let focus = self.focused_control();
        let choices = self.controls();
        let place = self.adding.as_ref().and_then(Option::as_ref);
        let place = self.place_name(place.map(|id| &id[..]));
        let row = |label: &'static str, msg: Option<Msg>, focused: bool| {
            let color = if msg.is_some() {
                colours.ink
            } else {
                colours.faint
            };
            let row = button(text(label).size(15).color(color))
                .width(Fill)
                .padding([5, 10])
                .on_press_maybe(msg)
                .style(move |_, status| button::Style {
                    background: (status == button::Status::Hovered).then(|| colours.now.into()),
                    border: iced::border::color(if focused {
                        colours.ink
                    } else {
                        Color::TRANSPARENT
                    })
                    .width(2)
                    .rounded(4),
                    ..Default::default()
                });
            let row = container(row);
            Element::from(if focused { row.id("focus") } else { row })
        };
        let kinds = neo::KINDS.into_iter().map(|(kind, name)| {
            let own = |msg: &Msg| matches!(msg, Msg::Add(known) if *known == kind);
            let msg = choices.iter().map(|(_, msg)| msg).find(|msg| own(msg));
            row(name, msg.cloned(), focus.as_ref().is_some_and(own))
        });
        let cancel = matches!(focus, Some(Msg::AddCancel));
        let rows = column(kinds)
            .push(row("Cancel", Some(Msg::AddCancel), cancel))
            .padding([0, 12]);
        let font = label_font(&place);
        let head = text(place).font(font).size(13).color(colours.soft);
        column![
            container(head).padding([12, 22]),
            scrollable(rows).id("chapters").height(Fill)
        ]
    }
    // What the + at this place is called.
    pub fn place_name(&self, after: Option<&str>) -> String {
        let open = self.book.as_ref();
        let name = open.and_then(|open| {
            let mut all = open.book.entries.iter();
            all.find(|e| Some(&e.id[..]) == after)
                .map(|entry| open.label(entry))
        });
        name.map_or("Add at the start".into(), |name| {
            format!("Add after {name}")
        })
    }
}
pub fn at(mut editor: Editor, line: usize, column: usize) -> Editor {
    let mut cursor = editor.cursor();
    cursor.position = text_editor::Position { line, column };
    editor.move_to(cursor);
    editor
}
pub fn is_indic(words: &str) -> bool {
    words.chars().any(typography::is_indic)
}
pub fn label_font(words: &str) -> Font {
    if is_indic(words) {
        Font::with_name("Nirmala UI")
    } else {
        Font::DEFAULT
    }
}
// The name of a chapter with its title, as the list shows it.
pub fn label(name: &str, title: &str) -> String {
    match (name.strip_prefix("Chapter "), title) {
        (_, "") => name.to_owned(),
        (Some(number), title) => format!("{number} · {title}"),
        (None, title) => format!("{name}: {title}"),
    }
}
impl Entry {
    pub fn label(&self) -> String {
        label(&self.name, &self.title)
    }
    pub fn preview(&self) -> &str {
        match &self.opening[..] {
            _ if self.name == "Contents" && !self.story => "Built from your chapters",
            "" => "Empty",
            opening => opening,
        }
    }
}

#[cfg(test)]
#[path = "studio_tests.rs"]
pub mod tests;
