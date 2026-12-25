//! View, layout and font toggles.

use super::{FontMode, MdvApp, ViewMode, WidthMode};

impl MdvApp {
    pub fn toggle_view(&mut self) {
        self.pending_scroll_ratio = Some(self.current_scroll_ratio);
        self.search_state.reset(&mut self.commonmark_cache);
        self.view_mode = match self.view_mode {
            ViewMode::Preview => ViewMode::Source,
            ViewMode::Source => ViewMode::Preview,
        };
    }

    pub fn toggle_width(&mut self) {
        self.width_mode = match self.width_mode {
            WidthMode::Full => {
                self.set_toast("Width: Centered Column");
                WidthMode::Centered
            }
            WidthMode::Centered => {
                self.set_toast("Width: Full Window");
                WidthMode::Full
            }
        };
    }

    pub fn toggle_word_wrap(&mut self) {
        self.word_wrap = !self.word_wrap;
        self.set_toast(if self.word_wrap {
            "Word Wrap: ON"
        } else {
            "Word Wrap: OFF"
        });
    }

    pub fn toggle_font(&mut self) {
        self.font_mode = match self.font_mode {
            FontMode::Sans => {
                self.set_toast("Font: JetBrains Mono NL");
                FontMode::Mono
            }
            FontMode::Mono => {
                self.set_toast("Font: Source Sans 3");
                FontMode::Sans
            }
        };
    }

    pub fn toggle_zen_mode(&mut self, ctx: &egui::Context) {
        self.is_zen_mode = !self.is_zen_mode;
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.is_zen_mode));
        self.set_toast(if self.is_zen_mode {
            "Focus Mode ON (Esc or Z to exit)"
        } else {
            "Focus Mode OFF"
        });
    }

    /// The window manager can end fullscreen by itself. Zen mode ends with it.
    pub(super) fn follow_fullscreen(&mut self, ctx: &egui::Context) {
        let fullscreen = ctx.input(|i| i.viewport().fullscreen) == Some(true);
        if self.was_fullscreen && !fullscreen && self.is_zen_mode {
            self.is_zen_mode = false;
        }
        self.was_fullscreen = fullscreen;
    }
}
