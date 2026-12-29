use crate::{
    Msg,
    aside::tests::{html, select},
    notes_page,
    shelf::tests::{Desk, imported, open, read},
};

const MARK: &str =
    "<span class=\"fn\" data-note=\"Note\" contenteditable=\"false\">\u{200b}</span>";

#[test]
#[cfg(windows)]
fn identical_words_with_a_different_sequence_are_plain() {
    let desk = Desk::new();
    let mut app = desk.launch();
    super::seed_copy(&mut app);
    let copy = app.carried.as_mut().unwrap();
    assert!(copy.matches("old"));
    copy.sequence = std::num::NonZeroU32::new(2);
    assert!(!copy.matches("old"));
    copy.sequence = None;
    assert!(!copy.matches("old"));
}
#[test]
fn a_text_file_gets_plain_words_and_notes_keep_only_styles() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    std::fs::write(
        dir.join("book-salt/chapters/c1.html"),
        format!("<p><b>മഴ</b>{MARK}</p>"),
    )
    .unwrap();
    read(&mut app, id, "book-salt");
    let _ = app.update(Msg::OpenChapter("c1".into()));
    select(&mut app, (0, 0), (0, "മഴ¹".len()));
    let _ = app.update(Msg::Copy);
    assert_eq!(app.carried.as_ref().unwrap().words, "മഴ");
    let _ = app.update(Msg::Notes(notes_page::Act::Open));
    let _ = app.update(Msg::Pasted(Some("മഴ".into())));
    assert_eq!(app.sheet().chapter().unwrap().html(), "<p><b>മഴ</b></p>");
    let _ = app.update(Msg::Notes(notes_page::Act::Leave));
    let file = desk.file("draft.txt", "");
    open(&mut app, &file);
    let _ = app.update(Msg::Pasted(Some("മഴ".into())));
    assert_eq!(app.editor.text(), "മഴ");
}

#[test]
fn a_footnote_travels_to_another_chapter() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    let chapter = |name| dir.join(format!("book-salt/chapters/{name}.html"));
    std::fs::write(chapter("c1"), format!("<p>The scale{MARK}</p>")).unwrap();
    std::fs::write(chapter("c3"), "<p>ab</p>").unwrap();
    read(&mut app, id, "book-salt");
    let _ = app.update(Msg::OpenChapter("c1".into()));
    select(&mut app, (0, 0), (0, "The scale¹".len()));
    let _ = app.update(Msg::Cut);
    let _ = app.update(Msg::OpenChapter("c3".into()));
    select(&mut app, (0, 1), (0, 1));
    let _ = app.update(Msg::Pasted(Some("The scale".into())));
    assert_eq!(html(&app), format!("<p>aThe scale{MARK}b</p>"));
    assert_eq!(app.editor.text(), "aThe scale¹b");
    assert_eq!(app.today(), 0);
}

#[test]
fn flag_symbols_are_left_out_of_copied_words() {
    let chapter =
        crate::markup::Chapter::parse("<p>A<span class=\"ph-mark\" data-sid=\"s1\">⚑</span>B</p>")
            .unwrap();
    let passage = chapter.copied((0, 0), (0, "A⚑B".len())).unwrap();
    assert_eq!(
        (passage.text.as_str(), passage.html.as_str()),
        ("AB", "<p>AB</p>")
    );
}

#[test]
fn an_imported_note_on_a_notes_page_is_protected_from_cut() {
    let desk = Desk::new();
    let (mut app, id, dir) = imported(&desk);
    let expected = format!("<p>old{MARK}</p>");
    std::fs::write(dir.join("book-salt/notes.html"), &expected).unwrap();
    read(&mut app, id, "book-salt");
    let _ = app.update(Msg::Notes(notes_page::Act::Open));
    let _ = app.update(Msg::SelectAll);
    let _ = app.update(Msg::Cut);
    assert!(app.refused.is_some());
    assert_eq!(app.sheet().chapter().unwrap().html(), expected);
}

// Windows adds its own text formats as the clipboard closes, and the number goes up.
#[cfg(windows)]
#[test]
fn a_copy_is_stamped_with_the_number_it_has_once_closed() {
    use std::{cell::Cell, num::NonZeroU32};
    struct Lock<'a>(&'a Cell<u32>);
    impl Drop for Lock<'_> {
        fn drop(&mut self) {
            self.0.set(self.0.get() + 3);
        }
    }
    let now = Cell::new(113);
    let number = || NonZeroU32::new(now.get());
    let found = super::stamped(Some(Lock(&now)), || true, number);
    assert_eq!(found, Some(NonZeroU32::new(116)));
    // Nothing is stamped when the clipboard is busy or cannot be written.
    assert_eq!(super::stamped(None::<Lock>, || true, number), None);
    assert_eq!(super::stamped(Some(Lock(&now)), || false, number), None);
}
