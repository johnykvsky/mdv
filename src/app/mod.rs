mod document;
mod document_view;
mod overlays;
mod search;
mod settings;
mod shortcuts;
mod source_view;
mod theme;
mod toggles;
mod toolbar;

#[cfg(test)]
mod tests;

use std::ffi::OsStr;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Instant;

use egui::{Id, Margin, OutputCommand, Stroke, Ui};
use egui_commonmark::CommonMarkCache;

pub use search::SearchState;

use crate::watcher::{FileUpdate, FileWatcher};
use crate::window_size::WindowSize;

/// Id of the text in the source view.
fn source_text_id() -> Id {
    Id::unique("mdv_source_text")
}

/// Cache id of the Markdown preview. Search and heading scroll state are keyed by it.
fn preview_id() -> Id {
    Id::unique("mdv_markdown_view")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    Preview,
    Source,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WidthMode {
    Full,
    Centered,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontMode {
    Sans,
    Mono,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    Auto,
    Light,
    Dark,
}

#[derive(Debug, Clone)]
pub struct FileData {
    pub path: Option<PathBuf>,
    pub filename: String,
    pub content: String,
}

#[derive(Debug, Clone)]
pub struct HistoryEntry {
    pub path: Option<PathBuf>,
    pub filename: String,
    pub content: String,
    pub scroll_ratio: f32,
}

pub struct MdvApp {
    pub current_file: Option<FileData>,
    pub view_mode: ViewMode,
    pub width_mode: WidthMode,
    pub font_mode: FontMode,
    pub theme_mode: ThemeMode,
    pub font_size: f32,
    pub word_wrap: bool,
    pub is_zen_mode: bool,
    pub show_shortcuts_modal: bool,
    pub toast: Option<(String, Instant)>,
    pub focus_frames: u8,
    /// The source view had keyboard focus in the last frame.
    pub source_focused: bool,
    /// A linked file waiting for confirmation, as opening it might run it.
    pub pending_external: Option<PathBuf>,
    /// The confirmation just appeared: focus its default button.
    pub focus_open_button: bool,

    // Search
    pub search_state: SearchState,

    // Navigation & history
    pub history: Vec<HistoryEntry>,
    pub current_scroll_ratio: f32,
    pub pending_scroll_ratio: Option<f32>,
    pub current_scroll_offset: f32,
    pub max_scroll_offset: f32,
    pub viewport_height: f32,
    pub pending_scroll_offset: Option<f32>,

    // File watcher
    pub watcher: Option<FileWatcher>,
    pub file_rx: Receiver<FileUpdate>,
    pub file_tx: Sender<FileUpdate>,

    /// The open document was deleted or renamed; its last version is shown.
    pub file_gone: bool,

    /// The file chooser, while it is open.
    pub picker: Option<Receiver<Option<PathBuf>>>,
    /// Opens links and files in other programs. Can take long, so only on a thread.
    pub opener: fn(&OsStr) -> std::io::Result<()>,
    /// Problems of threads, to be shown.
    pub problem_rx: Receiver<String>,
    pub problem_tx: Sender<String>,

    /// Follows the desktop's light or dark setting. Not in tests.
    pub system: Option<crate::system_theme::System>,

    /// The size to open with next time, what is on disk, and where. No file in tests.
    pub window: WindowSize,
    pub saved_window: WindowSize,
    pub size_file: Option<PathBuf>,
    /// The window filled the screen in the last frame.
    pub was_fullscreen: bool,

    // Markdown cache
    pub commonmark_cache: CommonMarkCache,
}

impl Default for MdvApp {
    fn default() -> Self {
        let (file_tx, file_rx) = channel();
        let (problem_tx, problem_rx) = channel();
        Self {
            current_file: None,
            view_mode: ViewMode::Preview,
            width_mode: WidthMode::Full,
            font_mode: FontMode::Sans,
            theme_mode: ThemeMode::Auto,
            font_size: settings::DEFAULT_FONT_SIZE,
            word_wrap: true,
            is_zen_mode: false,
            show_shortcuts_modal: false,
            toast: None,
            focus_frames: 20,
            source_focused: false,
            pending_external: None,
            focus_open_button: false,
            search_state: SearchState::default(),
            history: Vec::new(),
            current_scroll_ratio: 0.0,
            pending_scroll_ratio: None,
            current_scroll_offset: 0.0,
            max_scroll_offset: 0.0,
            viewport_height: 600.0,
            pending_scroll_offset: None,
            watcher: None,
            file_rx,
            file_tx,
            file_gone: false,
            picker: None,
            opener: |target| open::that(target),
            problem_rx,
            problem_tx,
            system: None,
            window: WindowSize::default(),
            saved_window: WindowSize::default(),
            size_file: None,
            was_fullscreen: false,
            commonmark_cache: CommonMarkCache::default(),
        }
    }
}

impl MdvApp {
    pub fn new(cc: &eframe::CreationContext<'_>, initial_file: Option<PathBuf>) -> Self {
        // Install custom embedded typography: Source Sans 3 and JetBrains Mono NL (Code)
        theme::setup_custom_fonts(&cc.egui_ctx);

        // Install image loaders for egui_extras
        egui_extras::install_image_loaders(&cc.egui_ctx);

        // Ctrl +/- changes the document's font size; egui would also zoom the UI.
        cc.egui_ctx.options_mut(|o| o.zoom_with_keyboard = false);

        let mut app = Self::default();
        if let Some(storage) = cc.storage {
            app.load_settings(storage);
        }

        theme::install_palettes(&cc.egui_ctx);
        {
            app.system = Some(crate::system_theme::System::follow(&cc.egui_ctx));
        }
        app.apply_theme(&cc.egui_ctx);

        if let Some(path) = initial_file {
            app.open_initial_file(&path, &cc.egui_ctx);
        }

        app
    }

    pub fn set_toast(&mut self, message: impl Into<String>) {
        self.toast = Some((message.into(), Instant::now()));
    }
}

impl eframe::App for MdvApp {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.save_settings(storage);
        if self.window != self.saved_window
            && let Some(file) = &self.size_file
        {
            match self.window.save(file) {
                Ok(()) => self.saved_window = self.window,
                Err(e) => eprintln!("mdv: cannot save '{}': {e}", file.display()),
            }
        }
    }

    fn persist_egui_memory(&self) -> bool {
        false
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        // 0. Ensure window focus on launch (especially when spawned from external file managers)
        if self.focus_frames > 0 {
            let is_focused = ctx.input(|i| i.viewport().focused == Some(true));
            if is_focused {
                self.focus_frames = 0;
            } else {
                self.focus_frames -= 1;
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                ctx.request_repaint_after(std::time::Duration::from_millis(50));
            }
        }

        // 0b. Follow the desktop theme
        if self.theme_mode == ThemeMode::Auto {
            self.apply_theme(&ctx);
            if (ctx.theme() == egui::Theme::Dark) != ui.visuals().dark_mode {
                ctx.request_repaint();
            }
        }

        // 1. Process live disk updates from watcher thread
        while let Ok(update) = self.file_rx.try_recv() {
            self.apply_file_update(update);
            ctx.request_repaint();
        }

        self.handle_threads(&ctx);
        self.follow_fullscreen(&ctx);
        self.window.note(&ctx);

        // 1c. Open files dropped on the window
        self.handle_dropped_files(&ctx);

        // 2. Global hotkeys
        self.handle_shortcuts(&ctx);

        // 3. Top Toolbar (reveals on hover near top edge in Zen mode)
        let mouse_pos = ctx.input(|i| i.pointer.hover_pos());
        let near_top = mouse_pos.map(|p| p.y <= 36.0).unwrap_or(false);
        let show_toolbar = !self.is_zen_mode || near_top;

        if show_toolbar {
            let toolbar_bg = ui.visuals().window_fill();
            let toolbar_stroke = ui.visuals().widgets.noninteractive.bg_stroke.color;

            egui::Panel::top("top_toolbar")
                .frame(
                    egui::Frame::new()
                        .fill(toolbar_bg)
                        .inner_margin(Margin::symmetric(14, 8))
                        .stroke(Stroke::new(1.0, toolbar_stroke)),
                )
                .show(ui, |ui| {
                    self.render_toolbar(ui, &ctx);
                });
        }

        if self.search_state.is_open {
            let search_bar_bg = ui.visuals().window_fill();
            let search_bar_stroke = ui.visuals().widgets.noninteractive.bg_stroke.color;

            egui::Panel::top("search_bar_panel")
                .frame(
                    egui::Frame::new()
                        .fill(search_bar_bg)
                        .inner_margin(Margin::symmetric(14, 6))
                        .stroke(Stroke::new(1.0, search_bar_stroke)),
                )
                .show(ui, |ui| {
                    self.render_search_bar(ui, &ctx);
                });
        }

        // 3b. Bottom Status Bar (matches imge bottom_panel; reveals on hover near bottom edge in Zen mode)
        let screen_height = ctx.viewport_rect().height();
        let near_bottom = mouse_pos
            .map(|p| p.y >= screen_height - 28.0)
            .unwrap_or(false);
        let show_status_bar = !self.is_zen_mode || near_bottom;

        if show_status_bar {
            egui::Panel::bottom("bottom_panel").show(ui, |ui| {
                self.render_status_bar(ui);
            });
        }

        // 4. Main Document Viewport
        self.render_document(ui, &ctx);

        // 5. Intercept hyperlinks clicked in markdown preview
        let mut clicked_url = None;
        ctx.output_mut(|o| {
            o.commands.retain(|cmd| {
                if let OutputCommand::OpenUrl(open_url) = cmd {
                    clicked_url = Some(open_url.url.clone());
                    false
                } else {
                    true
                }
            });
        });
        if let Some(url) = clicked_url {
            self.handle_link_click(&url, &ctx);
        }

        // 6. Overlays: Dialogs & Toast notification
        self.render_open_confirmation(&ctx);
        self.render_shortcuts_modal(&ctx);
        self.render_drop_hint(&ctx);
        self.render_toast(&ctx);
    }
}
