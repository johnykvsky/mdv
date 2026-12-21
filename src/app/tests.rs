use std::path::PathBuf;

use egui::{Color32, Id};
use egui_commonmark::{CommonMarkCache, CommonMarkViewer};

use super::overlays::format_file_size;
use super::search::find_case_insensitive_matches;
use super::*;
use crate::watcher::FileUpdate;

#[test]
fn test_view_mode_toggle() {
    let mut app = MdvApp {
        current_file: Some(FileData {
            path: None,
            filename: "test.md".to_string(),
            content: "# Hello\nWorld\n".to_string(),
        }),
        current_scroll_ratio: 0.5,
        max_scroll_offset: 100.0,
        ..Default::default()
    };

    app.toggle_view();
    assert_eq!(app.view_mode, ViewMode::Source);
    assert_eq!(app.pending_scroll_ratio, Some(0.5));

    app.toggle_view();
    assert_eq!(app.view_mode, ViewMode::Preview);
    assert_eq!(app.pending_scroll_ratio, Some(0.5));
}

#[test]
fn test_selected_text_slice() {
    let text = "Line 1\nLine 2\nLine 3\n";
    let range =
        egui::text::CCursorRange::two(egui::text::CCursor::new(7), egui::text::CCursor::new(13));
    let selected = range.slice_str(text);
    assert_eq!(selected, "Line 2");
}

#[test]
fn test_word_wrap_toggle() {
    let mut app = MdvApp {
        view_mode: ViewMode::Source,
        ..Default::default()
    };

    assert!(app.word_wrap);
    app.toggle_word_wrap();
    assert!(!app.word_wrap);
    assert_eq!(
        app.toast.as_ref().map(|t| t.0.as_str()),
        Some("Word Wrap: OFF")
    );
    app.toggle_word_wrap();
    assert!(app.word_wrap);
    assert_eq!(
        app.toast.as_ref().map(|t| t.0.as_str()),
        Some("Word Wrap: ON")
    );
}

#[test]
fn test_format_file_size() {
    assert_eq!(format_file_size(0), "0 B");
    assert_eq!(format_file_size(512), "512 B");
    assert_eq!(format_file_size(1024), "1.0 KB");
    assert_eq!(format_file_size(1536), "1.5 KB");
    assert_eq!(format_file_size(1048576), "1.0 MB");
    assert_eq!(format_file_size(2621440), "2.5 MB");
}

#[test]
fn test_handle_anchor_click() {
    let mut app = MdvApp::default();

    let ctx = egui::Context::default();
    app.handle_link_click("#1-czym-jest-rodzina-systemow-xflow", &ctx);
    assert!(app.toast.is_none());
}

#[test]
fn test_anchor_scroll_navigation() {
    let doc = r#"
# Title

[Go to section 2](#2-sekcja-druga)

## 1. Sekcja pierwsza

Tresc 1...

## 2. Sekcja druga

Tresc 2...
"#;
    let mut cache = CommonMarkCache::default();
    cache.scroll_to_heading(&Id::NULL, Some("2-sekcja-druga".to_string()));

    let ctx = egui::Context::default();
    let output = ctx.run_ui(egui::RawInput::default(), |ui| {
        egui::ScrollArea::vertical().show(ui, |ui| {
            CommonMarkViewer::new()
                .enable_scroll_to_heading(true)
                .show(ui, &mut cache, doc);
        });
    });
    output.drop_without_applying_deltas();
}

#[test]
fn test_find_case_insensitive_matches() {
    let text = "Rust is fast. Pure RUST reader. You should learn rust today.";
    let matches = find_case_insensitive_matches(text, "rust");
    assert_eq!(matches.len(), 3);
    assert_eq!(&text[matches[0].clone()], "Rust");
    assert_eq!(&text[matches[1].clone()], "RUST");
    assert_eq!(&text[matches[2].clone()], "rust");

    // Unicode / Polish letters
    let pl_text = "Żółw i ŻÓŁW idą drogą.";
    let pl_matches = find_case_insensitive_matches(pl_text, "żółw");
    assert_eq!(pl_matches.len(), 2);
    assert_eq!(&pl_text[pl_matches[0].clone()], "Żółw");
    assert_eq!(&pl_text[pl_matches[1].clone()], "ŻÓŁW");

    // Non-overlapping check
    let repeated = "aaaa";
    let rep_matches = find_case_insensitive_matches(repeated, "aa");
    assert_eq!(rep_matches.len(), 2);
    assert_eq!(rep_matches[0], 0..2);
    assert_eq!(rep_matches[1], 2..4);

    // Empty cases
    assert!(find_case_insensitive_matches(text, "").is_empty());
    assert!(find_case_insensitive_matches("", "rust").is_empty());
}

#[test]
fn test_search_reset_on_view_toggle() {
    let mut app = MdvApp {
        current_file: Some(FileData {
            path: None,
            filename: "doc.md".to_string(),
            content: "Sample text with search target".to_string(),
        }),
        max_scroll_offset: 100.0,
        ..Default::default()
    };

    app.search_state.is_open = true;
    app.search_state.query = "target".to_string();
    app.perform_search();
    assert_eq!(app.search_state.total_matches, 1);
    assert_eq!(app.search_state.active_index, 1);

    // Toggle to Source mode -> search must reset automatically
    app.toggle_view();
    assert_eq!(app.view_mode, ViewMode::Source);
    assert!(!app.search_state.is_open);
    assert_eq!(app.search_state.query, "");
    assert_eq!(app.search_state.total_matches, 0);
    assert_eq!(app.search_state.active_index, 0);

    // Search in Source mode
    app.search_state.is_open = true;
    app.search_state.query = "sample".to_string();
    app.perform_search();
    assert_eq!(app.search_state.total_matches, 1);
    assert_eq!(app.search_state.active_index, 1);

    // Toggle back to Preview mode -> search resets automatically again
    app.toggle_view();
    assert_eq!(app.view_mode, ViewMode::Preview);
    assert!(!app.search_state.is_open);
    assert_eq!(app.search_state.query, "");
    assert_eq!(app.search_state.total_matches, 0);
}

#[test]
fn test_history_navigation_stack() {
    let mut app = MdvApp {
        current_file: Some(FileData {
            path: None,
            filename: "docA.md".to_string(),
            content: "# Doc A".to_string(),
        }),
        current_scroll_ratio: 0.25,
        current_scroll_offset: 25.0,
        max_scroll_offset: 100.0,
        ..Default::default()
    };

    let ctx = egui::Context::default();

    // 1. Initially on Doc A, history is empty
    assert!(app.history.is_empty());

    // 2. Navigate to Doc B
    app.push_history();
    app.current_file = Some(FileData {
        path: None,
        filename: "docB.md".to_string(),
        content: "# Doc B".to_string(),
    });
    app.current_scroll_ratio = 0.5;
    assert_eq!(app.history.len(), 1);
    assert_eq!(app.history[0].filename, "docA.md");
    assert_eq!(app.history[0].scroll_ratio, 0.25);

    // 3. Navigate to Doc C
    app.push_history();
    app.current_file = Some(FileData {
        path: None,
        filename: "docC.md".to_string(),
        content: "# Doc C".to_string(),
    });
    app.current_scroll_ratio = 0.75;
    assert_eq!(app.history.len(), 2);
    assert_eq!(app.history[1].filename, "docB.md");

    // 4. Press Back -> should return to Doc B and restore scroll ratio 0.5
    assert!(app.go_back(&ctx));
    assert_eq!(
        app.current_file.as_ref().map(|f| f.filename.as_str()),
        Some("docB.md")
    );
    assert_eq!(app.pending_scroll_ratio, Some(0.5));
    assert_eq!(
        app.toast.as_ref().map(|t| t.0.as_str()),
        Some("Returned to docB.md")
    );
    assert_eq!(app.history.len(), 1);

    // 5. Press Back again -> should return to Doc A and restore scroll ratio 0.25
    assert!(app.go_back(&ctx));
    assert_eq!(
        app.current_file.as_ref().map(|f| f.filename.as_str()),
        Some("docA.md")
    );
    assert_eq!(app.pending_scroll_ratio, Some(0.25));
    assert_eq!(
        app.toast.as_ref().map(|t| t.0.as_str()),
        Some("Returned to docA.md")
    );
    assert!(app.history.is_empty());

    // 6. Press Back on empty history -> should return false and notify
    assert!(!app.go_back(&ctx));
    assert_eq!(
        app.toast.as_ref().map(|t| t.0.as_str()),
        Some("No previous document in history")
    );
}

#[test]
fn test_dark_visuals_code_bg_contrast() {
    let dark = MdvApp::dark_visuals();
    assert_eq!(dark.code.bg_color, Color32::from_rgb(36, 38, 46));
    assert!(dark.dark_mode);

    let light = MdvApp::light_visuals();
    assert!(!light.dark_mode);
}

/// A fresh directory for tests that need real files.
fn test_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("mdv-test-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.canonicalize().unwrap()
}

/// Renders the document panel headlessly for a few frames.
fn render_frames(app: &mut MdvApp, ctx: &egui::Context, frames: usize) {
    for frame in 0..frames {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 600.0),
            )),
            time: Some(frame as f64 * 0.1),
            ..Default::default()
        };
        ctx.run_ui(input, |ui| {
            let ctx = ui.ctx().clone();
            app.render_document(ui, &ctx);
        })
        .drop_without_applying_deltas();
    }
}

#[test]
fn test_reload_during_source_search_refreshes_matches() {
    let path = PathBuf::from("/virtual/doc.md");
    let mut app = MdvApp {
        current_file: Some(FileData {
            path: Some(path.clone()),
            filename: "doc.md".to_string(),
            content: "abc target and target".to_string(),
        }),
        view_mode: ViewMode::Source,
        ..Default::default()
    };
    app.search_state.is_open = true;
    app.search_state.query = "target".to_string();
    app.perform_search();
    app.navigate_search_match(1);
    app.search_state.should_scroll_source = false;

    // The old byte offsets now fall inside multi-byte characters.
    let content = "żżżżżżżżżżżż target and target".to_string();
    app.apply_file_update(FileUpdate {
        path,
        content: content.clone(),
    });

    for range in &app.search_state.matches_source {
        assert_eq!(&content[range.clone()], "target");
    }
    assert_eq!(app.search_state.total_matches, 2);
    assert_eq!(app.search_state.active_index, 2, "selected match is kept");
    assert!(
        !app.search_state.should_scroll_source,
        "reload must not move the view"
    );
    render_frames(&mut app, &egui::Context::default(), 2);
}

#[test]
fn test_reload_during_preview_search_updates_count() {
    let path = PathBuf::from("/virtual/doc.md");
    let mut app = MdvApp {
        current_file: Some(FileData {
            path: Some(path.clone()),
            filename: "doc.md".to_string(),
            content: "target".to_string(),
        }),
        ..Default::default()
    };
    app.search_state.is_open = true;
    app.search_state.query = "target".to_string();
    app.perform_search();

    app.apply_file_update(FileUpdate {
        path,
        content: "żż target target target".to_string(),
    });

    assert_eq!(app.search_state.total_matches, 3);
}

#[test]
fn test_update_for_same_filename_elsewhere_is_ignored() {
    let mut app = MdvApp {
        current_file: Some(FileData {
            path: Some(PathBuf::from("/b/README.md")),
            filename: "README.md".to_string(),
            content: "B".to_string(),
        }),
        ..Default::default()
    };

    app.apply_file_update(FileUpdate {
        path: PathBuf::from("/a/README.md"),
        content: "A".to_string(),
    });

    assert_eq!(app.current_file.unwrap().content, "B");
}

#[test]
fn test_link_to_heading_in_other_file_scrolls_there() {
    let dir = test_dir("anchor");
    std::fs::write(dir.join("a.md"), "# A\n").unwrap();
    let filler = "paragraph\n\n".repeat(100);
    std::fs::write(
        dir.join("b.md"),
        format!("# B\n\n{filler}## Target\n\n{filler}"),
    )
    .unwrap();
    let ctx = egui::Context::default();
    let mut app = MdvApp::default();
    app.load_file(&dir.join("a.md"), &ctx).unwrap();

    app.handle_link_click("b.md#target", &ctx);
    render_frames(&mut app, &ctx, 20);

    assert!(
        app.current_scroll_offset > 500.0,
        "offset: {}",
        app.current_scroll_offset
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn test_failed_open_keeps_document_and_reports_error() {
    let dir = test_dir("unreadable");
    std::fs::write(dir.join("a.md"), "# A\n").unwrap();
    std::fs::write(dir.join("binary.md"), [0xff, 0xfe, 0x00]).unwrap();
    let ctx = egui::Context::default();
    let mut app = MdvApp::default();
    app.load_file(&dir.join("a.md"), &ctx).unwrap();

    app.handle_link_click("binary.md", &ctx);

    assert_eq!(app.current_file.as_ref().unwrap().filename, "a.md");
    assert!(app.history.is_empty());
    assert!(app.toast.as_ref().unwrap().0.starts_with("Failed to read"));
    std::fs::remove_dir_all(dir).unwrap();
}
