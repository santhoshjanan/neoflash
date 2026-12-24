use super::*;
fn commit(e: &mut Editor, s: &str) {
    e.apply(Action::Edit(Edit::Paste(s.to_owned().into())))
}
#[test]
fn committed_phrase_undo_redo_and_new_branch() {
    let mut e = Editor::default();
    commit(&mut e, "Hello ");
    commit(&mut e, "കേരളം");
    assert_eq!(e.words, 2);
    e.undo();
    assert_eq!(e.text(), "Hello ");
    e.redo();
    assert_eq!(e.text(), "Hello കേരളം");
    e.undo();
    commit(&mut e, "world");
    e.redo();
    assert_eq!(e.text(), "Hello world");
}
#[test]
fn deletes_one_cluster_in_either_direction() {
    for s in ["കെ", "ക്ഷ", "ൻ", "ന്\u{200d}", "കൈ", "e\u{301}"] {
        let mut e = Editor::default();
        commit(&mut e, s);
        e.apply(Action::Edit(Edit::Backspace));
        assert_eq!(e.text(), "", "backspace {s}");
        e.undo();
        e.apply(Action::Move(text_editor::Motion::DocumentStart));
        e.apply(Action::Edit(Edit::Delete));
        assert_eq!(e.text(), "", "delete {s}");
    }
}
#[test]
fn load_and_restore_trailing_newlines() {
    for s in ["", "\n", "എന്റെ\n", "Hi\n\n", "Hi\nമഴ\n\n"] {
        let mut e = Editor::new(s);
        assert_eq!(e.text(), s);
        e.apply(Action::SelectAll);
        commit(&mut e, "changed");
        assert_eq!(e.text(), "changed");
        e.undo();
        assert_eq!(e.text(), s);
    }
}
#[test]
fn movement_does_not_create_history() {
    let mut e = Editor::new("Hello");
    e.apply(Action::Move(text_editor::Motion::Right));
    assert!(e.past.is_empty());
}
#[test]
fn history_is_bounded_and_selection_deletion_is_undoable() {
    let mut e = Editor::default();
    for _ in 0..105 {
        commit(&mut e, "മഴ")
    }
    assert_eq!(e.past.len(), 100);
    e.apply(Action::SelectAll);
    e.apply(Action::Edit(Edit::Backspace));
    assert_eq!(e.text(), "");
    e.undo();
    assert!(e.can_redo());
    assert_eq!(e.text(), "മഴ".repeat(105));
}
#[test]
fn arrows_step_over_conjunct_and_vowel_as_units() {
    let mut e = Editor::new("ക്ഷകെ");
    e.apply(Action::Move(text_editor::Motion::Right));
    assert_eq!(e.content.cursor().position.column, "ക്ഷ".len());
    e.apply(Action::Move(text_editor::Motion::Right));
    assert_eq!(e.content.cursor().position.column, "ക്ഷകെ".len());
    e.apply(Action::Move(text_editor::Motion::Left));
    assert_eq!(e.content.cursor().position.column, "ക്ഷ".len());
}
