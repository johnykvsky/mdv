//! Central panel: the rendered preview, the source view, or the empty state.

use egui::epaint::MarginF32;
use egui::{RichText, Ui, Vec2};
use egui_commonmark::{CommonMarkScrollOptions, CommonMarkViewer};

use super::toolbar::icon_button;
use super::{
    FontMode, MdvApp, ViewMode, WidthMode, preview_id, source_text_id, source_view, theme,
};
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

                    let pending_offset = self.pending_scroll_offset.take();
                    let pending_ratio = self.pending_scroll_ratio.take();
                    let mut copy_toast = false;

                    let (state, content_size, inner_rect) = match self.view_mode {
                        ViewMode::Preview => {
                            // Relative images are looked up next to the document.
                            let base_dir = file.path.as_ref().and_then(|p| p.parent());
                            let mut viewer = CommonMarkViewer::new()
                                .enable_scroll_to_heading(true)
                                .syntax_theme_light("base16-ocean.light")
                                .syntax_theme_dark("base16-ocean.dark");
                            if let Some(dir) = base_dir {
                                viewer = viewer.default_implicit_uri_scheme(format!(
                                    "file://{}/",
                                    dir.display().to_string().trim_end_matches('/')
                                ));
                            }
                            viewer =
                                match self.font_mode {
                                    FontMode::Sans => viewer
                                        .strong_families(theme::sans_bold(), theme::mono_bold()),
                                    FontMode::Mono => viewer
                                        .strong_families(theme::mono_bold(), theme::mono_bold()),
                                };

                            // Only the visible part is laid out each frame. Everything that
                            // moves text, other than the panel's width, must be in the key.
                            let layout_key = egui::util::hash((
                                &file.content,
                                base_dir,
                                base.to_bits(),
                                self.font_mode == FontMode::Mono,
                                horizontal_margin.to_bits(),
                                ctx.pixels_per_point().to_bits(),
                            ));
                            let options = CommonMarkScrollOptions::default()
                                .viewport_cache(true)
                                .vertical_scroll_offset(pending_offset)
                                .padding(MarginF32 {
                                    left: horizontal_margin,
                                    right: horizontal_margin,
                                    top: 16.0,
                                    bottom: 32.0,
                                })
                                .layout_key(layout_key);
                            let output = viewer.show_scrollable(
                                preview_id(),
                                ui,
                                &mut self.commonmark_cache,
                                &options,
                                &file.content,
                            );
                            (output.state, output.content_size, output.inner_rect)
                        }
                        ViewMode::Source => {
                            let mut scroll_area = egui::ScrollArea::vertical()
                                .id_salt("source_scroll")
                                .auto_shrink([false, false]);
                            if let Some(offset) = pending_offset {
                                scroll_area = scroll_area.vertical_scroll_offset(offset);
                            }
                            let output = scroll_area.show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.add_space(horizontal_margin);
                                    let content_width = ui.available_width() - horizontal_margin;
                                    ui.allocate_ui_with_layout(
                                        Vec2::new(content_width, ui.available_height()),
                                        egui::Layout::top_down(egui::Align::Min),
                                        |ui| {
                                            ui.add_space(16.0);
                                            copy_toast = source_view::show(
                                                ui,
                                                &file.content,
                                                &mut self.search_state,
                                                self.word_wrap,
                                                base,
                                                content_width,
                                            );
                                            ui.add_space(32.0);
                                        },
                                    );
                                });
                            });
                            (output.state, output.content_size, output.inner_rect)
                        }
                    };

                    if copy_toast {
                        self.set_toast("Copied selected text");
                    }

                    // Update scroll bounds and offsets
                    self.viewport_height = inner_rect.height();
                    let max_offset = (content_size.y - self.viewport_height).max(0.0);
                    self.max_scroll_offset = max_offset;
                    self.current_scroll_offset = state.clamped_offset().y;

                    // Calculate scroll ratio for synchronized view toggling
                    self.current_scroll_ratio = if max_offset > 0.0 {
                        (self.current_scroll_offset / max_offset).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };

                    // Restoring a relative position needs this view's height, which is
                    // only known now. Apply it and draw again before showing anything.
                    if let Some(ratio) = pending_ratio {
                        self.current_scroll_ratio = ratio;
                        if ctx.will_discard() {
                            // The height is not final yet.
                            self.pending_scroll_ratio = Some(ratio);
                        } else {
                            self.pending_scroll_offset = Some(ratio * max_offset);
                            ctx.request_discard("restore scroll position");
                            ctx.request_repaint();
                        }
                    }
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

        self.source_focused = ctx.memory(|m| m.focused()) == Some(source_text_id());

        if trigger_open_file {
            self.open_file_dialog(ctx);
        }
    }
}
