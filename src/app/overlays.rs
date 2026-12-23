//! Status bar, shortcuts dialog and toast notifications.

use std::path::Path;
use std::time::Duration;

use egui::{Color32, CornerRadius, FontId, Id, Margin, RichText, Stroke, Ui};

use super::MdvApp;
use super::document::is_markdown;

impl MdvApp {
    pub(super) fn render_shortcuts_modal(&mut self, ctx: &egui::Context) {
        if !self.show_shortcuts_modal {
            return;
        }

        let mut should_close = false;
        let cmd = super::cmd_label();
        let alt = super::alt_label();
        let home_end = if cfg!(target_os = "macos") {
            "Home / End (⌘↑ / ⌘↓)"
        } else {
            "Home / End"
        };
        let modal = egui::Modal::new(Id::unique("shortcuts_help")).show(ctx, |ui| {
            ui.set_max_width(480.0);
            ui.heading("Keyboard Shortcuts");
            ui.add_space(8.0);

            egui::Grid::new("shortcuts_grid")
                .striped(true)
                .spacing([24.0, 8.0])
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(format!("{cmd} + E / Tab"))
                            .strong()
                            .monospace(),
                    );
                    ui.label("Toggle Preview / Raw Source");
                    ui.end_row();

                    ui.label(RichText::new(format!("{cmd} + C")).strong().monospace());
                    ui.label("Copy Selected Text (Source View)");
                    ui.end_row();

                    ui.label(RichText::new(format!("{alt} + Z")).strong().monospace());
                    ui.label("Toggle Word Wrap (Source View)");
                    ui.end_row();

                    ui.label(RichText::new(format!("{cmd} + F")).strong().monospace());
                    ui.label("Find in Document (Preview / Source)");
                    ui.end_row();

                    ui.label(RichText::new("F3 / Shift + F3").strong().monospace());
                    ui.label("Next / Previous Search Match");
                    ui.end_row();

                    ui.label(RichText::new("W").strong().monospace());
                    ui.label("Toggle Full Width / Centered Column");
                    ui.end_row();

                    ui.label(RichText::new("F").strong().monospace());
                    ui.label("Toggle Font (Source Sans 3 / JetBrains Mono NL)");
                    ui.end_row();

                    ui.label(
                        RichText::new(format!("{alt} + ← / Backspace"))
                            .strong()
                            .monospace(),
                    );
                    ui.label("Back in Document History");
                    ui.end_row();

                    ui.label(RichText::new(format!("{cmd} + O")).strong().monospace());
                    ui.label("Open Markdown File");
                    ui.end_row();

                    ui.label(RichText::new(format!("{cmd} + T")).strong().monospace());
                    ui.label("Cycle Theme (Auto / Light / Dark)");
                    ui.end_row();

                    ui.label(RichText::new(super::zen_label()).strong().monospace());
                    ui.label("Toggle Zen Focus Mode");
                    ui.end_row();

                    ui.label(
                        RichText::new(format!("{cmd} + + / - / 0"))
                            .strong()
                            .monospace(),
                    );
                    ui.label("Zoom Font In / Out / Reset");
                    ui.end_row();

                    ui.label(RichText::new("↑ / ↓").strong().monospace());
                    ui.label("Scroll Up / Down");
                    ui.end_row();

                    ui.label(RichText::new("PgUp / PgDn").strong().monospace());
                    ui.label("Scroll Page Up / Down");
                    ui.end_row();

                    ui.label(RichText::new(home_end).strong().monospace());
                    ui.label("Jump to Top / Bottom of Document");
                    ui.end_row();

                    ui.label(RichText::new("?").strong().monospace());
                    ui.label("Show this Shortcuts Help dialog");
                    ui.end_row();

                    if cfg!(target_os = "macos") {
                        ui.label(RichText::new("⌘ + W").strong().monospace());
                        ui.label("Close Window");
                        ui.end_row();
                    }

                    ui.label(RichText::new("Enter").strong().monospace());
                    ui.label("Close this Help / Confirm Opening a File");
                    ui.end_row();

                    ui.label(RichText::new("Esc").strong().monospace());
                    ui.label("Close Dialog / Leave Source Text / Exit Zen / Close mdv");
                    ui.end_row();
                });

            ui.add_space(16.0);
            ui.separator();
            ui.add_space(8.0);

            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!(
                        "mdv v{} — Pure Rust & egui",
                        env!("CARGO_PKG_VERSION")
                    ))
                    .small()
                    .weak(),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let button = default_button(ui, "Close");
                    // The only control, so it always has the focus.
                    if !button.has_focus() {
                        button.request_focus();
                    }
                    should_close = button.clicked();
                });
            });
        });

        if should_close || modal.should_close() {
            self.show_shortcuts_modal = false;
        }
    }

    /// Asks before opening a linked file that might run code.
    pub(super) fn render_open_confirmation(&mut self, ctx: &egui::Context) {
        let Some(path) = self.pending_external.clone() else {
            return;
        };
        if let Some(open) = self.ask_to_open(ctx, &path) {
            self.pending_external = None;
            if open {
                self.open_externally(&path);
            }
        }
    }

    /// Shows the question; returns whether to open the file once answered.
    pub(super) fn ask_to_open(&mut self, ctx: &egui::Context, path: &Path) -> Option<bool> {
        let mut open = false;
        let mut cancel = false;
        let modal = egui::Modal::new(Id::unique("open_confirmation")).show(ctx, |ui| {
            ui.set_max_width(440.0);
            ui.heading("Open this file?");
            ui.add_space(8.0);
            ui.label(RichText::new(path.display().to_string()).monospace());
            ui.add_space(8.0);
            ui.label(
                "It will open in your system's default application. \
                 Depending on the file, this could run a program.",
            );
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                cancel = ui.button("Cancel").clicked();
                // The default button: focused, so Enter presses it and Tab can leave it.
                let button = default_button(ui, "Open");
                // A click beside the buttons drops the focus. Tab also does for a frame,
                // on its way from the last button to the first.
                let focus_lost = ui.memory(|m| m.focused().is_none())
                    && !ui.input(|i| i.key_pressed(egui::Key::Tab));
                if std::mem::take(&mut self.focus_open_button) || focus_lost {
                    button.request_focus();
                }
                open = button.clicked();
            });
        });
        if open {
            Some(true)
        } else if cancel || modal.should_close() {
            Some(false)
        } else {
            None
        }
    }

    /// Covers the window with a hint while a Markdown file is dragged over it.
    pub(super) fn render_drop_hint(&self, ctx: &egui::Context) {
        let can_open = ctx.input(|i| {
            i.raw
                .hovered_files
                .iter()
                .any(|file| file.path.as_deref().is_some_and(is_markdown))
        });
        if !can_open {
            return;
        }
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Tooltip,
            Id::unique("drop_hint"),
        ));
        let rect = ctx.viewport_rect();
        painter.rect_filled(rect, 0.0, Color32::from_black_alpha(180));
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            "Drop to open",
            FontId::proportional(24.0),
            Color32::WHITE,
        );
    }

    pub(super) fn render_status_bar(&self, ui: &mut Ui) {
        let status_message = if let Some(ref file) = self.current_file {
            format!("Loaded {}", file.filename)
        } else {
            "Ready".to_string()
        };

        ui.horizontal(|ui| {
            let label_resp = ui.label(&status_message);
            if let Some(ref file) = self.current_file
                && let Some(ref path) = file.path
            {
                label_resp.on_hover_text(path.display().to_string());
            }

            if self.search_state.is_open && !self.search_state.query.trim().is_empty() {
                ui.separator();
                let match_info = if self.search_state.total_matches == 0 {
                    "0/0".to_string()
                } else {
                    format!(
                        "{}/{}",
                        self.search_state.active_index, self.search_state.total_matches
                    )
                };
                ui.label(
                    RichText::new(format!("Found: {}", match_info))
                        .strong()
                        .monospace(),
                );
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if let Some(ref file) = self.current_file {
                    let size_str = format_file_size(file.content.len());
                    ui.label(size_str);
                    ui.separator();

                    let pct = if self.max_scroll_offset <= 0.0 {
                        100
                    } else {
                        (self.current_scroll_ratio * 100.0)
                            .round()
                            .clamp(0.0, 100.0) as u32
                    };
                    ui.label(format!("{pct}%"));
                    ui.separator();
                }
            });
        });
    }

    pub(super) fn render_toast(&mut self, ctx: &egui::Context) {
        if let Some((msg, created_at)) = &self.toast {
            let elapsed = created_at.elapsed();
            if elapsed > Duration::from_secs(2) {
                self.toast = None;
                return;
            }

            // Calculate fade alpha
            let alpha = if elapsed > Duration::from_millis(1500) {
                1.0 - ((elapsed.as_millis() - 1500) as f32 / 500.0)
            } else {
                1.0
            };

            let bg_color = Color32::from_black_alpha((200.0 * alpha) as u8);
            let text_color = Color32::from_white_alpha((255.0 * alpha) as u8);

            egui::Area::new(Id::unique("toast_area"))
                .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -36.0])
                .order(egui::Order::Tooltip)
                .interactable(false)
                .show(ctx, |ui| {
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                    egui::Frame::new()
                        .fill(bg_color)
                        .corner_radius(CornerRadius::same(16))
                        .inner_margin(Margin::symmetric(16, 8))
                        .stroke(Stroke::new(
                            1.0,
                            Color32::from_white_alpha((50.0 * alpha) as u8),
                        ))
                        .show(ui, |ui| {
                            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                            ui.horizontal(|ui| {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(msg)
                                            .font(FontId::new(14.0, egui::FontFamily::Proportional))
                                            .color(text_color),
                                    )
                                    .wrap_mode(egui::TextWrapMode::Extend),
                                );
                            });
                        });
                });

            ctx.request_repaint();
        }
    }
}

/// A highlighted button, for the action that Enter takes.
fn default_button(ui: &mut Ui, text: &str) -> egui::Response {
    let selection = ui.visuals().selection;
    ui.add(
        egui::Button::new(RichText::new(text).color(selection.stroke.color))
            .fill(selection.bg_fill),
    )
}

pub fn format_file_size(bytes: usize) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    let b = bytes as f64;
    if b < KB {
        format!("{} B", bytes)
    } else if b < MB {
        format!("{:.1} KB", b / KB)
    } else if b < GB {
        format!("{:.1} MB", b / MB)
    } else {
        format!("{:.2} GB", b / GB)
    }
}
