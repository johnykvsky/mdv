//! Status bar, shortcuts dialog and toast notifications.

use std::time::Duration;

use egui::{Color32, CornerRadius, FontId, Id, Margin, RichText, Stroke, Ui};

use super::MdvApp;

impl MdvApp {
    pub(super) fn render_shortcuts_modal(&mut self, ctx: &egui::Context) {
        if !self.show_shortcuts_modal {
            return;
        }

        let mut should_close = false;
        let mut open = true;
        let cmd = super::cmd_label();
        let alt = super::alt_label();
        let home_end = if cfg!(target_os = "macos") {
            "Home / End (⌘↑ / ⌘↓)"
        } else {
            "Home / End"
        };
        egui::Window::new(format!(
            "Keyboard Shortcuts & Info — mdv v{}",
            env!("CARGO_PKG_VERSION")
        ))
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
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
                    if ui.button("Close").clicked() {
                        should_close = true;
                    }
                });
            });
        });

        if !open || should_close {
            self.show_shortcuts_modal = false;
        }
    }

    /// Asks before opening a linked file that might run code.
    pub(super) fn render_open_confirmation(&mut self, ctx: &egui::Context) {
        let Some(path) = self.pending_external.clone() else {
            return;
        };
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
                open = ui.button("Open").clicked();
            });
        });
        if open {
            self.open_externally(&path);
        }
        if open || cancel || modal.should_close() {
            self.pending_external = None;
        }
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
