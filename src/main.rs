#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod arrange;
mod aside;
mod carried;
mod carry;
mod chapters;
mod chart;
mod clock;
mod covers;
mod darlings;
mod darlings_page;
mod darlings_view;
mod pictures;
use clock::Now;
mod dialog;
mod document;
mod editor;
mod epub;
mod export;
mod history;
mod icon;
mod import;
mod jotter;
mod library;
mod manuscript;
mod marks;
mod markup;
mod menu;
mod menu_bar;
mod native_menu;
mod neo;
mod notes;
mod notes_page;
mod notes_view;
mod options;
mod outline;
mod outline_view;
mod own;
mod progress;
mod recovery;
mod removal;
mod restore;
mod session;
mod shelf;
mod shelves;
mod sidecar;
mod snapshots;
mod sprint;
mod stickies;
mod stickies_page;
mod studio;
mod theme;
mod today;
use theme::palette;
use today::Tally;
mod typography;
use arrange::{Drag, Naming};
use document::Document;
mod front;
mod goals;
mod setup;
mod setup_view;
mod versions;
mod versions_view;
mod word;
mod zip;
use editor::Editor;
use front::Front;
use history::History;
use iced::widget::{
    button, column, container, mouse_area, opaque, operation, row, space, stack, text, text_editor,
};
use iced::{Background, Color, Element, Fill, Font, Task, Theme, color, keyboard, window};
use library::{BookId, Library};
use markup::Style;
use recovery::{Draft, Recovery};
use rfd::{MessageButtons, MessageDialogResult};
use session::Spot;
use shelf::{Ask, Screen};
use std::{
    io,
    path::{Path, PathBuf},
    sync::{Arc, atomic::AtomicBool},
    time::{Duration, Instant},
};
use studio::{Lost, OpenBook};
use typography::{ENGLISH, INDIC};

// Shown when an edit touches something that NeoFlash cannot write back.
// The strip at the left edge that opens the chapter list under the pointer.
const EDGE: f32 = 10.;
const FIXED: &str = "This part cannot be changed yet";
fn draft_style(theme: &Theme, _: text_editor::Status) -> text_editor::Style {
    let colours = palette(*theme != Theme::Light);
    text_editor::Style {
        background: colours.page.into(),
        border: Default::default(),
        placeholder: colours.faint,
        value: colours.ink,
        selection: colours.selection,
    }
}
fn main() -> iced::Result {
    application().run()
}

fn application() -> iced::Application<impl iced::Program<State = App, Message = Msg, Theme = Theme>>
{
    iced::application(App::boot, App::update, App::view)
        .title("NeoFlash  /  Writing studio")
        .font(typography::RACHANA)
        .theme(App::theme)
        .window(window::Settings {
            size: iced::Size::new(1050., 780.),
            min_size: Some(iced::Size::new(780., 480.)),
            exit_on_close_request: false,
            icon: icon::pixels(),
            ..Default::default()
        })
        .centered()
        .subscription(|app: &App| {
            let blur = iced::event::listen_with(|event, _, _| match event {
                iced::Event::Window(window::Event::Rescaled(scale)) => Some(Msg::Scaled(scale)),
                iced::Event::Window(window::Event::Unfocused) => Some(Msg::Unfocused),
                iced::Event::Window(window::Event::Focused) => Some(Msg::Refocused),
                _ => None,
            });
            let closing = window::close_requests().map(|_| Msg::Close);
            let opened = window::open_events().map(Msg::Opened);
            let menu = iced::Subscription::run(native_menu::chosen).map(Msg::Chosen);
            iced::Subscription::batch([closing, blur, opened, menu, app.keys()])
        })
}

#[derive(Clone, Debug)]
enum Msg {
    NewCover,
    // A cover's picture is ready: its seed, the scale it was painted for.
    Painted(String, f32, Vec<u8>),
    Scaled(f32),
    Wake,
    New,
    Open,
    Save,
    SaveAs,
    Close,
    Undo,
    Redo,
    Style(Style),
    Edit(text_editor::Action),
    EditCarried(text_editor::Action, carried::Transfer),
    Font(&'static str),
    Size(u16),
    IndicSize(u16),
    Indic(&'static str),
    Typography,
    Shelf,
    OpenBook(BookId),
    Locate(BookId),
    Leave,
    DiscardRecovered,
    Remove(BookId),
    Import,
    ImportPlace,
    ImportStart,
    ImportCancel,
    Imported(Result<(), String>),
    Export(export::Kind),
    Exported(Result<PathBuf, String>),
    OpenCopied(BookId, String),
    ShelfName(String),
    // Making and arranging shelves.
    NewShelf,
    ShelfNameDone,
    RenameShelf(String),
    MoveShelf(String, bool),
    DeleteShelf(String),
    DeleteShelfSure,
    // What can be done with a book on the Bookshelf.
    Actions(shelves::Item),
    // Dragging covers and shelves. The press, the movement and the release are
    // the chapter list's.
    ShelfPoint(shelf::Dragged, bool),
    ShelfOver(usize, bool),
    MoveList,
    // A book's Cover… list and what it offers.
    CoverList,
    SetArt,
    ShowArt,
    RemoveArt,
    RemoveArtSure,
    MoveTo(String),
    OpenChapter(String),
    BookEdge(bool),
    Retry,
    Stay,
    Released,
    EnterReleased,
    // Adding an entry after another one, or first.
    AddAt(Option<String>),
    Add(&'static str),
    AddCancel,
    RemoveEntry(String),
    RemoveSure,
    // The pointer on a row of the chapter list, and where a drop there goes.
    Over(String, Option<String>),
    Out(String),
    Pressed,
    Drag(iced::Point),
    Edge(i8),
    Frame,
    Drop,
    TitleEdit,
    Title(String),
    TitleDone,
    // The keyboard is still putting a word together.
    Composing(bool),
    // The window is there to hold the menu bar.
    Opened(window::Id),
    // A command chosen from the menu bar.
    Chosen(String),
    // Opens a menu that NeoFlash draws, or closes it.
    Bar(Option<menu::Menu>),
    Cut,
    Copy,
    Paste,
    PastePlain,
    Pasted(Option<String>),
    PlainText(Option<String>),
    SelectAll,
    Minimize,
    Maximize,
    Shortcuts,
    About,
    // The title page, and Enter on it, which goes to the story.
    TitlePage,
    Story,
    // What is typed in a field that is not on the page.
    Typed(usize, String),
    // The first-run setup.
    SetupStyle(bool),
    SetupNext,
    SetupBack,
    SetupSkip,
    SetupDone,
    Options,
    Goals,
    // Moves the hour that ends a day, later or earlier.
    DayEnds(bool),
    SprintStart,
    SprintEnd,
    // The quiet message has been up long enough.
    Unsaid,
    // A day of the chart, from 0 to 29, which is today.
    ChartDay(usize),
    GoalTable,
    // Whether new books open to the outline.
    WritingStyle(bool),
    // Whether each chapter has a notes page.
    NotesPages(bool),
    // Whether new footnotes can be made.
    Footnotes(bool),
    // Adds a footnote here, or opens the one beside the caret.
    Footnote,
    // The same for a sticky note.
    Sticky,
    // In the box of a footnote: an edit, the way back to the page, and the way to the
    // footnote before or after it.
    Jot(text_editor::Action),
    JotDone,
    JotTurn(bool),
    // What to count from now on, and the answer that it is sure.
    Count(progress::Unit),
    CountSure,
    Outline(outline::Act),
    // Earlier versions of the book.
    Versions(versions::Act),
    // Passages set aside in Darlings.
    Darling(darlings::Act),
    // The list of sticky notes.
    Stickies(stickies_page::Act),
    // The notes beside the story.
    Notes(notes_page::Act),
    // Paper or Night.
    Night(bool),
    // Shows the chapter list and goes to it.
    Chapters,
    // Keeps the list beside the page, or lets it close.
    KeepChapters,
    // The pointer reached the left edge, or left the list.
    Peek(bool),
    // The pointer moved while the controls were hidden.
    Stir(iced::Point),
    // How tall Windows draws the menu bar.
    MenuHeight(f32),
    // A page is being drawn that has not yet been scrolled to its caret.
    Reveal,
    // Another window has the keyboard now.
    Unfocused,
    // This window has the keyboard again.
    Refocused,
    Key(keyboard::Key, keyboard::Modifiers, bool),
    // A key that nothing in the window took. The title above the page leaves some.
    Unclaimed(keyboard::Key, keyboard::Modifiers),
}
struct App {
    carried: Option<carried::Carried>,
    screen: Screen,
    ask: Option<Ask>,
    focus: Option<usize>,
    held: bool,
    library: Library,
    missing: Vec<BookId>,
    copies: Vec<(BookId, Option<neo::Overview>)>,
    shelved: shelves::Kept,
    shelves_failed: Option<String>,
    // Whether a file is being made for an export.
    exporting: bool,
    // The switch that stops the copy being made now.
    copying: Option<Arc<AtomicBool>>,
    closing: bool,
    // The imported book on the page, or a recovered chapter without its book.
    book: Option<OpenBook>,
    lost: Option<Lost>,
    // Why the chapter on the page could not be saved.
    failed: Option<String>,
    // Why the last change was not made.
    refused: Option<String>,
    // Counts the texts shown on the page.
    pages: usize,
    shelf_problem: Option<String>,
    doc: Document,
    editor: Editor,
    // Undo for the book on the page. Text files keep theirs in the editor.
    history: History,
    // The local date and hour, which tests set, and the hour that ends a day.
    clock: fn() -> Now,
    // The time in UTC, for snapshots, which tests set too.
    moment: fn() -> i64,
    // Measures a sprint and its message. Tests set this too.
    instant: fn() -> Instant,
    // How many sprints there were, so that each has its own number.
    sprints: u32,
    // The target that is offered first, which is the last one.
    sprint_target: u64,
    // What is counted everywhere: words or characters.
    unit: progress::Unit,
    // What is said for a few seconds in place of the counter, until when, and
    // whether the timer that ends it is asleep.
    said: Option<String>,
    said_until: Option<Instant>,
    saying: bool,
    day_ends: u8,
    // How much to write in a day, in every book. None when it is 0.
    daily_goal: u64,
    // Whether that or the day's end still has to be saved, and why it was not.
    goals_unsaved: bool,
    goals_failed: Option<String>,
    // How many outline changes were made, to know whether a save made one.
    steps: usize,
    // How often Enter was pressed in a row, and whether it is still down.
    run: usize,
    enter_down: bool,
    composing: bool,
    // The place that waits for a new entry, while its kind is chosen.
    adding: Option<Option<String>>,
    over: Option<String>,
    drag: Option<Drag>,
    // The cover or shelf name under the pointer, and the one held.
    shelf_point: Option<shelf::Dragged>,
    shelf_held: Option<shelf::Held>,
    // The pictures on the covers, by seed. None while one is painted.
    covers: std::collections::HashMap<String, Option<iced::widget::image::Handle>>,
    // Pictures that could not be read, by their keys.
    broken: std::collections::HashSet<String>,
    // The screen's scale; 0 until it is told.
    scale: f32,
    naming: Option<Naming>,
    // The earlier versions, while they are shown.
    past: Option<versions::Past>,
    // What was set aside, while it is looked at.
    aside: Option<darlings_page::Page>,
    noted_page: Option<stickies_page::Page>,
    // The notes of a book, with the page of them that was last shown.
    notes: Option<notes_page::Desk>,
    // Whether each chapter has a page there, also without notes.
    chapter_notes: bool,
    footnotes: bool,
    // The footnote that is being written.
    jotter: Option<jotter::Jotter>,
    // The Enter that closed it is still down, and is not for the page.
    spent: bool,
    // The title page, while it is shown in place of a chapter.
    front: Option<Front>,
    dirty: bool,
    store: Option<Recovery>,
    due: Option<Instant>,
    limit: Option<Instant>,
    timer_running: bool,
    notice: Option<&'static str>,
    indic: &'static str,
    settings_dir: Option<std::path::PathBuf>,
    // NeoFlash's folder, where its own library is. Without one, New makes a draft.
    own_home: Option<PathBuf>,
    // What setup has been told so far.
    setup: setup::Answers,
    // The place last written down, so that it is written only when it changes.
    kept: Option<Spot>,
    // Frames still to draw before the page is scrolled to its caret.
    reveal: u8,
    window: Option<window::Id>,
    // Whether NeoFlash draws the menu bar, where the system has none to give.
    drawn: bool,
    // The open menu of that bar, and its highlighted command.
    bar: Option<(menu::Menu, usize)>,
    // The menu bar as Windows last had it.
    shown_menu: Option<menu::Model>,
    // The pointer holds the chapter list open.
    peek: bool,
    // Set by typing, until the pointer or a key asks for the controls again.
    hushed: bool,
    // Where the pointer was first seen while the controls were hidden.
    pointer: Option<iced::Point>,
    // The room the menu bar takes, which stays empty while it is hidden.
    menu_height: f32,
    prefs: theme::Prefs,
    font: &'static str,
    size: u16,
    indic_size: u16,
}
impl Default for App {
    fn default() -> Self {
        Self {
            carried: None,
            screen: Screen::Page,
            ask: None,
            focus: None,
            held: false,
            library: Library::default(),
            missing: Vec::new(),
            copies: Vec::new(),
            shelved: Default::default(),
            shelves_failed: None,
            exporting: false,
            copying: None,
            closing: false,
            book: None,
            lost: None,
            failed: None,
            refused: None,
            pages: 0,
            shelf_problem: None,
            doc: Document::default(),
            editor: Editor::default(),
            history: History::default(),
            clock: clock::now,
            moment: clock::moment,
            instant: Instant::now,
            sprints: 0,
            sprint_target: 500,
            unit: Default::default(),
            said: None,
            said_until: None,
            saying: false,
            day_ends: 0,
            chapter_notes: false,
            footnotes: false,
            jotter: None,
            spent: false,
            daily_goal: 0,
            goals_unsaved: false,
            goals_failed: None,
            steps: 0,
            run: 0,
            enter_down: false,
            composing: false,
            adding: None,
            over: None,
            drag: None,
            shelf_point: None,
            shelf_held: None,
            covers: Default::default(),
            broken: Default::default(),
            scale: 0.,
            naming: None,
            past: None,
            aside: None,
            noted_page: None,
            notes: None,
            front: None,
            dirty: false,
            store: None,
            due: None,
            limit: None,
            timer_running: false,
            notice: None,
            font: ENGLISH[0],
            indic: INDIC[0],
            settings_dir: None,
            own_home: None,
            setup: Default::default(),
            kept: None,
            reveal: 0,
            window: None,
            drawn: false,
            bar: None,
            shown_menu: None,
            peek: false,
            hushed: false,
            pointer: None,
            menu_height: 0.,
            prefs: Default::default(),
            size: 22,
            indic_size: 28,
        }
    }
}
fn binding(key: text_editor::KeyPress) -> Option<text_editor::Binding<Msg>> {
    // Alt and a menu's letter opens the menu, and types nothing. On macOS the same
    // key, Option, types letters such as ø.
    if !cfg!(target_os = "macos") && menu::opened_by(&key.key, key.modifiers).is_some() {
        return None;
    }
    if key.modifiers.command()
        && !key.modifiers.alt()
        && matches!(key.status, text_editor::Status::Focused { .. })
        && let Some(letter) = key.key.to_latin(key.physical_key)
    {
        let shift = key.modifiers.shift();
        // By its place on the keyboard when that writes Malayalam.
        let msg = match letter.to_ascii_lowercase() {
            'z' if shift => Msg::Redo,
            'v' if shift => Msg::PastePlain,
            'z' => Msg::Undo,
            'y' => Msg::Redo,
            'b' => Msg::Style(Style::Bold),
            'i' => Msg::Style(Style::Italic),
            'd' if shift => Msg::Darling(darlings::Act::Move),
            's' if shift => Msg::SaveAs,
            's' => Msg::Save,
            'n' if shift => Msg::Footnote,
            'x' if shift => Msg::Sticky,
            'n' => Msg::New,
            'o' => Msg::Open,
            ',' => Msg::Goals,
            _ => return known_binding(key),
        };
        return Some(text_editor::Binding::Custom(msg));
    }
    known_binding(key)
}
fn manuscript_binding(key: text_editor::KeyPress) -> Option<text_editor::Binding<Msg>> {
    use keyboard::{Key, key::Named};
    if key.modifiers.command()
        && !key.modifiers.shift()
        && !key.modifiers.alt()
        && matches!(key.status, text_editor::Status::Focused { .. })
        && let Key::Named(named @ (Named::Home | Named::End)) = key.key
    {
        return Some(text_editor::Binding::Custom(Msg::BookEdge(
            named == Named::End,
        )));
    }
    binding(key)
}
fn known_binding(key: text_editor::KeyPress) -> Option<text_editor::Binding<Msg>> {
    match text_editor::Binding::from_key_press(key) {
        // What is cut is remembered, so that a moved passage is not new.
        Some(text_editor::Binding::Cut) => Some(text_editor::Binding::Custom(Msg::Cut)),
        Some(text_editor::Binding::Copy) => Some(text_editor::Binding::Custom(Msg::Copy)),
        Some(text_editor::Binding::Paste) => Some(text_editor::Binding::Custom(Msg::Paste)),
        other => other,
    }
}

// Sends the message after a while, from a thread that sleeps until then.
fn sleep(delay: Duration, then: Msg) -> Task<Msg> {
    let sleep = async move {
        let (send, recv) = iced::futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            std::thread::sleep(delay);
            let _ = send.send(());
        });
        let _ = recv.await;
    };
    Task::perform(sleep, move |()| then.clone())
}

impl App {
    // Whether the controls around the page are out of sight.
    pub fn quiet(&self) -> bool {
        self.hushed
            && self.on_paper()
            && self.ask.is_none()
            && self.focus.is_none()
            && self.bar.is_none()
    }
    fn hush(&mut self) {
        if !self.quiet() {
            self.pointer = None;
        }
        self.hushed = true;
    }
    pub fn stir(&mut self) {
        self.hushed = false;
    }
    fn boot() -> (Self, Task<Msg>) {
        let app = if cfg!(test) {
            Self::default()
        } else {
            let dir = recovery::directory();
            dir.as_ref()
                .map_err(|error| io::Error::other(error.to_string()))
                .and_then(|dir| Self::resume_in(dir, import::home().ok()))
                .unwrap_or_else(|error| {
                    dialog::message()
                        .set_title("Recovery unavailable")
                        .set_description(format!("{error}\nSave manually in this window."))
                        .show();
                    Self::detached(dir.as_deref().ok())
                })
        };
        let mut app = app;
        // Tests name their own folder, so that they never reach the writer's.
        if !cfg!(test) {
            app.own_home = import::home().ok();
            app.drawn = menu_bar::NEEDED;
            app.welcome();
            app.load_goals();
            // Words brought back after a crash are counted now.
            app.count(progress::Change::Typed);
        }
        let ready = Task::batch([app.settle(), app.read_on(), app.paint_covers()]);
        (app, ready)
    }
    #[cfg(test)]
    fn resume(dir: &Path) -> io::Result<Self> {
        Self::resume_in(dir, None)
    }
    // With the folder of the writer's own library, if it is known.
    fn resume_in(dir: &Path, home: Option<PathBuf>) -> io::Result<Self> {
        let store = Recovery::acquire(dir)?;
        let mut app = Self {
            own_home: home,
            ..Self::default()
        };
        // What to count is known before the last book opens.
        app.load_goals();
        if let Ok(data) = std::fs::read_to_string(dir.join("typography.cfg")) {
            (app.font, app.indic, app.size, app.indic_size) = typography::decode(&data);
        }
        app.load_list(dir);
        app.prefs = theme::read(dir);
        app.settings_dir = Some(dir.to_owned());
        if let Some(draft) = store.read()? {
            // A blank page of a book that is gone holds nothing to bring back.
            app.dirty = app.recover(draft) && !app.is_blank();
            if app.dirty || app.notes_unsaved() {
                app.notice = Some("Recovered draft");
            } else {
                // The words are in the book. A copy that stays is checked again next time.
                let _ = store.clear();
                app.book = None;
                app.lost = None;
                app.editor = Editor::default();
            }
        }
        app.store = Some(store);
        if !app.dirty && !app.notes_unsaved() {
            app.enter_shelf();
            app.return_to_last();
        }
        Ok(app)
    }
    fn status(&self) -> &'static str {
        if let Some(msg) = self.notice {
            msg
        } else if self.dirty {
            "Unsaved changes"
        } else if self.doc.path.is_some() || self.book.is_some() {
            "Saved"
        } else {
            "New draft"
        }
    }
    fn page_status(&self) -> String {
        if let Some(why) = &self.refused {
            return why.clone();
        }
        if let Some(why) = self.naming.as_ref().and_then(|n| n.failed.as_ref()) {
            return format!("Not saved · {why}");
        }
        if let Some(why) = self.front.as_ref().and_then(|f| f.failed.as_ref()) {
            return format!("Not saved · {why}");
        }
        if self.title_changed() || self.front_changed() {
            return "Unsaved changes".into();
        }
        if self.front.is_some() {
            return self.status().into();
        }
        if let Some(why) = self.book.as_ref().and_then(OpenBook::why) {
            return why.into();
        }
        match &self.failed {
            Some(why) => format!("Not saved · {why}"),
            None => self.status().into(),
        }
    }
    fn page_name(&self) -> String {
        if let Some(open) = &self.book {
            return open.book.title.clone();
        }
        self.doc
            .path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("Untitled")
            .into()
    }
    fn clear_checkpoint(&mut self) -> bool {
        self.limit = None;
        self.due = None;
        self.notice = match &self.store {
            None => Some("Manual save only"),
            Some(store) if store.clear().is_err() => Some("Old recovery copy remains"),
            _ => None,
        };
        self.notice.is_none()
    }
    // At most one sleeping timer. Later edits move its deadline without
    // polling the event loop or creating a new thread for every keypress.
    fn arm(&mut self, now: Instant) -> Task<Msg> {
        if let Some(due) = self.due
            && !self.timer_running
        {
            self.timer_running = true;
            return sleep(due.saturating_duration_since(now), Msg::Wake);
        }
        Task::none()
    }
    fn changed(&mut self) -> Task<Msg> {
        self.dirty = self.modified();
        if !self.dirty {
            self.failed = None;
            self.clear_checkpoint();
            return Task::none();
        }
        self.save_soon()
    }
    // After a pause in the typing, and at the latest after ten seconds of it.
    fn save_soon(&mut self) -> Task<Msg> {
        if self.store.is_none() {
            return Task::none();
        }
        self.notice = None;
        let now = Instant::now();
        let limit = *self.limit.get_or_insert(now + Duration::from_secs(10));
        self.due = Some(limit.min(now + Duration::from_secs(2)));
        self.arm(now)
    }
    fn tick(&mut self, now: Instant) -> Task<Msg> {
        self.timer_running = false;
        if self.due.is_some_and(|due| now >= due) {
            self.flush();
        }
        self.arm(now)
    }
    // A failed file save still leaves a recoverable copy outside the book.
    fn flush(&mut self) -> bool {
        self.limit = None;
        self.due = None;
        self.save_title();
        self.save_front();
        self.keep_line();
        if self.notes_unsaved() {
            return self.flush_notes();
        }
        if !self.dirty {
            return true;
        }
        let Some(store) = &self.store else {
            return false;
        };
        let protected = store.write(&self.draft()).is_ok();
        if self.book.is_some() {
            return self.save_chapter() || protected;
        }
        let text = self.editor.text();
        if let Some(path) = self.doc.path.clone() {
            if self.doc.save(&path, &text).is_ok() {
                self.dirty = false;
                self.clear_checkpoint();
                return true;
            }
            self.notice = Some(if protected {
                "File not saved · Save as"
            } else {
                "Save failed · Save as"
            });
        } else {
            self.notice = Some(if protected {
                "Draft saved locally"
            } else {
                "Recovery failed · Save as"
            });
        }
        protected
    }
    fn confirm_discard() -> bool {
        dialog::message()
            .set_title("Unsaved changes")
            .set_description(
                "Discard changes to this draft? Choose No to keep editing and save first.",
            )
            .set_buttons(MessageButtons::YesNo)
            .show()
            == MessageDialogResult::Yes
    }
    fn file(
        &mut self,
        msg: Msg,
        choose: impl FnOnce(bool) -> Option<std::path::PathBuf>,
    ) -> std::io::Result<()> {
        if matches!(msg, Msg::Open) {
            if let Some(path) = choose(true) {
                let doc = Document::open(&path)?;
                self.show(doc);
                self.list(&path);
            }
        } else if self.book.is_some() {
            if !self.writing() {
                return Ok(());
            }
            if matches!(msg, Msg::Save) {
                if self.save_book() {
                    self.keep_snapshot();
                }
            } else if let Some(path) = choose(false) {
                Document::default().save(&path, &self.editor.text_copy())?;
                let note = "Text file saved without formatting";
                match &mut self.failed {
                    Some(why) => *why = note.into(),
                    None => self.notice = Some(note),
                }
            }
        } else if self.lost.is_some() {
            if let Some(path) = choose(false) {
                // A text copy cannot replace the structured draft used by Retry.
                let protected = self.flush();
                Document::default().save(&path, &self.editor.text_copy())?;
                self.list(&path);
                self.notice = Some(if protected {
                    "Text copy saved · Draft kept for Retry"
                } else {
                    "Text copy saved · Recovery failed"
                });
            }
        } else {
            let path = if matches!(msg, Msg::Save) {
                self.doc.path.clone()
            } else {
                None
            };
            if let Some(path) = path.or_else(|| choose(false)) {
                self.doc.save(&path, &self.editor.text())?;
                self.dirty = false;
                self.clear_checkpoint();
                self.list(&path);
            }
        }
        Ok(())
    }
    fn update(&mut self, msg: Msg) -> Task<Msg> {
        let task = self.update_with_confirmation(msg, Self::confirm_discard);
        let covers = self.paint_covers();
        Task::batch([task, self.quiet_soon(), self.sync_menu(), covers])
    }
    fn update_with_confirmation(
        &mut self,
        msg: Msg,
        mut confirm: impl FnMut() -> bool,
    ) -> Task<Msg> {
        // Even a paste delivered after switching views observes a replacement.
        match &msg {
            Msg::Unfocused => self.carried = None,
            Msg::Pasted(words) | Msg::PlainText(words) => {
                self.carried = self.carried.take().filter(|copy| {
                    words
                        .as_ref()
                        .is_some_and(|s| !s.is_empty() && copy.matches(s))
                });
            }
            _ => {}
        }
        // The place is kept before and after anything that may leave it. Typing
        // and pointer movement wait for the next of those.
        let keeps = !matches!(
            msg,
            Msg::Edit(_)
                | Msg::Title(_)
                | Msg::Typed(..)
                | Msg::Jot(_)
                | Msg::Composing(_)
                | Msg::Over(..)
                | Msg::Out(_)
                | Msg::Pressed
                | Msg::Drag(_)
                | Msg::ShelfPoint(..)
                | Msg::ShelfOver(..)
                | Msg::Edge(_)
                | Msg::Frame
                | Msg::Reveal
                | Msg::Released
                | Msg::EnterReleased
                | Msg::Unclaimed(..)
                | Msg::Stir(_)
                | Msg::MenuHeight(_)
                | Msg::Bar(_)
                | Msg::ChartDay(_)
                | Msg::Unsaid
                | Msg::Refocused
                | Msg::Painted(..)
                | Msg::Scaled(_)
        );
        if keeps {
            self.remember();
        }
        let task = self.handle(msg, &mut confirm);
        // The chapters before the page may have changed or moved.
        self.number_page();
        let task = Task::batch([task, self.read_on()]);
        // A question or the Bookshelf ends the quiet until there is typing again.
        if self.ask.is_some() || !self.on_paper() {
            self.stir();
        }
        if keeps {
            self.remember();
        }
        task
    }
    fn handle(&mut self, msg: Msg, confirm: &mut dyn FnMut() -> bool) -> Task<Msg> {
        if matches!(msg, Msg::Close) && self.copying.is_some() {
            self.closing = true;
            self.cancel_import();
            return Task::none();
        }
        // A file that is half made is finished first. The window closes after that.
        if matches!(msg, Msg::Close) && self.exporting {
            self.closing = true;
            return Task::none();
        }
        if self.screen == Screen::Notes
            && let Some(done) = self.in_notes(&msg, confirm)
        {
            return done;
        }
        if self.jotter.is_some()
            && let Some(done) = self.while_jotting(&msg)
        {
            return done;
        }
        let waits = match &msg {
            Msg::Edit(action) => !matches!(action, text_editor::Action::Scroll { .. }),
            Msg::Title(_) | Msg::TitleEdit | Msg::Wake | Msg::Key(..) => false,
            Msg::Unclaimed(..) => false,
            Msg::Released | Msg::EnterReleased | Msg::Composing(_) => false,
            Msg::Over(..) | Msg::Out(_) | Msg::Pressed | Msg::Drag(_) => false,
            Msg::ShelfPoint(..) | Msg::ShelfOver(..) => false,
            Msg::Edge(_) | Msg::Frame | Msg::Unfocused | Msg::Reveal | Msg::Peek(_) => false,
            Msg::Opened(_) | Msg::Chosen(_) | Msg::Stir(_) | Msg::MenuHeight(_) => false,
            Msg::Bar(_) | Msg::Unsaid | Msg::Refocused => false,
            Msg::Painted(..) | Msg::Scaled(_) | Msg::Exported(..) => false,
            Msg::Jot(_) | Msg::JotDone | Msg::JotTurn(_) => false,
            _ => true,
        };
        if matches!(msg, Msg::Title(_)) {
            self.hush();
        }
        if matches!(msg, Msg::Close) && !self.keep_line() && !confirm() {
            return self.settle();
        }
        // A title that cannot be saved is only given up after a clear answer.
        if self.naming.is_some() && waits && !self.end_title() {
            match msg {
                Msg::New | Msg::Open | Msg::Close => {
                    if !confirm() {
                        return self.settle();
                    }
                    self.naming = None;
                }
                Msg::Edit(_) | Msg::Save | Msg::SaveAs | Msg::Style(_) => {
                    if let Some(naming) = &mut self.naming {
                        naming.active = false;
                    }
                }
                _ => return self.settle(),
            }
        }
        // Neither is a title page.
        if waits && !matches!(msg, Msg::Typed(..)) && !self.save_front() {
            let leaves = matches!(msg, Msg::New | Msg::Open | Msg::Close);
            if !leaves || !confirm() {
                return self.settle();
            }
            self.show_front();
        }
        if matches!(msg, Msg::Save) && self.front.is_some() {
            self.keep_snapshot();
            return self.settle();
        }
        if matches!(msg, Msg::Close) && self.dirty && self.store.is_some() {
            if self.flush() {
                return iced::exit();
            }
            return self.settle();
        }
        if matches!(msg, Msg::New | Msg::Open | Msg::Close)
            && self.dirty
            && !(self.book.is_some() && self.save_book())
            && !confirm()
        {
            return self.settle();
        }
        // The book may be left now.
        if matches!(msg, Msg::New | Msg::Open | Msg::Shelf | Msg::Close) {
            self.keep_days();
            if self.goals_failed.is_some() {
                self.save_goals();
            }
        }
        let changes = matches!(
            msg,
            Msg::Undo | Msg::Redo | Msg::Style(_) | Msg::Save | Msg::SaveAs
        );
        let travels = matches!(msg, Msg::Undo) && self.can_undo()
            || matches!(msg, Msg::Redo) && self.can_redo();
        if changes && !travels && !self.writing() {
            return self.settle();
        }
        let mut transfer = match &msg {
            Msg::EditCarried(_, transfer) => Some(transfer.clone()),
            _ => None,
        };
        match msg {
            Msg::Wake => return self.tick(Instant::now()),
            Msg::Close => return iced::exit(),
            Msg::New if self.own_home.is_some() => self.new_book(),
            Msg::New => {
                self.leave_sprint();
                self.clear_checkpoint();
                self.history.clear();
                self.book = None;
                self.lost = None;
                self.doc = Document::default();
                self.turn(Editor::new(""));
                self.enter_page();
            }
            Msg::Open | Msg::Save | Msg::SaveAs | Msg::Leave => {
                let recovered = self.lost.is_some();
                let choose = |open: bool| {
                    if !open && recovered {
                        dialog::files()
                            .set_title("Save a text copy without formatting · Keep recovered draft")
                            .add_filter("UTF-8 text", &["txt"])
                            .set_file_name("Untitled.txt")
                            .save_file()
                    } else {
                        Self::pick(open)
                    }
                };
                let result = if matches!(msg, Msg::Leave) {
                    self.leave(choose)
                } else {
                    self.file(msg.clone(), choose)
                };
                if let Err(e) = result {
                    dialog::message()
                        .set_title("Draft unchanged")
                        .set_description(dialog::not_saved(&e))
                        .show();
                }
            }
            // The story is not on the page now.
            Msg::Edit(text_editor::Action::Scroll { lines })
                if self.front.is_some() && lines > 0 =>
            {
                return self.leave_title_downward();
            }
            Msg::Edit(_) | Msg::EditCarried(..) if self.front.is_some() => return Task::none(),
            Msg::Edit(text_editor::Action::Edit(text_editor::Edit::Enter)) if self.spent => {
                return Task::none();
            }
            Msg::Edit(a) | Msg::EditCarried(a, _) => {
                let editing = a.is_edit();
                self.spent = false;
                self.editor.sheds = self.book.is_some();
                if !matches!(a, text_editor::Action::Scroll { .. }) {
                    self.focus = None;
                    self.close_peek();
                    self.held = false;
                    self.adding = None;
                }
                if editing && !self.writing() {
                    return Task::none();
                }
                if editing {
                    self.hush();
                }
                let moved = matches!(transfer, Some(carried::Transfer::Paste { moved: true, .. }));
                self.expect_edit(&a, moved);
                if self.book.is_some()
                    && let Some(task) = self.key_in_book(&a)
                {
                    return task;
                }
                let mut arrivals = Vec::new();
                if let Some(carried::Transfer::Paste { passage, .. }) = &mut transfer {
                    arrivals = self.own_flags(passage);
                }
                let done = self.editor.apply_transfer(a, transfer.as_ref(), false);
                if editing {
                    self.refused = (!done).then(|| FIXED.into());
                }
                if editing && done {
                    let flags = std::mem::take(&mut self.editor.unflagged);
                    if let Some(task) = self.keep_shed() {
                        self.follow_flags(flags, arrivals);
                        return task;
                    }
                    self.note_step();
                    let task = self.changed();
                    self.follow_flags(flags, arrivals);
                    return task;
                }
                return Task::none();
            }
            Msg::Undo => self.travel(true),
            Msg::Redo => self.travel(false),
            Msg::Style(style) => {
                let done = self.editor.toggle(style);
                self.refused = (!done).then(|| FIXED.into());
                self.run = 0;
                self.note_step();
                let armed = if !done { Task::none() } else { self.changed() };
                return Task::batch([armed, self.settle()]);
            }
            Msg::Night(night) => self.set_night(night),
            Msg::Chapters => {
                if let Some(open) = &self.book {
                    let now = open.current.clone();
                    let front = self.front.is_some();
                    self.focus_on(|msg| match msg {
                        Msg::TitlePage => front,
                        Msg::OpenChapter(id) => !front && *id == now,
                        _ => false,
                    });
                }
            }
            Msg::KeepChapters => self.keep_list(!self.prefs.pinned),
            Msg::Peek(true) => self.peek = true,
            Msg::Peek(false) => self.close_peek(),
            // The first report may only be the window moving under a still pointer.
            Msg::Stir(at) => match self.pointer {
                Some(from) if from.distance(at) > 2. => self.stir(),
                Some(_) => {}
                None => self.pointer = Some(at),
            },
            Msg::MenuHeight(height) => self.menu_height = height,
            Msg::Opened(id) => {
                self.window = Some(id);
                self.shown_menu = None;
                let own = window::run(id, |window| {
                    dialog::own(window);
                    icon::show(window);
                })
                .discard();
                let scale = window::scale_factor(id).map(Msg::Scaled);
                return Task::batch([own, scale, self.settle()]);
            }
            Msg::Chosen(ref id) => return self.choose(id, confirm),
            Msg::Bar(menu) => {
                self.open_bar(menu);
                return self.settle();
            }
            Msg::Cut
            | Msg::Copy
            | Msg::Paste
            | Msg::PastePlain
            | Msg::PlainText(_)
            | Msg::Pasted(_)
            | Msg::SelectAll => {
                return self.edit_command(msg);
            }
            Msg::Minimize => {
                let hide = window::latest().and_then(|id| window::minimize(id, true));
                return Task::batch([hide, self.settle()]);
            }
            Msg::Maximize => {
                let grow = window::latest().and_then(window::toggle_maximize);
                return Task::batch([grow, self.settle()]);
            }
            Msg::Shortcuts => {
                self.ask = Some(Ask::Shortcuts);
                self.focus = Some(0);
            }
            Msg::Typography => {
                self.ask = Some(Ask::Typography);
                self.focus = ENGLISH.iter().position(|name| *name == self.font);
            }
            Msg::About => {
                self.ask = Some(Ask::About);
                self.focus = Some(0);
            }
            Msg::TitlePage => self.open_front(),
            Msg::Story => self.begin_story(),
            Msg::Typed(at, words) => {
                self.type_field(at, words);
                // The outline and the title page are also saved after a pause.
                let outlining = matches!(self.ask, Some(Ask::Outline { .. }));
                if outlining || self.ask.is_none() && self.front.is_some() {
                    let now = Instant::now();
                    self.due = Some(now + Duration::from_secs(2));
                    return self.arm(now);
                }
                return Task::none();
            }
            Msg::SetupStyle(architect) => self.setup_style(architect),
            Msg::SetupNext => self.setup_step(true),
            Msg::SetupBack => self.setup_step(false),
            Msg::SetupSkip => self.finish_setup(true),
            Msg::SetupDone => self.finish_setup(false),
            Msg::Options => self.ask_options(),
            Msg::Goals => self.ask_goals(),
            Msg::DayEnds(later) => self.move_day_end(later),
            // The pointer moves nothing but the day, so nothing scrolls.
            Msg::ChartDay(day) => {
                self.choose_day(day);
                return Task::none();
            }
            Msg::GoalTable => self.show_table(),
            Msg::SprintStart => self.start_sprint(),
            Msg::SprintEnd => self.end_sprint(),
            Msg::Unsaid => {
                self.unsay();
                return Task::none();
            }
            Msg::WritingStyle(architect) => self.set_writing_style(architect),
            Msg::NotesPages(on) => self.set_part(options::Part::Pages, on),
            Msg::Footnotes(on) => self.set_part(options::Part::Footnotes, on),
            Msg::Footnote => return self.footnote(),
            Msg::Sticky => return self.sticky(),
            Msg::Jot(_) | Msg::JotDone | Msg::JotTurn(_) => return Task::none(),
            Msg::Count(unit) => self.ask_count(unit),
            Msg::CountSure => self.change_count(),
            Msg::Outline(ref act) => self.outline(act.clone()),
            Msg::Versions(act) => return self.versions(act),
            Msg::Darling(act) => return self.darling(act),
            Msg::Stickies(act) => return self.stickies_act(act),
            Msg::Notes(act) => return self.notes_act(act),
            Msg::Refocused => return Task::none(),
            Msg::NewCover => self.new_cover(),
            Msg::Painted(seed, scale, pixels) => {
                self.keep_cover(seed, scale, pixels);
                return Task::none();
            }
            Msg::Scaled(scale) => {
                self.rescale(scale);
                return Task::none();
            }
            Msg::Font(f) => self.font = f,
            Msg::Indic(f) => self.indic = f,
            Msg::Size(s) => self.size = s,
            Msg::IndicSize(s) => self.indic_size = s,
            Msg::Shelf => self.request_shelf(),
            // The button also reports a click when a drag ends on it.
            Msg::OpenBook(_) | Msg::OpenCopied(..) | Msg::ShelfName(_) if self.pulling() => {
                return Task::none();
            }
            Msg::OpenBook(id) => self.open_book(id),
            Msg::Locate(id) if self.library.is_copy(id) => {
                self.locate(id, |_| Self::pick_folder());
            }
            Msg::Locate(id) => self.locate(id, Self::pick),
            Msg::Remove(id) => self.remove(id),
            Msg::Import => self.begin_import(import::home(), Self::pick_folder),
            Msg::ImportPlace => self.change_place(Self::pick_folder),
            Msg::ImportStart => return self.start_import(),
            Msg::ImportCancel => self.cancel_import(),
            Msg::Export(kind) => return self.export(kind),
            Msg::Exported(ref result) => {
                self.finish_export(result);
                if std::mem::take(&mut self.closing) {
                    return Task::batch([Task::done(Msg::Close), self.settle()]);
                }
            }
            Msg::Imported(ref result) => {
                self.finish_import(result);
                if self.closing {
                    return iced::exit();
                }
            }
            Msg::OpenCopied(id, ref folder) => self.open_copied(id, folder),
            Msg::Actions(ref item) => self.open_actions(item.clone()),
            Msg::ShelfPoint(ref what, there) => self.point_shelf(what.clone(), there),
            Msg::ShelfOver(place, there) => self.over_shelf(place, there),
            // The Bookshelf shares the chapter list's press, movement and release.
            Msg::Pressed if self.screen == Screen::Shelf => self.take_hold(),
            Msg::Drag(at) if self.shelf_held.is_some() => self.pull(at),
            Msg::Drop if self.shelf_held.is_some() => self.let_go(),
            Msg::MoveList => self.list_moves(),
            Msg::CoverList => self.list_covers(),
            Msg::SetArt => self.choose_art(Self::pick_picture),
            Msg::ShowArt => self.show_art(),
            Msg::RemoveArt => self.ask_remove_art(),
            Msg::RemoveArtSure => self.remove_art(),
            Msg::MoveTo(ref shelf) => self.move_to(shelf),
            Msg::ShelfName(ref name) => self.open_shelf_actions(name),
            Msg::NewShelf => self.ask_new_shelf(),
            Msg::ShelfNameDone => self.name_shelf(),
            Msg::RenameShelf(ref name) => self.ask_rename(name),
            Msg::MoveShelf(ref name, up) => self.move_shelf(name, up),
            Msg::DeleteShelf(ref name) => self.ask_delete_shelf(name),
            Msg::DeleteShelfSure => self.delete_shelf(),
            // The button also reports a click when a drag ends on it.
            Msg::OpenChapter(_) if self.drag.as_ref().is_some_and(|d| d.moving) => {
                return Task::none();
            }
            Msg::OpenChapter(ref id) => {
                self.close_peek();
                self.visit_boundary(id, false);
            }
            Msg::BookEdge(false) if !self.composing && self.may_front() => self.open_front(),
            Msg::BookEdge(end) => {
                if !self.composing
                    && self.screen == Screen::Page
                    && let Some(open) = &self.book
                    && let Some(entry) = if end {
                        open.book.entries.last()
                    } else {
                        open.book.entries.first()
                    }
                {
                    self.visit_boundary(&entry.id.clone(), end);
                }
            }
            Msg::Retry => {
                self.retry_list();
                if self.goals_failed.is_some() {
                    self.save_goals();
                }
                if self.lost.is_some() {
                    self.find_lost();
                } else if self.failed.is_some() {
                    self.save_book();
                }
            }
            Msg::Unfocused => {
                // Its release would not be heard.
                self.shelf_held = None;
                self.stir();
                self.spent = false;
                // The keyboard goes back to where it was before the menu.
                return match self.bar.take() {
                    Some(_) => self.settle(),
                    None => Task::none(),
                };
            }
            Msg::Reveal => {
                self.reveal_caret();
                return Task::none();
            }
            Msg::Stay => self.stay(),
            Msg::DiscardRecovered => {
                if self.ask == Some(Ask::Leave) && self.lost.is_some() && confirm() {
                    self.stay();
                    if self.clear_checkpoint() {
                        self.lost = None;
                        self.dirty = false;
                        self.history.clear();
                        self.turn(Editor::default());
                        self.enter_shelf();
                        self.welcome();
                    }
                }
            }
            Msg::Released => {
                self.held = false;
                self.enter_down = false;
            }
            Msg::EnterReleased => {
                self.spent = false;
                self.enter_down = false;
                return Task::none();
            }
            Msg::Composing(on) => {
                self.composing = on;
                return Task::none();
            }
            Msg::AddAt(_)
            | Msg::Add(_)
            | Msg::AddCancel
            | Msg::RemoveEntry(_)
            | Msg::RemoveSure
            | Msg::Over(..)
            | Msg::Out(_)
            | Msg::Pressed
            | Msg::Drag(_)
            | Msg::Edge(_)
            | Msg::Frame
            | Msg::Drop
            | Msg::TitleEdit
            | Msg::Title(_)
            | Msg::TitleDone => return self.arrange(msg),
            Msg::Key(key, modifiers, repeat) => return self.key(key, modifiers, repeat),
            Msg::Unclaimed(key, modifiers) => {
                let msg = Msg::Key(key, modifiers, false);
                return operation::is_focused("title").then(move |there| match there {
                    true => Task::done(msg.clone()),
                    false => Task::none(),
                });
            }
        }
        if matches!(
            msg,
            Msg::Font(_) | Msg::Indic(_) | Msg::Size(_) | Msg::IndicSize(_)
        ) && let Some(dir) = &self.settings_dir
            && typography::save(dir, self.font, self.indic, self.size, self.indic_size).is_err()
        {
            self.notice = Some("Font settings not saved");
        }
        if matches!(msg, Msg::Undo | Msg::Redo | Msg::New) {
            return Task::batch([self.changed(), self.settle()]);
        }
        self.settle()
    }
    fn pick(open: bool) -> Option<std::path::PathBuf> {
        let dialog = dialog::files().add_filter("UTF-8 text", &["txt"]);
        if open {
            dialog.pick_file()
        } else {
            dialog.set_file_name("Untitled.txt").save_file()
        }
    }
    fn pick_picture() -> Option<PathBuf> {
        let kinds = ["png", "jpg", "jpeg", "webp"];
        dialog::files().add_filter("Images", &kinds).pick_file()
    }
    fn pick_folder() -> Option<PathBuf> {
        dialog::files().pick_folder()
    }
    // The Bookshelf is dark already and keeps its own colours.
    fn theme(&self) -> Theme {
        theme::theme(self.prefs.night && self.screen != Screen::Shelf)
    }
    fn keep_list(&mut self, pinned: bool) {
        self.prefs.pinned = pinned;
        self.close_peek();
        self.save_prefs();
    }
    // The pointer no longer holds the list open.
    pub fn close_peek(&mut self) {
        if self.peek {
            self.peek = false;
            self.over = None;
        }
    }
    fn set_night(&mut self, night: bool) {
        self.prefs.night = night;
        self.save_prefs();
    }
    fn save_prefs(&mut self) {
        if let Some(dir) = &self.settings_dir
            && theme::save(dir, self.prefs).is_err()
        {
            self.notice = Some("Page colour not saved");
        }
    }
    pub fn paint(&self) -> theme::Palette {
        palette(self.prefs.night)
    }
    fn view(&self) -> Element<'_, Msg> {
        self.with_bar(self.ask_view(match self.screen {
            Screen::Shelf => self.shelf_view(),
            Screen::Page => self.page_view(),
            Screen::Versions => self.versions_view(),
            Screen::Darlings => self.darlings_view(),
            Screen::Stickies => self.stickies_view(),
            Screen::Notes => self.notes_view(),
        }))
    }
    // The words of a page, to type on.
    fn written<'a>(&'a self, page: &'a Editor, hint: &'static str) -> Element<'a, Msg> {
        text_editor(&page.content)
            .id("draft")
            .on_action(Msg::Edit)
            .key_binding(if self.screen == Screen::Page && self.book.is_some() {
                manuscript_binding
            } else {
                binding
            })
            .height(Fill)
            .font(Font::with_name(self.font))
            .size(f32::from(self.size))
            .line_height(typography::line_height(self.size, self.indic_size))
            .padding(0)
            .placeholder(hint)
            .style(draft_style)
            .highlight_with::<typography::Page>(
                typography::Look {
                    english: self.font,
                    size: self.size,
                    indic: self.indic,
                    indic_size: self.indic_size,
                    styles: page.styles.clone(),
                    page: self.pages,
                },
                typography::format,
            )
            .into()
    }
    // The paper on the desk. In a book there is something beside it.
    fn paper<'a>(&self, sheet: Element<'a, Msg>, in_book: bool) -> Element<'a, Msg> {
        let colours = self.paint();
        let paper = container(sheet)
            .width(Fill)
            .max_width(810)
            .padding(if in_book { [36, 40] } else { [54, 64] })
            .style(move |_| container::Style {
                background: Some(colours.page.into()),
                border: iced::border::color(colours.rule).width(1).rounded(4),
                ..Default::default()
            });
        container(paper)
            .padding(if in_book { [12, 14] } else { [12, 30] })
            .center_x(Fill)
            .height(Fill)
            .style(move |_| container::background(colours.desk))
            .into()
    }
    // The room of a menu bar that is hidden, so that nothing moves.
    fn strip(&self) -> Element<'_, Msg> {
        let desk = self.paint().desk;
        let height = if self.quiet() { self.menu_height } else { 0. };
        container(space().height(height))
            .width(Fill)
            .style(move |_| container::background(desk))
            .into()
    }
    fn page_view(&self) -> Element<'_, Msg> {
        let name = self.page_name();
        let status = self.page_status();
        let writing = self.writing();
        let in_book = self.book.is_some();
        let choices = self.controls();
        let focus = self.focus.filter(|_| self.ask.is_none());
        let colours = self.paint();
        let quiet = self.quiet();
        // A label without an available action is drawn disabled.
        let control = |label: &'static str| {
            // A chapter may have the same name as a control.
            let at = choices
                .iter()
                .position(|(name, msg)| name == label && !matches!(msg, Msg::OpenChapter(_)));
            let focused = at.is_some() && at == focus;
            let main = label == "Save";
            button(text(label).size(14))
                .padding(if main { [7, 18] } else { [7, 9] })
                .on_press_maybe(at.map(|i| choices[i].1.clone()))
                .style(move |theme, status| {
                    let mut style = if main {
                        button::Style {
                            background: Some(Background::Color(
                                if status == button::Status::Hovered {
                                    iced::theme::palette::mix(colours.accent, colours.ink, 0.25)
                                } else {
                                    colours.accent
                                },
                            )),
                            text_color: colours.page,
                            ..button::primary(theme, status)
                        }
                    } else {
                        button::text(theme, status)
                    };
                    if focused {
                        style.border = iced::border::color(colours.ink).width(2).rounded(4);
                    }
                    style
                })
        };
        let hint = if writing { "Begin writing…" } else { "" };
        let draft = self.written(&self.editor, hint);
        // The chapter list needs its width from the margins in a small window.
        let sheet: Element<'_, Msg> = match &self.front {
            Some(front) => self.front_view(front),
            None => column![self.heading(), draft].into(),
        };
        let desk = self.paper(sheet, in_book);
        let words = self.words();
        let said = !in_book && self.said.is_some();
        let counter = in_book.then(|| {
            let at = choices
                .iter()
                .position(|(_, msg)| matches!(msg, Msg::Goals));
            self.counter_view(at.is_some() && at == focus, quiet)
        });
        // What is not the save state or the word count is not seen while quiet.
        let shade = move |colour: Color| if quiet { Color::TRANSPARENT } else { colour };
        let bottom =
            row![
                text(name).size(14).color(shade(colours.ink)),
                text("·").color(shade(colours.soft)),
                // A long reason is cut before it pushes the controls away.
                container(text(status).size(13).wrapping(text::Wrapping::None).color(
                    if self.dirty {
                        colours.accent
                    } else {
                        colours.soft
                    }
                ))
                .width(Fill)
                .clip(true),
                self.shelf_problem
                    .as_ref()
                    .map(|_| text("Bookshelf not saved").size(13).color(colours.accent)),
                self.goals_failed
                    .as_ref()
                    .map(|_| text("Goals not saved").size(13).color(colours.accent)),
                choices
                    .iter()
                    .any(|(_, msg)| matches!(msg, Msg::Retry))
                    .then(|| control("Retry")),
                (in_book && self.failed.is_some()).then(|| control("Save as…")),
                // A message about the book that was left takes its place for a while.
                said.then(|| self.counter_view(false, true)),
                counter,
                (in_book || said).then(|| text("·").color(shade(colours.soft))),
                text(format!("{words} {}", self.unit.name(words as u64)))
                    .size(14)
                    .color(colours.ink),
                (!in_book).then(|| text("UTF-8").size(12).color(shade(colours.soft)))
            ]
            .spacing(12)
            .align_y(iced::Center)
            .padding([6, 24]);
        // Hidden controls leave their room empty, so nothing moves.
        let list = self.list_shown().then(|| {
            // A list that the writer keeps open stays, whatever is typed.
            if quiet && !self.prefs.pinned {
                Some(
                    container(space().width(studio::LIST).height(Fill))
                        .style(move |_| container::background(colours.desk))
                        .into(),
                )
            } else {
                self.chapter_list()
            }
        });
        let list = list.flatten();
        let (beside, over) = if self.prefs.pinned {
            (list, None)
        } else {
            (None, list)
        };
        // A list that is not kept open lies over the desk, so no words move.
        let edge: Element<'_, Msg> = match over {
            Some(list) => opaque(mouse_area(list).on_exit(Msg::Peek(false))),
            None if in_book && !self.prefs.pinned => mouse_area(space().width(EDGE).height(Fill))
                .on_enter(Msg::Peek(true))
                .into(),
            None => space().into(),
        };
        column![
            self.strip(),
            stack![row![beside, desk], edge].height(Fill),
            self.jotter_view(),
            container(bottom).style(move |_| container::background(colours.bar))
        ]
        .into()
    }
}
#[cfg(test)]
#[path = "main_tests.rs"]
mod tests;
