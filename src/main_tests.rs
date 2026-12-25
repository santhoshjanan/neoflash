use super::*;

const SAMPLE: &str = "മഴ പെയ്യുന്ന ഒരു രാത്രിയായിരുന്നു അത്.\nജനാലയ്ക്കപ്പുറം ഇരുട്ട് പരന്നുകിടന്നു.\n\nShe opened the letter and read, “പ്രിയപ്പെട്ട മേരി,”\n\n“നീ എന്നെ ഓർക്കുന്നുണ്ടോ?”\n\nകേരളം   സ്വാതന്ത്ര്യം   ക്ഷ   ജ്ഞ   ൺ ൻ ർ ൽ ൾ ൿ";

#[test]
fn malayalam_commit_in_a_sentence_survives_undo_redo_and_reopen() {
    use text_editor::{Action, Edit, Motion};
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("phonetic.txt");
    let before = "കൃത്രിമ .";
    let after = "കൃത്രിമ ശ്വാസോച്ഛ്വാസം.";
    std::fs::write(&path, before).unwrap();
    let mut app = App::default();
    app.file(Msg::Open, |_| Some(path.clone())).unwrap();
    for motion in [Motion::DocumentEnd, Motion::Left] {
        let _ = app.update(Msg::Edit(Action::Move(motion)));
    }

    // Iced delivers an IME commit as one Paste action. Candidate selection
    // and composition before that point require a real keyboard check.
    let word = "ശ്വാസോച്ഛ്വാസം".to_owned();
    let _ = app.update(Msg::Edit(Action::Edit(Edit::Paste(word.into()))));
    assert_eq!(app.editor.text(), after);
    assert_eq!(app.editor.words, 2);
    assert!(app.dirty);
    let _ = app.update(Msg::Undo);
    assert_eq!(app.editor.text(), before);
    assert!(!app.dirty);
    let _ = app.update(Msg::Redo);
    assert_eq!(app.editor.text(), after);
    let _ = app.update(Msg::Save);
    assert!(!app.dirty);
    assert_eq!(std::fs::read(&path).unwrap(), after.as_bytes());
    let mut reopened = App::default();
    reopened.file(Msg::Open, |_| Some(path)).unwrap();
    assert_eq!(reopened.editor.text(), after);
    assert_eq!(reopened.editor.words, 2);
}

#[test]
fn undo_to_saved_text_clears_dirty_state() {
    let mut app = App::default();
    let _ = app.update(Msg::Edit(text_editor::Action::Edit(
        text_editor::Edit::Insert('മ'),
    )));
    assert!(app.dirty);
    let _ = app.update(Msg::Undo);
    assert!(!app.dirty);
    let _ = app.update(Msg::Redo);
    assert!(app.dirty);
}
#[test]
fn the_page_offers_no_sample() {
    let mut app = App::default();
    let _ = app.update(Msg::New);
    let shown = studio::tests::drawn(&app);
    assert!(shown.iter().any(|line| line == "UTF-8"), "{shown:?}");
    assert!(
        !shown.iter().any(|line| line.contains("sample")),
        "{shown:?}"
    );
    // One dot, between the name and the save state, and none before the words.
    let dots = shown.iter().filter(|line| *line == "·").count();
    assert_eq!(dots, 1, "{shown:?}");
}
#[test]
fn shortcuts_respect_shift_and_altgr() {
    use keyboard::{
        Key, Modifiers as M,
        key::{Code, Physical},
    };
    use text_editor::Binding::Custom;
    let press = |c: &str, modifiers| {
        binding(text_editor::KeyPress {
            key: Key::Character(c.into()),
            modified_key: Key::Character(c.into()),
            modifiers,
            physical_key: Physical::Code(Code::KeyS),
            text: None,
            status: text_editor::Status::Focused { is_hovered: true },
        })
    };
    let cmd = M::COMMAND;
    assert!(matches!(press("s", cmd), Some(Custom(Msg::Save))));
    assert!(matches!(
        press("s", cmd | M::SHIFT),
        Some(Custom(Msg::SaveAs))
    ));
    assert!(matches!(press("n", cmd), Some(Custom(Msg::New))));
    assert!(matches!(press("o", cmd), Some(Custom(Msg::Open))));
    assert!(matches!(press("z", cmd), Some(Custom(Msg::Undo))));
    assert!(matches!(
        press("z", cmd | M::SHIFT),
        Some(Custom(Msg::Redo))
    ));
    assert!(matches!(press("y", cmd), Some(Custom(Msg::Redo))));
    assert!(!matches!(press("s", cmd | M::ALT), Some(Custom(_))));
    assert!(!matches!(press("a", cmd), Some(Custom(_))));
}
#[test]
fn editor_controls_keep_changes_until_saved() {
    let (mut app, _) = App::boot();
    let _ = app.view();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chapter.txt");
    app.doc.save(&path, "").unwrap();
    let _ = app.update(Msg::Edit(text_editor::Action::Edit(
        text_editor::Edit::Paste(SAMPLE.to_owned().into()),
    )));
    let _ = app.update(Msg::Size(28));
    let _ = app.update(Msg::Font("Nirmala UI"));
    let _ = app.view();
    assert!(app.dirty && app.editor.can_undo());
    assert_eq!(app.size, 28);
    assert_eq!(app.font, "Nirmala UI");
    let _ = app.update(Msg::Save);
    let _ = app.view();
    assert!(!app.dirty);
    assert_eq!(Document::open(&path).unwrap().text, SAMPLE);
    let _ = app.update(Msg::New);
    assert!(app.doc.path.is_none() && app.editor.text().is_empty());
    assert!(!app.editor.can_undo());
    let _ = app.update(Msg::Close);
}
#[test]
fn cancelled_dialog_and_invalid_open_keep_existing_text() {
    let (mut app, _) = App::boot();
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("one.txt");
    std::fs::write(&p, SAMPLE).unwrap();
    app.file(Msg::Open, |_| Some(p.clone())).unwrap();
    assert_eq!(app.editor.text(), SAMPLE);
    app.file(Msg::Open, |_| None).unwrap();
    app.file(Msg::SaveAs, |_| None).unwrap();
    assert!(
        app.file(Msg::Open, |_| Some(dir.path().join("absent")))
            .is_err()
    );
    assert_eq!(app.editor.text(), SAMPLE);
    assert_eq!(app.doc.path.as_ref(), Some(&p));
    let copy = dir.path().join("copy.txt");
    app.file(Msg::SaveAs, |_| Some(copy.clone())).unwrap();
    assert_eq!(std::fs::read_to_string(copy).unwrap(), SAMPLE);
}
#[test]
fn native_close_is_routed_through_the_unsaved_changes_guard() {
    use iced::Program;
    let app = application();
    let settings = Program::window(&app).unwrap();
    assert!(!settings.exit_on_close_request);
    let (state, _) = app.boot();
    assert!(!state.dirty);
    assert!(Program::title(&app, &state, window::Id::unique()).contains("NeoFlash"));
    let _requests = Program::subscription(&app, &state);
}
#[test]
fn cancelled_discard_protects_every_document_switch() {
    let mut app = App::default();
    shelf::tests::type_in(&mut app, SAMPLE);
    for msg in [Msg::New, Msg::Open, Msg::Close] {
        let mut asked = false;
        let _ = app.update_with_confirmation(msg, || {
            asked = true;
            false
        });
        assert!(asked && app.dirty);
        assert_eq!(app.editor.text(), SAMPLE);
    }
    let _ = app.update_with_confirmation(Msg::New, || true);
    assert!(!app.dirty && app.editor.text().is_empty());
}
#[test]
fn manuscript_is_readable_on_paper_and_selection() {
    let style = draft_style(&Theme::Light, text_editor::Status::Active);
    let luminance = |color: Color| {
        let [r, g, b, _] = color.into_linear();
        r * 0.2126 + g * 0.7152 + b * 0.0722
    };
    assert_eq!(style.background, Background::Color(palette(false).page));
    for bg in [palette(false).page, style.selection] {
        assert!((luminance(bg) + 0.05) / (luminance(style.value) + 0.05) > 7.0);
    }
}
fn type_phrase(app: &mut App, s: &str) {
    let _ = app.update(Msg::Edit(text_editor::Action::Edit(
        text_editor::Edit::Paste(s.to_string().into()),
    )));
}
#[test]
fn quiet_period_resets_then_saves_named_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book.txt");
    let mut app = App::resume(dir.path()).unwrap();
    app.doc.save(&path, "").unwrap();
    type_phrase(&mut app, "Hello ");
    let first = app.due.unwrap();
    type_phrase(&mut app, "മഴ");
    let end = app.due.unwrap();
    assert!(end >= first);
    let _ = app.tick(end - Duration::from_millis(1));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "");
    let _ = app.tick(end);
    assert!(!app.dirty);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "Hello മഴ");
    assert!(app.due.is_none());
    assert!(app.store.as_ref().unwrap().read().unwrap().is_none());
}
#[test]
fn idle_checkpoint_then_immediate_close_restores_latest_text_and_caret() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = App::resume(dir.path()).unwrap();
    type_phrase(&mut app, "മഴ");
    let _ = app.tick(app.due.unwrap());
    assert!(app.dirty);
    let draft = app.store.as_ref().unwrap().read().unwrap();
    assert!(matches!(draft, Some(Draft::Text { text, .. }) if text == "മഴ"));
    type_phrase(&mut app, " tonight");
    let _ = app.update(Msg::Edit(text_editor::Action::Move(
        text_editor::Motion::Left,
    )));
    let caret = app.editor.content.cursor().position;
    let _ = app.update_with_confirmation(Msg::Close, || panic!("should resume silently"));
    drop(app);
    let mut app = App::resume(dir.path()).unwrap();
    assert_eq!(app.editor.text(), "മഴ tonight");
    assert_eq!(app.editor.content.cursor().position, caret);
    assert!(app.dirty);
    let _ = app.update_with_confirmation(Msg::New, || true);
    drop(app);
    assert!(!App::resume(dir.path()).unwrap().dirty);
}
#[test]
fn external_change_preserves_both_versions_on_restart() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("draft.txt");
    let mut app = App::resume(dir.path()).unwrap();
    app.doc.save(&path, "").unwrap();
    type_phrase(&mut app, "my draft");
    std::fs::write(&path, "external").unwrap();
    let _ = app.tick(app.due.unwrap());
    assert!(app.dirty);
    assert!(app.status().contains("Save as"));
    drop(app);
    let app = App::resume(dir.path()).unwrap();
    assert_eq!(app.editor.text(), "my draft");
    assert!(app.doc.path.is_none());
    assert_eq!(std::fs::read_to_string(path).unwrap(), "external");
}
#[test]
fn failed_recovery_keeps_the_window_and_draft() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = App::resume(dir.path()).unwrap();
    std::fs::create_dir(dir.path().join("draft.nf")).unwrap();
    type_phrase(&mut app, "still here");
    let _ = app.update(Msg::Close);
    assert!(app.dirty);
    assert!(app.status().contains("failed"));
    assert_eq!(app.editor.text(), "still here");
    let _ = app.update(Msg::Undo);
    assert!(app.status().contains("Old recovery"));
}
#[test]
fn undo_to_blank_and_manual_save_cancel_old_timer() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = App::resume(dir.path()).unwrap();
    type_phrase(&mut app, "draft");
    let _ = app.tick(app.due.unwrap());
    let _ = app.update(Msg::Undo);
    assert!(app.store.as_ref().unwrap().read().unwrap().is_none());
    let _ = app.update(Msg::Redo);
    let path = dir.path().join("test.txt");
    app.file(Msg::SaveAs, |_| Some(path.clone())).unwrap();
    let _ = app.update(Msg::Wake);
    assert_eq!(std::fs::read_to_string(path).unwrap(), "draft");
    assert!(app.store.as_ref().unwrap().read().unwrap().is_none());
}
#[test]
fn real_timer_commits_before_forced_termination() {
    use iced::futures::{StreamExt, executor::block_on};
    const KEY: &str = "NEOFLASH_TEST_CHILD_DIR";
    if let Some(root) = std::env::var_os(KEY) {
        let dir = Path::new(&root);
        let mut app = App::resume(dir).unwrap();
        let task = app.update(Msg::Edit(text_editor::Action::Edit(
            text_editor::Edit::Paste("Hello മഴ".to_owned().into()),
        )));
        let mut stream = iced_runtime::task::into_stream(task).unwrap();
        let Some(iced_runtime::Action::Output(msg)) = block_on(stream.next()) else {
            panic!("expected timer")
        };
        let _ = app.update(msg);
        assert_eq!(app.status(), "Draft saved locally");
        std::fs::write(dir.join("ready"), "").unwrap();
        std::thread::sleep(Duration::from_secs(15));
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "tests::real_timer_commits_before_forced_termination",
        ])
        .env(KEY, dir.path())
        .env("LLVM_PROFILE_FILE", dir.path().join("child.profraw"))
        .spawn()
        .unwrap();
    let start = Instant::now();
    while !dir.path().join("ready").exists() && start.elapsed() < Duration::from_secs(10) {
        if child.try_wait().unwrap().is_some() {
            panic!("child exited early")
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    child.kill().unwrap();
    child.wait().unwrap();
    assert!(start.elapsed() >= Duration::from_secs(2));
    assert!(dir.path().join("ready").exists());
    let app = App::resume(dir.path()).unwrap();
    assert_eq!(app.editor.text(), "Hello മഴ");
}
#[test]
fn continuous_typing_has_a_checkpoint_deadline() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = App::resume(dir.path()).unwrap();
    type_phrase(&mut app, "first");
    let limit = app.limit.unwrap();
    app.limit = Some(Instant::now());
    type_phrase(&mut app, "second");
    assert!(app.due.unwrap() < limit);
    assert_eq!(app.due, app.limit);
    let _ = app.update(Msg::Wake);
    assert_eq!(app.status(), "Draft saved locally");
    assert!(app.limit.is_none());
}
#[test]
fn changing_script_fonts_keeps_cursor_history_and_recovery_independent() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = App::resume(dir.path()).unwrap();
    type_phrase(&mut app, "Hello മഴ");
    let caret = app.editor.content.cursor().position;
    let due = app.due;
    let _ = app.update(Msg::Indic("Nirmala UI"));
    assert_eq!(app.font, "Georgia");
    let _ = app.update(Msg::Font("Segoe UI"));
    let _ = app.update(Msg::Size(28));
    assert_eq!(app.indic, "Nirmala UI");
    assert_eq!(app.editor.content.cursor().position, caret);
    assert_eq!(app.due, due);
    assert_eq!(app.editor.words, 2);
    let _ = app.update(Msg::Undo);
    assert!(!app.dirty);
    drop(app);
    let app = App::resume(dir.path()).unwrap();
    assert_eq!(
        (app.font, app.indic, app.size),
        ("Segoe UI", "Nirmala UI", 28)
    );
    assert!(!app.dirty);
}
#[test]
fn independent_sizes_migrate_and_preserve_a_clean_draft() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("typography.cfg"), "Georgia\nRachana\n24\n").unwrap();
    let path = dir.path().join("mixed.txt");
    std::fs::write(&path, "Hello മഴ").unwrap();
    let mut app = App::resume(dir.path()).unwrap();
    assert_eq!((app.size, app.indic_size), (24, 24));
    app.file(Msg::Open, |_| Some(path.clone())).unwrap();
    let _ = app.update(Msg::IndicSize(32));
    assert_eq!((app.size, app.indic_size), (24, 32));
    let _ = app.update(Msg::Size(18));
    let _ = app.view();
    assert!(!app.dirty && app.due.is_none() && !app.editor.can_undo());
    assert_eq!(app.editor.text(), "Hello മഴ");
    drop(app);
    let app = App::resume(dir.path()).unwrap();
    assert_eq!((app.size, app.indic_size), (18, 32));
    assert_eq!(std::fs::read_to_string(path).unwrap(), "Hello മഴ");
}

#[cfg(target_os = "macos")]
#[test]
fn option_and_a_letter_types_on_macos() {
    use keyboard::{
        Key, Modifiers,
        key::{Code, Physical},
    };
    let typed = binding(text_editor::KeyPress {
        key: Key::Character("o".into()),
        modified_key: Key::Character("ø".into()),
        modifiers: Modifiers::ALT,
        physical_key: Physical::Code(Code::KeyO),
        text: Some("ø".into()),
        status: text_editor::Status::Focused { is_hovered: false },
    });
    assert!(matches!(typed, Some(text_editor::Binding::Insert('ø'))));
}
