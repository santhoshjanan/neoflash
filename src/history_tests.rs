use super::*;
use crate::stickies;

fn page(text: &str) -> Chapter {
    Chapter::parse(&format!("<p>{text}</p>")).unwrap()
}
fn typed(id: &str, before: &str, after: &str) -> Step {
    let at = |id: &str| Caret {
        id: id.into(),
        cursor: None,
    };
    Step {
        notes: Vec::new(),
        chapters: vec![(id.into(), Some(page(before)), Some(page(after)))],
        edits: Vec::new(),
        back: Vec::new(),
        from: at(id),
        to: at(id),
        darlings: Vec::new(),
        darlings_back: Vec::new(),
        stickies: Vec::new(),
        stickies_back: Vec::new(),
        credit: Vec::new(),
        sprint: None,
        unit: Unit::Words,
    }
}
fn title(old: &str, new: &str) -> Step {
    let edit = |title: &str| ListEdit::Title {
        id: "a".into(),
        title: title.into(),
    };
    Step {
        notes: Vec::new(),
        chapters: Vec::new(),
        edits: vec![edit(new)],
        back: vec![edit(old)],
        ..typed("a", "", "")
    }
}
#[test]
fn a_step_is_undone_and_redone_in_order() {
    let mut all = History::default();
    assert!(!all.can(true) && !all.can(false) && all.next(true).is_none());
    all.add(typed("a", "", "one"));
    all.add(title("", "One"));
    let back = all.next(true).unwrap();
    assert_eq!(
        (&back.edits, &back.back),
        (&title("", "One").back, &title("", "One").edits)
    );
    // Asking changes nothing until the step was really applied.
    assert_eq!(all.next(true).unwrap(), back);
    all.moved(true);
    assert_eq!(all.next(true).unwrap(), typed("a", "one", ""));
    all.moved(true);
    assert!(!all.can(true) && all.can(false));
    assert_eq!(all.next(false).unwrap(), typed("a", "", "one"));
    all.moved(false);
    assert_eq!(all.next(false).unwrap(), title("", "One"));
    assert_eq!(all.chapters().collect::<Vec<_>>(), ["a"]);
    all.add(typed("b", "", "x"));
    assert!(!all.can(false), "a new edit ends redo");
    all.clear();
    assert!(!all.can(true));
}
#[test]
fn merged_steps_are_undone_together() {
    let mut all = History::default();
    all.add(typed("a", "", "one"));
    all.merge(typed("a", "one", "two"));
    assert_eq!(all.next(true).unwrap(), typed("a", "two", ""));
    all.merge(title("", "O"));
    all.merge(title("O", "One"));
    assert_eq!(all.next(true).unwrap(), title("One", ""));
    all.merge(typed("b", "", "x"));
    assert_eq!(all.next(true).unwrap(), typed("b", "x", ""));
}
#[test]
fn the_history_stays_within_its_limits() {
    let mut all = History::default();
    for i in 0..1_200 {
        all.add(typed("a", &i.to_string(), &(i + 1).to_string()));
    }
    assert_eq!(all.done.len(), 1_000);
    assert_eq!(all.next(true).unwrap(), typed("a", "1200", "1199"));
    let long = "മഴ ".repeat(300_000);
    for _ in 0..5 {
        all.add(typed("a", &long, ""));
    }
    let total: usize = all.done.iter().map(|(_, weight)| weight).sum();
    assert!(total <= 8_000_000 && all.done.len() < 5, "{total}");
    // What both sides share is counted once for each step, not as text.
    let mut chapter = Chapter::parse(&format!("<p>{long}</p><p>x</p>")).unwrap();
    let before = chapter.clone();
    chapter.replace((1, 0), (1, 0), "y").unwrap();
    assert!(chapter.weight(Some(&before)) < 200);
}
#[test]
fn steps_that_merge_add_up_what_they_earned() {
    let step = |credit: Vec<(i64, i64)>| Step {
        notes: Vec::new(),
        credit,
        ..typed("a", "", "x")
    };
    let mut history = History::default();
    history.add(step(vec![(1, 2)]));
    history.merge(step(vec![(1, 3), (2, -1)]));
    assert_eq!(history.next(true).unwrap().credit, [(1, -5), (2, 1)]);
    history.moved(true);
    assert_eq!(history.next(false).unwrap().credit, [(1, 5), (2, -1)]);
}
#[test]
fn steps_that_merge_add_up_what_they_earned_in_a_sprint() {
    let merged = |last, next| {
        let step = |sprint| Step {
            notes: Vec::new(),
            sprint,
            ..typed("a", "", "x")
        };
        let mut history = History::default();
        history.add(step(last));
        history.merge(step(next));
        history.next(true).unwrap().sprint
    };
    assert_eq!(merged(Some((1, 2)), Some((1, 3))), Some((1, -5)));
    assert_eq!(merged(Some((1, 2)), Some((2, 3))), Some((2, -3)));
    assert_eq!(merged(Some((1, 2)), None), Some((1, -2)));
    assert_eq!(merged(None, Some((2, 3))), Some((2, -3)));
}
#[test]
fn steps_in_different_units_stay_apart() {
    let mut all = History::default();
    all.add(typed("a", "", "one"));
    all.merge(Step {
        notes: Vec::new(),
        unit: Unit::Characters,
        ..typed("a", "one", "one two")
    });
    assert_eq!(all.next(true).unwrap().chapters[0].2, Some(page("one")));
}
#[test]
fn a_step_turns_its_sticky_notes() {
    let put = stickies::Edit::Put {
        at: 0,
        sticky: stickies::Sticky::new("s-1", "a"),
    };
    let drop = stickies::Edit::Drop { id: "s-1".into() };
    let step = Step {
        stickies: vec![put.clone()],
        stickies_back: vec![drop.clone()],
        ..typed("a", "One", "Two")
    };
    let turned = step.clone().turned();
    assert_eq!(
        (turned.stickies, turned.stickies_back),
        (vec![drop], vec![put])
    );
    // It is not joined with the typing before it.
    let mut all = History::default();
    all.add(typed("a", "", "One"));
    all.merge(step);
    all.made(true, all.next(true).unwrap());
    assert!(all.can(true));
}
