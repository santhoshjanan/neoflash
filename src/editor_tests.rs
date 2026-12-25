use super::*;
fn commit(e: &mut Editor, s: &str) {
    e.apply(Action::Edit(Edit::Paste(s.to_owned().into())));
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

use crate::markup::Style;
use text_editor::{Motion, Position};
const FOOTNOTE: &str = r#"<span class="fn" data-note="n"></span>"#;
fn styled(html: &str) -> Editor {
    Editor::styled(Chapter::parse(html).unwrap())
}
fn html(e: &Editor) -> String {
    let chapter = e.chapter().unwrap();
    let page = chapter.numbered(e.before + 1).0.text();
    assert_eq!(e.text(), page, "the page and the chapter differ");
    chapter.html()
}
fn select(e: &mut Editor, from: (usize, usize), to: (usize, usize)) {
    let position = |(line, column)| Position { line, column };
    e.apply(Action::Move(Motion::DocumentStart));
    e.content.move_to(Cursor {
        position: position(to),
        selection: (from != to).then(|| position(from)),
    });
}
fn caret(e: &Editor) -> (usize, usize) {
    let at = e.content.cursor().position;
    (at.line, at.column)
}
#[test]
fn typing_pasting_and_deleting_keep_page_and_chapter_equal() {
    let mut e = styled("<p>One <i>two</i>.</p><p class=\"scene-break\">***</p><p>Last.</p>");
    assert_eq!(e.words, 3);
    select(&mut e, (0, 7), (0, 7));
    for edit in [
        Edit::Insert('!'),
        Edit::Insert('\u{7}'),
        Edit::Enter,
        Edit::Paste("a\r\n\r<b>".to_owned().into()),
        Edit::Backspace,
        Edit::Indent,
        Edit::Unindent,
    ] {
        assert!(e.apply(Action::Edit(edit)));
        html(&e);
    }
    assert_eq!(e.text(), "One two!\na\n\n<b.\n***\nLast.");
    assert_eq!(caret(&e), (3, 2));
    assert_eq!(e.words, 5);
    // Backspace joins lines, and takes a section break as a whole.
    select(&mut e, (5, 0), (5, 0));
    assert!(e.apply(Action::Edit(Edit::Backspace)));
    assert_eq!(
        (e.text(), caret(&e)),
        ("One two!\na\n\n<b.\nLast.".into(), (4, 0))
    );
    select(&mut e, (1, 1), (1, 1));
    e.apply(Action::Edit(Edit::Delete));
    e.apply(Action::Edit(Edit::Delete));
    assert_eq!(e.text(), "One two!\na<b.\nLast.");
    // Nothing is left to delete at either end, and that is no step to undo.
    let steps = e.past.len();
    e.apply(Action::Move(Motion::DocumentStart));
    assert!(e.apply(Action::Edit(Edit::Backspace)));
    e.apply(Action::Move(Motion::DocumentEnd));
    assert!(e.apply(Action::Edit(Edit::Delete)));
    assert_eq!(e.past.len(), steps);
    e.apply(Action::SelectAll);
    e.apply(Action::Edit(Edit::Delete));
    assert_eq!(html(&e), "<p><br></p>");
    while e.can_undo() {
        e.undo();
        html(&e);
    }
    assert_eq!(e.text(), "One two.\n***\nLast.");
}
#[test]
fn a_selected_word_or_line_is_replaced_whole() {
    for (action, result) in [
        (Action::SelectWord, "<p>one -<i> two</i></p><p>x</p>"),
        (Action::SelectLine, "<p>-</p><p>x</p>"),
    ] {
        let mut e = styled("<p>one മഴ<i> two</i></p><p>x</p>");
        select(&mut e, (0, 7), (0, 7));
        e.apply(action);
        let word = e.content.selection().unwrap();
        assert!(word.contains("മഴ") && !word.contains('x'));
        // Some engines take the space before a word with it.
        let result = if word.starts_with(' ') {
            result.replace("one -", "one-")
        } else {
            result.into()
        };
        assert!(e.apply(Action::Edit(Edit::Insert('-'))));
        assert_eq!(html(&e), result);
        e.undo();
        assert_eq!(e.text(), "one മഴ two\nx");
    }
}
#[test]
fn a_refused_edit_changes_nothing_and_adds_no_undo_step() {
    let source =
        format!("<p>a{FOOTNOTE}b</p><p class=\"scene-break\">***</p><p class=\"litrpg\">x</p>");
    let mut e = styled(&source);
    for (from, to, edit) in [
        ((0, 3), (0, 3), Edit::Backspace),
        ((0, 1), (0, 1), Edit::Delete),
        ((0, 0), (0, 4), Edit::Paste("x".to_owned().into())),
        ((1, 1), (1, 1), Edit::Insert('x')),
        ((2, 0), (2, 1), Edit::Delete),
        ((2, 1), (2, 1), Edit::Insert('x')),
    ] {
        select(&mut e, from, to);
        let cursor = e.content.cursor();
        assert!(!e.apply(Action::Edit(edit)));
        assert_eq!((html(&e), e.content.cursor()), (source.clone(), cursor));
        assert!(!e.can_undo() && !e.can_redo());
    }
    select(&mut e, (2, 0), (2, 1));
    assert!(!e.toggle(Style::Bold) && html(&e) == source && !e.can_undo());
}
#[test]
fn undo_and_redo_restore_styles_and_caret() {
    let start = "<p>a<b>bc</b>d</p><p>e&#39;</p>";
    let mut e = styled(start);
    select(&mut e, (0, 2), (0, 2));
    e.apply(Action::Edit(Edit::Insert('x')));
    let typed = html(&e);
    assert_eq!(typed, "<p>a<b>bxc</b>d</p><p>e&#39;</p>");
    e.apply(Action::Edit(Edit::Enter));
    let split = html(&e);
    e.undo();
    assert_eq!((html(&e), caret(&e)), (typed.clone(), (0, 3)));
    e.undo();
    assert_eq!((html(&e), caret(&e)), (start.into(), (0, 2)));
    e.redo();
    assert_eq!((html(&e), caret(&e)), (typed, (0, 3)));
    e.redo();
    assert_eq!((html(&e), caret(&e)), (split, (1, 0)));
    assert_eq!(e.styles.len(), 3);
}
#[test]
fn toggling_a_style_undoes_in_one_step() {
    let mut e = styled("<p>one two</p>");
    select(&mut e, (0, 4), (0, 7));
    assert!(e.toggle(Style::Italic));
    assert_eq!(html(&e), "<p>one <i>two</i></p>");
    assert_eq!(e.content.selection().unwrap(), "two");
    assert!(e.styles[0][0].italic && e.past.len() == 1);
    e.toggle(Style::Bold);
    assert_eq!(html(&e), "<p>one <b><i>two</i></b></p>");
    e.undo();
    e.undo();
    assert!(html(&e) == "<p>one two</p>" && e.styles[0].is_empty());
    assert!(!e.can_undo());
    // Plain text files have no styles.
    let mut plain = Editor::new("one");
    plain.apply(Action::SelectAll);
    assert!(plain.toggle(Style::Bold) && !plain.can_undo() && plain.chapter().is_none());
}
#[test]
fn a_style_can_be_switched_on_for_the_next_words() {
    let mut e = styled("<p>ab</p>");
    select(&mut e, (0, 1), (0, 1));
    assert!(e.toggle(Style::Italic) && !e.can_undo());
    e.apply(Action::Edit(Edit::Insert('x')));
    e.apply(Action::Edit(Edit::Insert('y')));
    assert_eq!(html(&e), "<p>a<i>xy</i>b</p>");
    e.toggle(Style::Italic);
    e.toggle(Style::Bold);
    commit(&mut e, "മഴ");
    assert_eq!(html(&e), "<p>a<i>xy</i><b>മഴ</b>b</p>");
    e.undo();
    assert_eq!(html(&e), "<p>a<i>xy</i>b</p>");
    // Twice changes nothing, and neither does moving away.
    e.toggle(Style::Bold);
    e.toggle(Style::Bold);
    e.apply(Action::Edit(Edit::Insert('z')));
    assert_eq!(html(&e), "<p>a<i>xyz</i>b</p>");
    e.toggle(Style::Bold);
    e.apply(Action::Move(Motion::Left));
    e.apply(Action::Edit(Edit::Insert('!')));
    assert_eq!(html(&e), "<p>a<i>xy!z</i>b</p>");
}
#[test]
fn deleting_one_of_two_same_letters_keeps_the_right_style() {
    for (at, edit, result) in [
        (1, Edit::Backspace, "<p><i>a</i>a</p>"),
        (2, Edit::Backspace, "<p>a<i></i>a</p>"),
        (3, Edit::Backspace, "<p>a<i>a</i></p>"),
        (0, Edit::Delete, "<p><i>a</i>a</p>"),
        (1, Edit::Delete, "<p>aa</p>"),
        (2, Edit::Delete, "<p>a<i>a</i></p>"),
    ] {
        let mut e = styled("<p>a<i>a</i>a</p>");
        select(&mut e, (0, at), (0, at));
        e.apply(Action::Edit(edit));
        assert_eq!(html(&e), result.replace("<i></i>", ""), "{at}");
    }
}
#[test]
fn a_malayalam_commit_inside_italics_is_one_edit() {
    let mut e = styled("<p><i>കൃത്രിമ .</i></p>");
    let at = "കൃത്രിമ ".len();
    select(&mut e, (0, at), (0, at));
    commit(&mut e, "ശ്വാസോച്ഛ്വാസം");
    assert_eq!(html(&e), "<p><i>കൃത്രിമ ശ്വാസോച്ഛ്വാസം.</i></p>");
    assert_eq!((e.past.len(), e.words), (1, 2));
    // A whole letter goes at once, as in a text file.
    e.apply(Action::Edit(Edit::Backspace));
    assert!(html(&e).contains("ശ്വാസോച്ഛ്വാ."));
    e.undo();
    e.undo();
    assert_eq!(html(&e), "<p><i>കൃത്രിമ .</i></p>");
}
// The page with one footnote that is number 12.
fn twelfth() -> Editor {
    let mut e = styled(&format!("<p>wwwwww</p><p>a{FOOTNOTE}b</p><p>wwwwww</p>"));
    e.number(11);
    assert_eq!(e.text(), "wwwwww\na¹²b\nwwwwww");
    e
}
const LEFT: (usize, usize) = (1, 1);
const RIGHT: (usize, usize) = (1, "a¹²".len());
#[test]
fn the_caret_never_stands_in_a_number() {
    let mut e = twelfth();
    let go = |e: &mut Editor, from, action: Action| {
        select(e, from, from);
        e.apply(action);
        caret(e)
    };
    assert_eq!(go(&mut e, LEFT, Action::Move(Motion::Right)), RIGHT);
    assert_eq!(go(&mut e, RIGHT, Action::Move(Motion::Left)), LEFT);
    assert_eq!(e.cursor().position.column, 1);
    e.apply(Action::Move(Motion::Right));
    assert_eq!(e.cursor().position.column, "a†".len());
    // Shift takes the whole number too, in both directions.
    let whole = ((1, 1), (1, "a†".len()));
    assert_eq!(go(&mut e, LEFT, Action::Select(Motion::Right)), RIGHT);
    assert_eq!(e.selected(), whole);
    assert_eq!(e.content.selection().unwrap(), "¹²");
    assert_eq!(go(&mut e, RIGHT, Action::Select(Motion::Left)), LEFT);
    assert_eq!(e.selected(), whole);
    // From every place above and below, and for a click anywhere on the line.
    let inside = |(line, column)| line == 1 && LEFT.1 < column && column < RIGHT.1;
    for column in 0..=6 {
        let down = go(&mut e, (0, column), Action::Move(Motion::Down));
        let up = go(&mut e, (2, column), Action::Move(Motion::Up));
        assert!(!inside(down) && !inside(up), "{column}: {down:?} {up:?}");
        assert!(down.0 == 1 && up.0 == 1);
    }
    // Over a word with the mouse, half a number is never taken.
    for x in 0..80_u8 {
        let point = iced::Point::new(f32::from(x), 26.);
        for action in [
            Action::Click(point),
            Action::SelectWord,
            Action::Drag(point),
        ] {
            e.apply(action);
            assert!(!inside(caret(&e)), "{x}: {:?}", caret(&e));
            let ((_, from), (_, to)) = e.range();
            assert!(!inside((1, from)) && !inside((1, to)), "{x}");
        }
    }
}
#[test]
fn words_beside_a_number_are_written_beside_its_mark() {
    let mut e = twelfth();
    select(&mut e, RIGHT, RIGHT);
    commit(&mut e, "മഴ");
    select(&mut e, LEFT, LEFT);
    commit(&mut e, "x");
    assert_eq!(
        html(&e).split("<p>").nth(2).unwrap(),
        format!("ax{FOOTNOTE}മഴb</p>")
    );
    assert_eq!(e.text(), "wwwwww\nax¹²മഴb\nwwwwww");
    // The number itself still stays.
    let before = html(&e);
    let left = (1, "ax".len());
    select(&mut e, left, left);
    assert!(!e.apply(Action::Edit(Edit::Delete)));
    let right = (1, "ax¹²".len());
    select(&mut e, right, right);
    assert!(!e.apply(Action::Edit(Edit::Backspace)));
    assert_eq!(html(&e), before);
    e.undo();
    e.undo();
    assert_eq!(
        (e.text(), caret(&e)),
        ("wwwwww\na¹²b\nwwwwww".into(), RIGHT)
    );
}
#[test]
fn the_tenth_footnote_moves_no_caret() {
    let nine = format!("<p>{}de</p>", format!("c{FOOTNOTE}").repeat(9));
    let ten = format!("<p>{}de</p>", format!("c{FOOTNOTE}").repeat(10));
    let mut e = styled(&nine);
    let place = |marks: usize| Position {
        line: 0,
        column: marks * "c†".len() + 1,
    };
    let at = |marks| Cursor {
        position: place(marks),
        selection: None,
    };
    let letters = |e: &Editor| {
        let text = e.text();
        let (left, right) = text.split_at(caret(e).1);
        (left.ends_with('d'), right.to_owned())
    };
    e.move_to(at(9));
    assert_eq!(letters(&e), (true, "e".into()));
    for (html, marks) in [(&ten, 10), (&nine, 9), (&ten, 10)] {
        e.become_chapter(Chapter::parse(html).unwrap(), at(marks));
        assert_eq!(letters(&e), (true, "e".into()));
        assert_eq!(e.text().contains("⁹c¹⁰"), marks == 10);
    }
    // Later chapters get wider numbers, and a selection stays on its words.
    let end = caret(&e);
    select(&mut e, (0, 0), end);
    e.number(95);
    assert_eq!(letters(&e), (true, "e".into()));
    assert!(e.content.selection().unwrap().ends_with("c¹⁰⁵d"));
    e.move_to(at(9));
    assert_eq!(e.text().split_at(caret(&e).1).1, "¹⁰⁵de");
}
