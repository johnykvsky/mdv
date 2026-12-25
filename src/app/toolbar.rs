//! Top toolbar.

use egui::{Color32, FontId, RichText, Ui, Vec2};

use super::{FontMode, MdvApp, ThemeMode, ViewMode, WidthMode};
use crate::icons;

impl MdvApp {
    pub(super) fn render_toolbar(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);

            // Left Section: Back button & Open file
            let has_history = !self.history.is_empty();
            let back_tooltip = if let Some(prev) = self.history.last() {
                format!("Back to {} (Backspace or Alt+←)", prev.filename)
            } else {
                "Back in document history (Backspace or Alt+←)".to_owned()
            };

            ui.add_enabled_ui(has_history, |ui| {
                if icon_button(ui, icons::ARROW_LEFT, "Back")
                    .on_hover_text(back_tooltip)
                    .clicked()
                {
                    self.go_back(ctx);
                }
            });

            if icon_button(ui, icons::FOLDER_OPEN, "Open")
                .on_hover_text("Open Markdown File (Ctrl+O)")
                .clicked()
            {
                self.open_file_dialog(ctx);
            }

            ui.separator();

            if let Some(ref file) = self.current_file {
                ui.label(
                    RichText::new(&file.filename)
                        .strong()
                        .color(ui.visuals().text_color()),
                );

                if file.path.is_some() {
                    let weak = ui.visuals().weak_text_color();
                    let (color, label, hint) = if self.watcher.is_none() {
                        (
                            weak,
                            "○ no auto-reload",
                            "The file cannot be watched. Open it again to see changes.",
                        )
                    } else if self.file_gone {
                        (
                            ui.visuals().warn_fg_color,
                            "● file is gone",
                            "Deleted or renamed. This is its last version.",
                        )
                    } else {
                        (
                            Color32::from_rgb(52, 199, 89),
                            "● auto-reload",
                            "Live updates enabled on file write",
                        )
                    };
                    ui.colored_label(color, RichText::new(label).small())
                        .on_hover_text(hint);
                }
            } else {
                ui.label(
                    RichText::new("No document open")
                        .italics()
                        .color(ui.visuals().weak_text_color()),
                );
            }

            // Center / Right Controls
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // Help Button
                if icon_button(ui, icons::QUESTION, "")
                    .on_hover_text("Keyboard Shortcuts & About (?)")
                    .clicked()
                {
                    self.show_shortcuts_modal = true;
                }

                // Zen Mode Button
                let (zen_icon, zen_label) = if self.is_zen_mode {
                    (icons::CORNERS_IN, "Exit Zen")
                } else {
                    (icons::CORNERS_OUT, "Zen")
                };
                if icon_button(ui, zen_icon, zen_label)
                    .on_hover_text("Focus / Zen Mode (F11 / Z)")
                    .clicked()
                {
                    self.toggle_zen_mode(ctx);
                }

                // Theme Toggle
                let (theme_icon, theme_label) = match self.theme_mode {
                    ThemeMode::Auto => (icons::CIRCLE_HALF, "Auto"),
                    ThemeMode::Light => (icons::SUN, "Light"),
                    ThemeMode::Dark => (icons::MOON, "Dark"),
                };
                if icon_button(ui, theme_icon, theme_label)
                    .on_hover_text("Cycle Theme: Auto / Light / Dark (Ctrl+T)")
                    .clicked()
                {
                    self.cycle_theme(ctx);
                }

                // Font Toggle
                let font_label = match self.font_mode {
                    FontMode::Sans => "Source Sans 3",
                    FontMode::Mono => "JetBrains NL",
                };
                if icon_button(ui, icons::TEXT_AA, font_label)
                    .on_hover_text("Toggle Font (F): Source Sans 3 / JetBrains Mono NL")
                    .clicked()
                {
                    self.toggle_font();
                }

                // Width Toggle
                let (width_icon, width_label) = match self.width_mode {
                    WidthMode::Full => (icons::ARROWS_HORIZONTAL, "Full"),
                    WidthMode::Centered => (icons::ARROWS_IN_LINE_HORIZONTAL, "Centered"),
                };
                if icon_button(ui, width_icon, width_label)
                    .on_hover_text("Toggle Width: Full Window / Centered Column (W)")
                    .clicked()
                {
                    self.toggle_width();
                }

                // Word Wrap Toggle (for Source view)
                if self.view_mode == ViewMode::Source {
                    let wrap_text = if self.word_wrap {
                        "Wrap: ON"
                    } else {
                        "Wrap: OFF"
                    };
                    if ui
                        .selectable_label(self.word_wrap, wrap_text)
                        .on_hover_text("Toggle Word Wrap in Source View (Alt+Z)")
                        .clicked()
                    {
                        self.toggle_word_wrap();
                    }
                }

                ui.separator();

                // Segmented View Toggle: Preview vs Source
                ui.add_enabled_ui(self.current_file.is_some(), |ui| {
                    ui.horizontal(|ui| {
                        let is_preview = self.view_mode == ViewMode::Preview;
                        let is_source = self.view_mode == ViewMode::Source;

                        if ui
                            .selectable_label(is_preview, "Preview")
                            .on_hover_text("Rendered Preview (Ctrl+E or Tab)")
                            .clicked()
                            && !is_preview
                        {
                            self.toggle_view();
                        }

                        if ui
                            .selectable_label(is_source, "Source")
                            .on_hover_text("Raw Markdown Source (Ctrl+E or Tab)")
                            .clicked()
                            && !is_source
                        {
                            self.toggle_view();
                        }
                    });
                });

                ui.separator();

                // Search Toggle
                if ui
                    .selectable_label(self.search_state.is_open, "Search")
                    .on_hover_text("Find in document (Ctrl+F)")
                    .clicked()
                {
                    self.search_state.is_open = !self.search_state.is_open;
                    if self.search_state.is_open {
                        self.search_state.focus_requested = true;
                        if !self.search_state.query.trim().is_empty() {
                            self.perform_search();
                        }
                    } else {
                        self.search_state.reset(&mut self.commonmark_cache);
                    }
                }
            });
        });
    }
}

pub(super) fn icon_button(ui: &mut Ui, icon: &str, text: &str) -> egui::Response {
    let mut job = egui::text::LayoutJob::default();
    let text_color = if ui.is_enabled() {
        ui.visuals().text_color()
    } else {
        ui.visuals().weak_text_color()
    };
    let button_font_id = egui::TextStyle::Button.resolve(ui.style());

    // Phosphor icon glyph
    job.append(
        icon,
        0.0,
        egui::TextFormat {
            font_id: FontId::new(
                button_font_id.size * 1.05,
                egui::FontFamily::Name("Phosphor".into()),
            ),
            color: text_color,
            ..Default::default()
        },
    );

    // Optional text label
    if !text.is_empty() {
        job.append(
            &format!(" {text}"),
            0.0,
            egui::TextFormat {
                font_id: button_font_id,
                color: text_color,
                ..Default::default()
            },
        );
    }

    ui.button(job)
}
