use std::path::PathBuf;

use egui::{Color32, Id};
use egui_commonmark::{CommonMarkCache, CommonMarkViewer};

use super::overlays::format_file_size;
use super::search::find_case_insensitive_matches;
use super::*;
use crate::watcher::{Change, FileUpdate};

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

/// A context with the app's fonts and colors.
fn app_context() -> egui::Context {
    let ctx = egui::Context::default();
    theme::setup_custom_fonts(&ctx);
    theme::install_palettes(&ctx);
    ctx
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
        change: Change::Content(content.clone()),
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
    render_frames(&mut app, &app_context(), 2);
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
        change: Change::Content("żż target target target".to_string()),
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
        change: Change::Content("A".to_string()),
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
    let ctx = app_context();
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
    let ctx = app_context();
    let mut app = MdvApp::default();
    app.load_file(&dir.join("a.md"), &ctx).unwrap();

    app.handle_link_click("binary.md", &ctx);

    assert_eq!(app.current_file.as_ref().unwrap().filename, "a.md");
    assert!(app.history.is_empty());
    assert!(app.toast.as_ref().unwrap().0.starts_with("Failed to read"));
    std::fs::remove_dir_all(dir).unwrap();
}

/// Runs one frame with keyboard shortcuts, the document and dialogs.
fn run_frame(
    app: &mut MdvApp,
    ctx: &egui::Context,
    time: f64,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(800.0, 600.0),
        )),
        time: Some(time),
        events,
        ..Default::default()
    };
    let mut output = ctx.run_ui(input, |ui| {
        let ctx = ui.ctx().clone();
        app.handle_shortcuts(&ctx);
        app.render_document(ui, &ctx);
        app.render_open_confirmation(&ctx);
        app.render_shortcuts_modal(&ctx);
    });
    output.textures_delta.clear();
    output
}

fn key(key: egui::Key, modifiers: egui::Modifiers) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

fn collect_texts(shape: &egui::Shape, texts: &mut Vec<egui::epaint::TextShape>) {
    match shape {
        egui::Shape::Text(text) => texts.push(text.clone()),
        egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| collect_texts(s, texts)),
        _ => {}
    }
}

/// Text and position of everything visible in the frame.
fn visible_texts(output: &egui::FullOutput) -> Vec<(i32, i32, String)> {
    let mut texts = Vec::new();
    for clipped in &output.shapes {
        let mut found = Vec::new();
        collect_texts(&clipped.shape, &mut found);
        found.retain(|t| t.visual_bounding_rect().intersects(clipped.clip_rect));
        texts.extend(found);
    }
    let mut texts: Vec<_> = texts
        .iter()
        .filter(|t| !t.galley.text().trim().is_empty())
        .map(|t| {
            (
                t.pos.y.round() as i32,
                t.pos.x.round() as i32,
                t.galley.text().to_owned(),
            )
        })
        .collect();
    texts.sort();
    texts
}

fn app_with(content: &str) -> MdvApp {
    MdvApp {
        current_file: Some(FileData {
            path: None,
            filename: "doc.md".to_string(),
            content: content.to_string(),
        }),
        ..Default::default()
    }
}

/// Laying out only the visible part must give the same picture as laying out everything.
fn check_partial_layout(width_mode: WidthMode) {
    let doc = [
        include_str!("../../SAMPLE.md"),
        include_str!("../../README.md"),
    ]
    .join("\n\n")
    // An image that finishes loading during the test would change the height.
    .replace("![Screenshot](mdv.jpg)", "");
    let ctx = app_context();
    let mut app = app_with(&doc);
    app.width_mode = width_mode;
    run_frame(&mut app, &ctx, 0.0, vec![]);
    run_frame(&mut app, &ctx, 0.1, vec![]);
    let height = app.max_scroll_offset;
    assert!(height > 3000.0, "height: {height}");

    for step in 0..=40 {
        let offset = (height * step as f32 / 40.0).round();
        app.pending_scroll_offset = Some(offset);
        let partial = run_frame(&mut app, &ctx, 1.0 + step as f64, vec![]);
        assert_eq!(app.max_scroll_offset, height);

        // Without cached positions the whole document is laid out.
        app.commonmark_cache.clear_viewer(&preview_id());
        app.pending_scroll_offset = Some(offset);
        let full = run_frame(&mut app, &ctx, 1.5 + step as f64, vec![]);
        assert_eq!(visible_texts(&partial), visible_texts(&full), "at {offset}");
    }
}

#[test]
fn test_partial_layout_matches_full_layout() {
    check_partial_layout(WidthMode::Full);
}

#[test]
fn test_partial_layout_matches_full_layout_centered() {
    check_partial_layout(WidthMode::Centered);
}

#[test]
fn test_layout_follows_reload_and_font_size() {
    let ctx = app_context();
    let mut app = app_with(&"one\n\n".repeat(200));
    run_frame(&mut app, &ctx, 0.0, vec![]);
    let before = app.max_scroll_offset;

    app.current_file.as_mut().unwrap().content = "two\n\n".repeat(400);
    let output = run_frame(&mut app, &ctx, 0.1, vec![]);
    let doubled = app.max_scroll_offset;
    assert!(doubled > before * 1.8, "{before} -> {doubled}");
    assert!(visible_texts(&output).iter().all(|(_, _, t)| t == "two"));

    app.font_size = 24.0;
    run_frame(&mut app, &ctx, 0.2, vec![]);
    assert!(app.max_scroll_offset > doubled * 1.1);
}

#[test]
fn test_search_scrolls_to_far_match() {
    let ctx = app_context();
    let filler = "paragraph\n\n".repeat(300);
    let mut app = app_with(&format!("{filler}needle\n\n{filler}"));
    run_frame(&mut app, &ctx, 0.0, vec![]);
    app.search_state.is_open = true;
    app.search_state.query = "needle".to_string();
    app.perform_search();
    let mut output = None;
    for i in 1..20 {
        output = Some(run_frame(&mut app, &ctx, i as f64 * 0.1, vec![]));
    }
    let texts = visible_texts(&output.unwrap());
    let y = texts.iter().find(|(_, _, t)| t == "needle").map(|t| t.0);
    assert!(y.is_some_and(|y| (100..500).contains(&y)), "y: {y:?}");
}

#[test]
fn test_view_toggle_keeps_relative_position() {
    let ctx = app_context();
    let mut app = app_with(&"# Title\n\nSome text\n\n".repeat(200));
    run_frame(&mut app, &ctx, 0.0, vec![]);
    app.pending_scroll_offset = Some(app.max_scroll_offset / 2.0);
    run_frame(&mut app, &ctx, 0.1, vec![]);
    let preview_height = app.max_scroll_offset;

    app.toggle_view();
    run_frame(&mut app, &ctx, 0.2, vec![]);
    run_frame(&mut app, &ctx, 0.3, vec![]);

    assert_ne!(app.max_scroll_offset, preview_height);
    let ratio = app.current_scroll_offset / app.max_scroll_offset;
    assert!((ratio - 0.5).abs() < 0.01, "ratio: {ratio}");
}

#[test]
fn test_shortcuts_work_after_click_in_source() {
    let ctx = app_context();
    let mut app = app_with(&"line of text\n".repeat(500));
    app.view_mode = ViewMode::Source;
    let none = egui::Modifiers::NONE;
    let pos = egui::pos2(200.0, 100.0);
    let click = |pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: none,
    };
    run_frame(&mut app, &ctx, 0.0, vec![]);
    run_frame(&mut app, &ctx, 0.1, vec![egui::Event::PointerMoved(pos)]);
    run_frame(&mut app, &ctx, 0.2, vec![click(true)]);
    run_frame(&mut app, &ctx, 0.3, vec![click(false)]);
    assert!(app.source_focused);

    run_frame(&mut app, &ctx, 0.4, vec![key(egui::Key::PageDown, none)]);
    assert!(app.current_scroll_offset > 300.0);
    let offset = app.current_scroll_offset;
    run_frame(&mut app, &ctx, 0.5, vec![key(egui::Key::ArrowDown, none)]);
    run_frame(&mut app, &ctx, 0.6, vec![]);
    assert_eq!(app.current_scroll_offset, offset + 48.0);
    run_frame(&mut app, &ctx, 0.7, vec![key(egui::Key::W, none)]);
    assert_eq!(app.width_mode, WidthMode::Centered);

    // The first Esc only leaves the text, the second one closes the window.
    let closes = |output: &egui::FullOutput| {
        output
            .viewport_output
            .values()
            .any(|v| v.commands.contains(&egui::ViewportCommand::Close))
    };
    let output = run_frame(&mut app, &ctx, 0.8, vec![key(egui::Key::Escape, none)]);
    assert!(!closes(&output));
    assert!(!app.source_focused);
    let output = run_frame(&mut app, &ctx, 0.9, vec![key(egui::Key::Escape, none)]);
    assert!(closes(&output));
}

#[test]
fn test_tab_toggles_view_repeatedly() {
    let ctx = app_context();
    let mut app = app_with("# Hello");
    for (i, expected) in [ViewMode::Source, ViewMode::Preview, ViewMode::Source]
        .into_iter()
        .enumerate()
    {
        let tab = key(egui::Key::Tab, egui::Modifiers::NONE);
        run_frame(&mut app, &ctx, i as f64, vec![tab]);
        run_frame(&mut app, &ctx, i as f64 + 0.5, vec![]);
        assert_eq!(app.view_mode, expected);
    }
}

#[test]
fn test_images_load_relative_to_document() {
    let dir = test_dir("images");
    std::fs::create_dir(dir.join("my pics")).unwrap();
    let icon = concat!(env!("CARGO_MANIFEST_DIR"), "/icons/128x128.png");
    std::fs::copy(icon, dir.join("my pics/a.png")).unwrap();
    let absolute = dir.join("my%20pics/a.png").display().to_string();
    for link in ["my%20pics/a.png", "./my%20pics/a.png", &absolute] {
        std::fs::write(dir.join("a.md"), format!("![p]({link})\n")).unwrap();
        let ctx = app_context();
        let mut app = MdvApp::default();
        app.load_file(&dir.join("a.md"), &ctx).unwrap();
        let mut drawn = false;
        for i in 0..100 {
            let output = run_frame(&mut app, &ctx, i as f64 * 0.1, vec![]);
            drawn = output.shapes.iter().any(|s| {
                let size = s.shape.visual_bounding_rect().size();
                s.shape.texture_id() != egui::TextureId::default() && size.x >= 128.0
            });
            if drawn {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(drawn, "{link}");
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn test_bold_text_uses_bold_font() {
    let ctx = app_context();
    let mut app = app_with("# Title\n\nplain **strong** **`code`**\n");
    for (mode, bold) in [
        (FontMode::Sans, theme::sans_bold()),
        (FontMode::Mono, theme::mono_bold()),
    ] {
        app.font_mode = mode;
        let output = run_frame(&mut app, &ctx, 0.0, vec![]);
        let mut texts = Vec::new();
        for clipped in &output.shapes {
            collect_texts(&clipped.shape, &mut texts);
        }
        let family = |text: &str| {
            let shape = texts.iter().find(|t| t.galley.text() == text).unwrap();
            shape.galley.job.sections[0].format.font_id.family.clone()
        };
        assert_eq!(family("Title"), bold);
        assert_eq!(family("strong"), bold);
        assert_eq!(family("code"), theme::mono_bold());
        assert_ne!(family("plain "), bold);
    }
}

#[test]
fn test_back_to_missing_file_shows_last_version() {
    let dir = test_dir("back");
    std::fs::write(dir.join("a.md"), "# A\n").unwrap();
    std::fs::write(dir.join("b.md"), "# B\n").unwrap();
    let ctx = app_context();
    let mut app = MdvApp::default();
    app.load_file(&dir.join("a.md"), &ctx).unwrap();
    app.navigate_to(&dir.join("b.md"), &ctx);
    std::fs::remove_file(dir.join("a.md")).unwrap();

    assert!(app.go_back(&ctx));

    let file = app.current_file.as_ref().unwrap();
    assert_eq!(file.content, "# A\n");
    assert_eq!(file.path, Some(dir.join("a.md")));
    assert!(app.toast.as_ref().unwrap().0.contains("last version"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn test_back_to_error_page_resets_title_and_search() {
    let dir = test_dir("errorpage");
    std::fs::write(dir.join("a.md"), "# A\n").unwrap();
    let ctx = app_context();
    let mut app = MdvApp::default();
    app.open_initial_file(&dir.join("missing.md"), &ctx);
    app.navigate_to(&dir.join("a.md"), &ctx);
    app.search_state.is_open = true;
    app.search_state.query = "A".to_string();
    run_frame(&mut app, &ctx, 0.0, vec![]);

    assert!(app.go_back(&ctx));

    assert!(!app.search_state.is_open);
    let output = run_frame(&mut app, &ctx, 0.1, vec![]);
    let title = format!("Cannot Open File - mdv v{}", env!("CARGO_PKG_VERSION"));
    assert!(output.viewport_output.values().any(|v| {
        v.commands
            .contains(&egui::ViewportCommand::Title(title.clone()))
    }));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn test_unchanged_reload_is_silent() {
    let path = PathBuf::from("/virtual/doc.md");
    let mut app = app_with("same");
    app.current_file.as_mut().unwrap().path = Some(path.clone());

    let update = |content: &str| FileUpdate {
        path: path.clone(),
        change: Change::Content(content.to_string()),
    };
    app.apply_file_update(update("same"));
    assert!(app.toast.is_none());
    app.apply_file_update(update("changed"));
    assert!(app.toast.is_some());
}

#[test]
fn test_linked_files_that_can_run_code_are_not_opened() {
    use super::document::{ExternalFile, external_file_policy};
    assert_eq!(external_file_policy("pdf"), ExternalFile::Safe);
    assert_eq!(external_file_policy("command"), ExternalFile::Blocked);
    assert_eq!(external_file_policy("jar"), ExternalFile::Blocked);
    assert_eq!(external_file_policy("py"), ExternalFile::Ask);
    assert_eq!(external_file_policy(""), ExternalFile::Ask);

    let dir = test_dir("links");
    std::fs::write(dir.join("a.md"), "# A\n").unwrap();
    std::fs::write(dir.join("setup.command"), "").unwrap();
    std::fs::write(dir.join("tool"), "").unwrap();
    let ctx = app_context();
    let mut app = MdvApp::default();
    app.load_file(&dir.join("a.md"), &ctx).unwrap();

    app.handle_link_click("setup.command", &ctx);
    assert!(app.toast.as_ref().unwrap().0.starts_with("Blocked"));
    assert!(app.pending_external.is_none());

    app.handle_link_click("tool", &ctx);
    assert_eq!(app.pending_external, Some(dir.join("tool")));
    run_frame(&mut app, &ctx, 0.0, vec![]);
    let escape = key(egui::Key::Escape, egui::Modifiers::NONE);
    run_frame(&mut app, &ctx, 0.1, vec![escape]);
    assert!(app.pending_external.is_none());
    std::fs::remove_dir_all(dir).unwrap();
}

#[derive(Default)]
struct MemoryStorage(std::collections::HashMap<String, String>);

impl eframe::Storage for MemoryStorage {
    fn get_string(&self, key: &str) -> Option<String> {
        self.0.get(key).cloned()
    }
    fn set_string(&mut self, key: &str, value: String) {
        self.0.insert(key.to_owned(), value);
    }
    fn remove_string(&mut self, key: &str) {
        self.0.remove(key);
    }
    fn flush(&mut self) {}
}

#[test]
fn test_settings_survive_restart() {
    let mut storage = MemoryStorage::default();
    MdvApp {
        theme_mode: ThemeMode::Light,
        font_mode: FontMode::Mono,
        width_mode: WidthMode::Centered,
        font_size: 20.0,
        word_wrap: false,
        ..Default::default()
    }
    .save_settings(&mut storage);

    let mut app = MdvApp::default();
    app.load_settings(&storage);
    assert_eq!(app.theme_mode, ThemeMode::Light);
    assert_eq!(app.font_mode, FontMode::Mono);
    assert_eq!(app.width_mode, WidthMode::Centered);
    assert_eq!(app.font_size, 20.0);
    assert!(!app.word_wrap);

    // Damaged values are ignored.
    storage.0.insert("font_size".into(), "900".into());
    storage.0.insert("theme".into(), "pink".into());
    let mut app = MdvApp::default();
    app.load_settings(&storage);
    assert_eq!(app.font_size, 16.0);
    assert_eq!(app.theme_mode, ThemeMode::Auto);
}

#[test]
fn test_system_theme_change_uses_own_palettes() {
    let ctx = app_context();
    ctx.set_theme(egui::ThemePreference::System);
    for (theme, expected) in [
        (egui::Theme::Dark, MdvApp::dark_visuals()),
        (egui::Theme::Light, MdvApp::light_visuals()),
    ] {
        let input = egui::RawInput {
            system_theme: Some(theme),
            ..Default::default()
        };
        ctx.run_ui(input, |ui| {
            assert_eq!(ui.visuals().panel_fill, expected.panel_fill);
        })
        .drop_without_applying_deltas();
    }
}

/// Shows the "Open this file?" question, sends one key per frame and returns the answer.
/// Never opens anything.
fn answer_open_question(keys: &[(egui::Key, bool)]) -> Option<bool> {
    let ctx = app_context();
    let mut app = MdvApp {
        pending_external: Some("tool".into()),
        focus_open_button: true,
        ..app_with("[link](https://example.com)")
    };
    let mut frames = vec![vec![], vec![]];
    for &(k, held) in keys {
        let press = key(k, egui::Modifiers::NONE);
        let release = egui::Event::Key {
            key: k,
            physical_key: None,
            pressed: false,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        if held {
            // egui marks a second press without a release as a repeat.
            frames[0].push(press.clone());
            frames.push(vec![press]);
        } else {
            frames.push(vec![press]);
            frames.push(vec![release]);
        }
        frames.push(vec![]);
    }
    let mut answer = None;
    for (n, events) in frames.into_iter().enumerate() {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 600.0),
            )),
            time: Some(n as f64 * 0.1),
            events,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            let ctx = ui.ctx().clone();
            app.handle_shortcuts(&ctx);
            app.render_document(ui, &ctx);
            if answer.is_none() {
                answer = app.ask_to_open(&ctx, std::path::Path::new("tool"));
            }
        });
        output.textures_delta.clear();
    }
    answer
}

#[test]
fn test_enter_confirms_opening_a_file() {
    use egui::Key;
    assert_eq!(answer_open_question(&[]), None);
    assert_eq!(answer_open_question(&[(Key::Enter, false)]), Some(true));
    // Tab moves on to Cancel, which Enter then presses.
    assert_eq!(
        answer_open_question(&[(Key::Tab, false), (Key::Enter, false)]),
        Some(false)
    );
    // Enter held down since before the question appeared.
    assert_eq!(answer_open_question(&[(Key::Enter, true)]), None);
}

#[test]
fn test_enter_closes_shortcuts_help() {
    let ctx = app_context();
    let mut app = app_with("# Doc");
    app.show_shortcuts_modal = true;
    run_frame(&mut app, &ctx, 0.0, vec![]);
    assert!(app.show_shortcuts_modal);
    run_frame(
        &mut app,
        &ctx,
        0.1,
        vec![key(egui::Key::Enter, egui::Modifiers::NONE)],
    );
    assert!(!app.show_shortcuts_modal);
}

fn click(pos: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

#[test]
fn test_click_inside_open_question_keeps_default_button() {
    let ctx = app_context();
    let mut app = app_with("text");
    app.pending_external = Some("tool".into());
    app.focus_open_button = true;
    run_frame(&mut app, &ctx, 0.0, vec![]);
    run_frame(&mut app, &ctx, 0.1, vec![]);
    let focused = ctx.memory(|m| m.focused());
    assert!(focused.is_some());

    let pos = egui::pos2(400.0, 300.0);
    run_frame(&mut app, &ctx, 0.2, vec![egui::Event::PointerMoved(pos)]);
    run_frame(&mut app, &ctx, 0.3, vec![click(pos, true)]);
    run_frame(&mut app, &ctx, 0.4, vec![click(pos, false)]);
    run_frame(&mut app, &ctx, 0.5, vec![]);

    assert!(app.pending_external.is_some());
    assert_eq!(ctx.memory(|m| m.focused()), focused);
}

#[test]
fn test_shortcuts_help_takes_the_keyboard() {
    use egui::{Key, Modifiers};
    let ctx = app_context();
    let mut app = app_with("abc");
    app.search_state.is_open = true;
    app.show_shortcuts_modal = true;
    run_frame(&mut app, &ctx, 0.0, vec![]);
    run_frame(&mut app, &ctx, 0.1, vec![]);
    let close = ctx.memory(|m| m.focused());
    assert!(close.is_some());

    let keys = [Key::Tab, Key::W, Key::F, Key::Z];
    for (n, k) in keys.into_iter().enumerate() {
        run_frame(
            &mut app,
            &ctx,
            1.0 + n as f64,
            vec![key(k, Modifiers::NONE)],
        );
        run_frame(&mut app, &ctx, 1.5 + n as f64, vec![]);
    }
    assert!(app.show_shortcuts_modal);
    assert_eq!(app.view_mode, ViewMode::Preview);
    assert_eq!(app.width_mode, WidthMode::Full);
    assert_eq!(app.font_mode, FontMode::Sans);
    assert!(!app.is_zen_mode);
    assert_eq!(ctx.memory(|m| m.focused()), close);

    // Esc closes the help first, and leaves the search open.
    run_frame(&mut app, &ctx, 9.0, vec![key(Key::Escape, Modifiers::NONE)]);
    assert!(!app.show_shortcuts_modal);
    assert!(app.search_state.is_open);

    // ? opens and closes it.
    for shown in [true, false] {
        run_frame(
            &mut app,
            &ctx,
            if shown { 10.0 } else { 11.0 },
            vec![key(Key::Questionmark, Modifiers::NONE)],
        );
        assert_eq!(app.show_shortcuts_modal, shown);
    }
}

#[derive(Debug)]
struct TestDrop(PathBuf);

impl egui::DroppedFile for TestDrop {
    fn path(&self) -> &std::path::Path {
        &self.0
    }

    fn bytes(&self) -> Result<Vec<u8>, String> {
        std::fs::read(&self.0).map_err(|e| e.to_string())
    }
}

/// Runs one frame in which `paths` are dropped on the window.
fn drop_files(app: &mut MdvApp, ctx: &egui::Context, paths: &[PathBuf]) {
    let mut input = egui::RawInput::default();
    for path in paths {
        input
            .dropped_files
            .push(std::sync::Arc::new(TestDrop(path.clone())));
    }
    ctx.run_ui(input, |ui| app.handle_dropped_files(ui.ctx()))
        .drop_without_applying_deltas();
}

#[test]
fn test_dropped_markdown_file_is_opened() {
    let dir = test_dir("drop");
    std::fs::write(dir.join("a.md"), "# A\n").unwrap();
    std::fs::write(dir.join("b.MD"), "# B\n").unwrap();
    std::fs::write(dir.join("image.png"), "").unwrap();
    let ctx = app_context();
    let mut app = MdvApp::default();
    app.load_file(&dir.join("a.md"), &ctx).unwrap();

    // Nothing that can be shown: the document stays.
    drop_files(&mut app, &ctx, &[dir.join("image.png")]);
    assert_eq!(app.current_file.as_ref().unwrap().filename, "a.md");
    assert!(app.history.is_empty());
    assert!(app.toast.is_some());

    // Other files are skipped, and the previous document is kept in history.
    drop_files(&mut app, &ctx, &[dir.join("image.png"), dir.join("b.MD")]);
    assert_eq!(app.current_file.as_ref().unwrap().filename, "b.MD");
    assert_eq!(app.history.len(), 1);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn test_drop_hint_shows_only_for_markdown() {
    let ctx = app_context();
    let app = MdvApp::default();
    for (path, shown) in [("a.md", true), ("image.png", false)] {
        let input = egui::RawInput {
            hovered_files: vec![egui::HoveredFile {
                path: Some(path.into()),
                ..Default::default()
            }],
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| app.render_drop_hint(ui.ctx()));
        output.textures_delta.clear();
        let texts = visible_texts(&output);
        assert_eq!(texts.iter().any(|t| t.2 == "Drop to open"), shown);
    }
}

/// Runs one frame with everything the window shows, except the dialogs.
fn run_window(
    app: &mut MdvApp,
    ctx: &egui::Context,
    time: f64,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1000.0, 700.0),
        )),
        time: Some(time),
        events,
        ..Default::default()
    };
    let mut output = ctx.run_ui(input, |ui| {
        let ctx = ui.ctx().clone();
        app.handle_threads(&ctx);
        app.handle_shortcuts(&ctx);
        egui::Panel::top("toolbar").show(ui, |ui| app.render_toolbar(ui, &ctx));
        if app.search_state.is_open {
            egui::Panel::top("search").show(ui, |ui| app.render_search_bar(ui, &ctx));
        }
        app.render_document(ui, &ctx);
        app.render_toast(&ctx);
    });
    output.textures_delta.clear();
    output
}

fn shows(output: &egui::FullOutput, text: &str) -> bool {
    visible_texts(output).iter().any(|t| t.2.contains(text))
}

#[test]
fn test_enter_steps_through_matches_and_keeps_the_focus() {
    use egui::{Event, Key, Modifiers};
    for view in [ViewMode::Preview, ViewMode::Source] {
        let ctx = app_context();
        let mut app = app_with("foo one\n\nfoo two\n\nfoo three");
        app.view_mode = view;
        app.search_state.is_open = true;
        app.search_state.focus_requested = true;
        run_window(&mut app, &ctx, 0.0, vec![]);
        run_window(&mut app, &ctx, 0.1, vec![Event::Text("foo".into())]);
        assert_eq!(app.search_state.active_index, 1);
        for (n, expected) in [2, 3, 1].into_iter().enumerate() {
            let time = 1.0 + n as f64;
            run_window(&mut app, &ctx, time, vec![key(Key::Enter, Modifiers::NONE)]);
            let release = Event::Key {
                key: Key::Enter,
                physical_key: None,
                pressed: false,
                repeat: false,
                modifiers: Modifiers::NONE,
            };
            run_window(&mut app, &ctx, time + 0.5, vec![release]);
            assert_eq!(app.search_state.active_index, expected);
        }

        // Letters still go into the field.
        let letter = vec![key(Key::F, Modifiers::NONE), Event::Text("f".into())];
        run_window(&mut app, &ctx, 9.0, letter);
        assert_eq!(app.search_state.query, "foof");
        assert_eq!(app.font_mode, FontMode::Sans);
    }
}

#[test]
fn test_zen_mode_fills_the_screen() {
    let ctx = app_context();
    let mut app = app_with("text");
    let z = || vec![key(egui::Key::Z, egui::Modifiers::NONE)];
    let asked_for = |output: &egui::FullOutput, on| {
        output
            .viewport_output
            .values()
            .any(|v| v.commands.contains(&egui::ViewportCommand::Fullscreen(on)))
    };
    let output = run_window(&mut app, &ctx, 0.0, z());
    assert!(app.is_zen_mode && asked_for(&output, true));
    let output = run_window(&mut app, &ctx, 0.1, vec![]);
    assert!(!asked_for(&output, true));

    // The window manager can end it, too.
    for fullscreen in [false, true, true] {
        follow_fullscreen(&mut app, fullscreen);
        assert!(app.is_zen_mode);
    }
    follow_fullscreen(&mut app, false);
    assert!(!app.is_zen_mode);
}

fn follow_fullscreen(app: &mut MdvApp, fullscreen: bool) {
    let mut input = egui::RawInput::default();
    let window = input.viewports.entry(egui::ViewportId::ROOT).or_default();
    window.fullscreen = Some(fullscreen);
    egui::Context::default()
        .run_ui(input, |ui| app.follow_fullscreen(ui.ctx()))
        .drop_without_applying_deltas();
}

#[test]
fn test_opening_a_link_does_not_wait_for_the_browser() {
    let ctx = app_context();
    let mut app = app_with("text");
    app.opener = |_| {
        std::thread::sleep(std::time::Duration::from_millis(500));
        Err(std::io::Error::other("no browser"))
    };
    let start = Instant::now();
    app.handle_link_click("HTTPS://example.com", &ctx);
    assert!(start.elapsed().as_millis() < 400);
    assert_eq!(app.toast.as_ref().unwrap().0, "Opening link…");

    let problem = app
        .problem_rx
        .recv_timeout(std::time::Duration::from_secs(10))
        .unwrap();
    app.problem_tx.send(problem).unwrap();
    app.handle_threads(&ctx);
    let toast = &app.toast.as_ref().unwrap().0;
    assert!(toast.contains("HTTPS://example.com: no browser"), "{toast}");
}

#[test]
fn test_links_by_scheme_and_to_folders() {
    let dir = test_dir("schemes");
    std::fs::create_dir(dir.join("sub")).unwrap();
    std::fs::write(dir.join("a.md"), "# A\n").unwrap();
    std::fs::write(dir.join("note: b.md"), "# B\n").unwrap();
    let ctx = app_context();
    let mut app = MdvApp {
        opener: |_| Ok(()),
        ..Default::default()
    };
    app.load_file(&dir.join("a.md"), &ctx).unwrap();
    for (link, expected) in [
        ("tel:123", "Opening link…"),
        ("Mailto:a@example.com", "Opening link…"),
        ("sub", "Opening folder…"),
        ("zotero://x", "mdv does not open zotero: links"),
        ("missing.md", "File does not exist"),
        ("note: b.md", "Opened note: b.md"),
    ] {
        app.toast = None;
        app.handle_link_click(link, &ctx);
        let toast = &app.toast.as_ref().unwrap().0;
        assert!(toast.starts_with(expected), "{link}: {toast}");
    }
    app.handle_link_click(&format!("FILE://{}/a.md", dir.display()), &ctx);
    assert_eq!(app.current_file.as_ref().unwrap().filename, "a.md");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn test_chosen_file_is_opened_when_the_dialog_is_done() {
    let dir = test_dir("picker");
    std::fs::write(dir.join("a.md"), "# A\n").unwrap();
    let ctx = app_context();
    let mut app = MdvApp::default();
    let (sender, picker) = channel();
    app.picker = Some(picker);
    app.handle_threads(&ctx);
    // A second dialog is not opened meanwhile.
    app.open_file_dialog(&ctx);
    assert!(app.picker.is_some() && app.current_file.is_none());

    sender.send(Some(dir.join("a.md"))).unwrap();
    app.handle_threads(&ctx);
    assert!(app.picker.is_none());
    assert_eq!(app.current_file.as_ref().unwrap().filename, "a.md");

    // The dialog failed.
    let (sender, picker) = channel();
    app.picker = Some(picker);
    drop(sender);
    app.handle_threads(&ctx);
    assert!(app.picker.is_none());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn test_toolbar_tells_the_truth_about_reloading() {
    let dir = test_dir("label");
    let path = dir.join("a.md");
    std::fs::write(&path, "# A\n").unwrap();
    let ctx = app_context();
    let mut app = MdvApp::default();
    app.load_file(&path, &ctx).unwrap();
    let mut time = 0.0;
    let mut label = |app: &mut MdvApp, text| {
        time += 1.0;
        shows(&run_window(app, &ctx, time, vec![]), text)
    };
    assert!(label(&mut app, "● auto-reload"));

    let update = |change| FileUpdate {
        path: path.clone(),
        change,
    };
    app.apply_file_update(update(Change::Gone));
    assert!(app.toast.as_ref().unwrap().0.contains("deleted"));
    assert!(label(&mut app, "file is gone"));
    assert_eq!(app.current_file.as_ref().unwrap().content, "# A\n");
    // Back with the same text.
    app.apply_file_update(update(Change::Content("# A\n".into())));
    assert!(label(&mut app, "● auto-reload"));

    app.watcher = None;
    assert!(label(&mut app, "no auto-reload"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn test_front_matter_is_shown_like_code() {
    let ctx = app_context();
    let mut app = app_with("---\ntitle: My note\ntags: [a, b]\n---\n\n# Head\n\n---\ntext\n---\n");
    run_window(&mut app, &ctx, 0.0, vec![]);
    let output = run_window(&mut app, &ctx, 0.1, vec![]);
    let texts = visible_texts(&output);
    let block = texts.iter().find(|t| t.2.contains("title: My note"));
    assert!(
        block.is_some_and(|t| t.2.contains("tags: [a, b]")),
        "{texts:?}"
    );
    assert!(shows(&output, "Head") && shows(&output, "text"));

    app.search_state.is_open = true;
    app.search_state.query = "My note".into();
    app.perform_search();
    assert_eq!(app.search_state.total_matches, 1);

    // Without it at the start, these are a rule and a heading.
    let mut app = app_with("a\n\n---\nb: c\n---\n");
    run_window(&mut app, &ctx, 0.2, vec![]);
    let output = run_window(&mut app, &ctx, 0.3, vec![]);
    let heading = visible_texts(&output).iter().any(|t| t.2 == "b: c");
    assert!(heading);
}

#[test]
fn test_toast_draws_only_while_it_fades() {
    let ctx = app_context();
    let mut app = app_with("text");
    for n in 0..5 {
        run_window(&mut app, &ctx, n as f64, vec![]);
    }
    let delay = |app: &mut MdvApp, age: u64, time| {
        let created = Instant::now() - std::time::Duration::from_millis(age);
        app.toast = Some(("hello".into(), created));
        // The first frames also place it.
        for n in 0..3 {
            run_window(app, &ctx, time + n as f64, vec![]);
        }
        let output = run_window(app, &ctx, time + 3.0, vec![]);
        output.viewport_output[&egui::ViewportId::ROOT]
            .repaint_delay
            .as_millis()
    };
    assert!((800..=1510).contains(&delay(&mut app, 100, 10.0)));
    assert!((10..=40).contains(&delay(&mut app, 1600, 20.0)));
}

#[test]
fn test_code_at_the_start_has_the_whole_width() {
    for content in [
        "---\ntitle: a rather long title\n---\n\ntext",
        "```\ntitle: a rather long title\n```\n\ntext",
        "    title: a rather long title\n\ntext",
    ] {
        let ctx = app_context();
        let mut app = app_with(content);
        for n in 0..4 {
            let output = run_window(&mut app, &ctx, n as f64, vec![]);
            let texts = visible_texts(&output);
            let block = texts.iter().find(|t| t.2.contains("title:")).unwrap();
            assert!(block.1 < 100 && block.0 < 150, "frame {n}: {block:?}");
        }
    }
}

/// Draws only the toolbar, in a window of this width.
fn toolbar_frame(
    app: &mut MdvApp,
    ctx: &egui::Context,
    width: f32,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(width, 100.0),
        )),
        events,
        ..Default::default()
    };
    let mut output = ctx.run_ui(input, |ui| {
        let ctx = ui.ctx().clone();
        app.render_toolbar(ui, &ctx);
    });
    output.textures_delta.clear();
    output
}

fn click_tool(app: &mut MdvApp, ctx: &egui::Context, icon: &str) {
    toolbar_frame(app, ctx, 1000.0, vec![]);
    let texts = visible_texts(&toolbar_frame(app, ctx, 1000.0, vec![]));
    let (y, x, _) = texts.iter().find(|t| t.2 == icon).expect("icon is shown");
    let pos = egui::pos2(*x as f32 + 8.0, *y as f32 + 8.0);
    toolbar_frame(app, ctx, 1000.0, vec![egui::Event::PointerMoved(pos)]);
    for pressed in [true, false] {
        let event = egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        toolbar_frame(app, ctx, 1000.0, vec![event]);
    }
}

#[test]
fn test_toolbar_buttons_do_what_they_show() {
    use crate::icons;
    let ctx = app_context();
    let mut app = app_with("text");

    click_tool(&mut app, &ctx, icons::EYE);
    assert_eq!(app.view_mode, ViewMode::Preview, "already in the preview");
    click_tool(&mut app, &ctx, icons::CODE);
    assert_eq!(app.view_mode, ViewMode::Source);
    let wrap = app.word_wrap;
    click_tool(&mut app, &ctx, icons::ARROW_U_DOWN_LEFT);
    assert_ne!(app.word_wrap, wrap);
    click_tool(&mut app, &ctx, icons::EYE);
    assert_eq!(app.view_mode, ViewMode::Preview);

    click_tool(&mut app, &ctx, icons::MAGNIFYING_GLASS);
    assert!(app.search_state.is_open);
    click_tool(&mut app, &ctx, icons::MAGNIFYING_GLASS);
    assert!(!app.search_state.is_open);

    click_tool(&mut app, &ctx, icons::ARROWS_HORIZONTAL);
    assert_eq!(app.width_mode, WidthMode::Centered);
    click_tool(&mut app, &ctx, icons::TEXT_AA);
    assert_eq!(app.font_mode, FontMode::Mono);
    click_tool(&mut app, &ctx, icons::CIRCLE_HALF);
    assert_eq!(app.theme_mode, ThemeMode::Light);
    click_tool(&mut app, &ctx, icons::CORNERS_OUT);
    assert!(app.is_zen_mode);
    click_tool(&mut app, &ctx, icons::QUESTION);
    assert!(app.show_shortcuts_modal);
}

#[test]
fn test_toolbar_fits_the_smallest_window() {
    let ctx = app_context();
    let mut app = app_with("text");
    app.view_mode = ViewMode::Source; // one button more
    let file = app.current_file.as_mut().unwrap();
    file.filename = "a very long name of a document ".repeat(10) + ".md";
    file.path = Some(PathBuf::from("/nowhere.md"));

    // The smallest window is 500 wide, the panel has a margin of 14 on both sides.
    toolbar_frame(&mut app, &ctx, 472.0, vec![]);
    let output = toolbar_frame(&mut app, &ctx, 472.0, vec![]);
    let mut texts = Vec::new();
    for clipped in &output.shapes {
        collect_texts(&clipped.shape, &mut texts);
    }
    let mut spans: Vec<_> = texts
        .iter()
        .map(|t| (t.visual_bounding_rect().x_range(), t.galley.text()))
        .collect();
    spans.sort_by(|a, b| a.0.min.total_cmp(&b.0.min));
    assert_eq!(spans.len(), 13, "11 buttons, name and state: {spans:?}");
    assert_eq!(spans[12].1, crate::icons::QUESTION);
    assert!(spans[12].0.max <= 472.0, "{spans:?}");
    for pair in spans.windows(2) {
        assert!(pair[0].0.max <= pair[1].0.min, "overlap: {pair:?}");
    }
}

#[test]
fn test_toolbar_buttons_have_names() {
    let ctx = app_context();
    ctx.enable_accesskit();
    let mut app = app_with("text");
    let output = toolbar_frame(&mut app, &ctx, 1000.0, vec![]);
    let update = output.platform_output.accesskit_update.unwrap();
    let names: Vec<_> = update
        .nodes
        .iter()
        .filter(|(_, node)| node.role() == egui::accesskit::Role::Button)
        .map(|(_, node)| node.label().unwrap_or_default().to_owned())
        .collect();
    assert_eq!(names.len(), 10, "{names:?}");
    assert!(
        names.iter().all(|n| n.is_ascii() || n.contains("Back")),
        "{names:?}"
    );
    assert!(names.iter().any(|n| n.starts_with("Find")), "{names:?}");
}
