//! Top toolbar.

use egui::{Color32, FontId, RichText, Ui, Vec2, WidgetInfo};

use super::{FontMode, MdvApp, ThemeMode, ViewMode, WidthMode};
use crate::icons;

impl MdvApp {
    pub(super) fn render_toolbar(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        ui.horizontal(|ui| {
            // The padding is part of the button's background under the mouse, so it replaces most of the gap.
            ui.spacing_mut().button_padding = Vec2::new(4.0, 3.0);
            ui.spacing_mut().item_spacing = Vec2::new(2.0, 0.0);

            let back = match self.history.last() {
                Some(prev) => format!("Back to {}   (Backspace or Alt+←)", prev.filename),
                None => "Back   (Backspace or Alt+←)".to_owned(),
            };
            if tool(
                ui,
                icons::ARROW_LEFT,
                &back,
                false,
                !self.history.is_empty(),
            ) {
                self.go_back(ctx);
            }
            if tool(ui, icons::FOLDER_OPEN, "Open file   (Ctrl+O)", false, true) {
                self.open_file_dialog(ctx);
            }
            ui.separator();
            if tool(
                ui,
                icons::MAGNIFYING_GLASS,
                "Find in document   (Ctrl+F)",
                self.search_state.is_open,
                true,
            ) {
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
            ui.separator();
            let open = self.current_file.is_some();
            let preview = self.view_mode == ViewMode::Preview;
            if tool(ui, icons::EYE, "Preview   (Ctrl+E or Tab)", preview, open) && !preview {
                self.toggle_view();
            }
            if tool(
                ui,
                icons::CODE,
                "Markdown source   (Ctrl+E or Tab)",
                !preview,
                open,
            ) && preview
            {
                self.toggle_view();
            }
            if !preview
                && tool(
                    ui,
                    icons::ARROW_U_DOWN_LEFT,
                    "Word wrap   (Alt+Z)",
                    self.word_wrap,
                    true,
                )
            {
                self.toggle_word_wrap();
            }
            ui.separator();
            let (icon, tip) = match self.width_mode {
                WidthMode::Full => (icons::ARROWS_HORIZONTAL, "Width: full window   (W)"),
                WidthMode::Centered => (
                    icons::ARROWS_IN_LINE_HORIZONTAL,
                    "Width: centered column   (W)",
                ),
            };
            if tool(ui, icon, tip, false, true) {
                self.toggle_width();
            }
            let tip = match self.font_mode {
                FontMode::Sans => "Font: Source Sans 3   (F)",
                FontMode::Mono => "Font: JetBrains Mono NL   (F)",
            };
            if tool(ui, icons::TEXT_AA, tip, false, true) {
                self.toggle_font();
            }
            let (icon, tip) = match self.theme_mode {
                ThemeMode::Auto => (icons::CIRCLE_HALF, "Theme: auto   (Ctrl+T)"),
                ThemeMode::Light => (icons::SUN, "Theme: light   (Ctrl+T)"),
                ThemeMode::Dark => (icons::MOON, "Theme: dark   (Ctrl+T)"),
            };
            if tool(ui, icon, tip, false, true) {
                self.cycle_theme(ctx);
            }
            let icon = if self.is_zen_mode {
                icons::CORNERS_IN
            } else {
                icons::CORNERS_OUT
            };
            if tool(ui, icon, "Zen mode   (F11 or Z)", false, true) {
                self.toggle_zen_mode(ctx);
            }
            ui.separator();
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if tool(
                    ui,
                    icons::QUESTION,
                    "Keyboard shortcuts and about   (?)",
                    false,
                    true,
                ) {
                    self.show_shortcuts_modal = true;
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    self.render_file_name(ui);
                });
            });
        });
    }

    /// Name of the document and whether it is reloaded. A long name is cut, so that the rest fits.
    fn render_file_name(&self, ui: &mut Ui) {
        let Some(file) = &self.current_file else {
            let text = RichText::new("No document open").italics().weak();
            ui.add(egui::Label::new(text).truncate());
            return;
        };
        let state = file.path.is_some().then(|| {
            if self.watcher.is_none() {
                (
                    ui.visuals().weak_text_color(),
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
            }
        });
        let state_width = state.map_or(0.0, |(color, label, _)| {
            let font = egui::TextStyle::Small.resolve(ui.style());
            let galley = ui.painter().layout_no_wrap(label.to_owned(), font, color);
            galley.size().x + ui.spacing().item_spacing.x
        });
        ui.scope(|ui| {
            ui.set_max_width((ui.available_width() - state_width).max(0.0));
            let name = RichText::new(&file.filename)
                .strong()
                .color(ui.visuals().text_color());
            ui.add(egui::Label::new(name).truncate());
        });
        if let Some((color, label, hint)) = state {
            ui.colored_label(color, RichText::new(label).small())
                .on_hover_text(hint);
        }
    }
}

/// Icon button without a frame until the mouse is over it; true when clicked.
/// `tip` is also its name for screen readers.
fn tool(ui: &mut Ui, icon: &str, tip: &str, on: bool, enabled: bool) -> bool {
    let font = FontId::new(18.0, egui::FontFamily::Name("Phosphor".into()));
    let button = egui::Button::new(RichText::new(icon).font(font))
        .selected(on)
        .frame_when_inactive(on);
    let response = ui.add_enabled(enabled, button);
    response.widget_info(|| WidgetInfo::selected(egui::Role::Button, enabled, on, tip));
    response
        .on_hover_text(tip)
        .on_disabled_hover_text(tip)
        .clicked()
}

/// Button with a frame, an icon and a text.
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
