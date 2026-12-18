//! Central panel: the rendered preview, the source view, or the empty state.

use egui::{RichText, Ui, Vec2};
use egui_commonmark::CommonMarkViewer;

use super::toolbar::icon_button;
use super::{FontMode, MdvApp, ThemeMode, ViewMode, WidthMode, preview_id, source_view};
use crate::icons;

impl MdvApp {
    pub(super) fn render_document(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        let mut trigger_open_file = false;
        let cmd = super::cmd_label();
        let panel_bg = ui.visuals().panel_fill;
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(panel_bg))
            .show(ui, |ui| {
                // Apply dynamic font size and family
                let base = self.font_size;
                let family = if self.font_mode == FontMode::Mono {
                    egui::FontFamily::Monospace
                } else {
                    egui::FontFamily::Proportional
                };

                let mut text_styles = std::collections::BTreeMap::new();
                text_styles.insert(
                    egui::TextStyle::Heading,
                    egui::FontId::new(base * 1.5, family.clone()),
                );
                text_styles.insert(
                    egui::TextStyle::Body,
                    egui::FontId::new(base, family.clone()),
                );
                text_styles.insert(
                    egui::TextStyle::Monospace,
                    egui::FontId::new(base * 0.95, egui::FontFamily::Monospace),
                );
                text_styles.insert(
                    egui::TextStyle::Button,
                    egui::FontId::new(base * 0.88, family.clone()),
                );
                text_styles.insert(
                    egui::TextStyle::Small,
                    egui::FontId::new(base * 0.75, family.clone()),
                );

                ui.style_mut().text_styles = text_styles;

                if self.font_mode == FontMode::Mono {
                    ui.style_mut().override_font_id =
                        Some(egui::FontId::new(base, egui::FontFamily::Monospace));
                } else {
                    ui.style_mut().override_font_id = None;
                }

                if let Some(ref file) = self.current_file {
                    // Compute column width and margins
                    let available_width = ui.available_width();
                    let centered_max_width = 860.0;
                    let horizontal_margin = if self.width_mode == WidthMode::Centered {
                        ((available_width - centered_max_width) / 2.0).max(24.0)
                    } else {
                        24.0
                    };

                    // ScrollArea with relative scroll synchronization and keyboard scrolling
                    let mut scroll_area = egui::ScrollArea::vertical().auto_shrink([false, false]);

                    if let Some(target) = self.pending_scroll_offset.take() {
                        scroll_area = scroll_area.vertical_scroll_offset(target);
                    } else if let Some(ratio) = self.pending_scroll_ratio.take() {
                        let target_offset = ratio * self.max_scroll_offset;
                        scroll_area = scroll_area.vertical_scroll_offset(target_offset);
                    }

                    let mut copy_toast = false;

                    let scroll_output = scroll_area.show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.add_space(horizontal_margin);

                            let content_width = if self.width_mode == WidthMode::Centered {
                                centered_max_width.min(ui.available_width() - horizontal_margin)
                            } else {
                                ui.available_width() - horizontal_margin
                            };

                            ui.allocate_ui_with_layout(
                                Vec2::new(content_width, ui.available_height()),
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| {
                                    ui.add_space(16.0);

                                    match self.view_mode {
                                        ViewMode::Preview => {
                                            let mut viewer = CommonMarkViewer::new()
                                                .enable_scroll_to_heading(true);
                                            viewer = match self.theme_mode {
                                                ThemeMode::Light => {
                                                    viewer.syntax_theme_light("base16-ocean.light")
                                                }
                                                _ => viewer.syntax_theme_dark("base16-ocean.dark"),
                                            };
                                            viewer.show_with_id(
                                                preview_id(),
                                                ui,
                                                &mut self.commonmark_cache,
                                                &file.content,
                                            );
                                        }
                                        ViewMode::Source => {
                                            copy_toast = source_view::show(
                                                ui,
                                                &file.content,
                                                &mut self.search_state,
                                                self.word_wrap,
                                                base,
                                                content_width,
                                            );
                                        }
                                    }

                                    ui.add_space(32.0);
                                },
                            );
                        });
                    });

                    if copy_toast {
                        self.set_toast("Copied selected text");
                    }

                    // Update scroll bounds and offsets
                    self.viewport_height = scroll_output.inner_rect.height();
                    let max_offset = (scroll_output.content_size.y - self.viewport_height).max(0.0);
                    self.max_scroll_offset = max_offset;
                    self.current_scroll_offset = scroll_output.state.clamped_offset().y;

                    // Calculate scroll ratio for synchronized view toggling
                    self.current_scroll_ratio = if max_offset > 0.0 {
                        (self.current_scroll_offset / max_offset).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                } else {
                    // Option A: Subtle centered prompt with an "Open File" button
                    ui.centered_and_justified(|ui| {
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new("No document open")
                                    .size(base * 1.35)
                                    .strong()
                                    .color(ui.visuals().text_color()),
                            );
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new("Open a Markdown file to start reading")
                                    .size(base * 0.95)
                                    .color(ui.visuals().weak_text_color()),
                            );
                            ui.add_space(18.0);
                            let open_label = format!("Open File ({cmd}+O)");
                            if icon_button(ui, icons::FOLDER_OPEN, &open_label)
                                .on_hover_text(format!("Open Markdown File ({cmd}+O)"))
                                .clicked()
                            {
                                trigger_open_file = true;
                            }
                            ui.add_space(12.0);
                            ui.label(
                                RichText::new("Press ? for keyboard shortcuts")
                                    .size(base * 0.82)
                                    .color(ui.visuals().weak_text_color()),
                            );
                        });
                    });
                }
            });

        if trigger_open_file {
            self.open_file_dialog(ctx);
        }
    }
}
