//! Global keyboard and mouse shortcuts.

use egui::{Key, PointerButton};

use super::MdvApp;
use super::settings::{DEFAULT_FONT_SIZE, FONT_SIZES};

fn help_pressed(i: &egui::InputState) -> bool {
    i.key_pressed(Key::Questionmark) || (i.modifiers.shift && i.key_pressed(Key::Slash))
}

/// macOS: Cmd+W.
fn close_window_pressed(i: &egui::InputState) -> bool {
    cfg!(target_os = "macos") && i.modifiers.command_only() && i.key_pressed(Key::W)
}

impl MdvApp {
    pub fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        // Nothing else reacts while a question is waiting for an answer.
        if self.pending_external.is_some() {
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                self.pending_external = None;
            }
            // A key still held down from before must not answer the question.
            ctx.input_mut(|i| {
                i.events.retain(|event| {
                    !matches!(
                        event,
                        egui::Event::Key {
                            key: Key::Enter | Key::Space,
                            repeat: true,
                            ..
                        }
                    )
                });
            });
            return;
        }

        // The help takes the whole keyboard too, so keys don't change what is behind it.
        if self.show_shortcuts_modal {
            let (close_help, close_window) = ctx.input(|i| {
                (
                    i.key_pressed(Key::Escape) || i.key_pressed(Key::Enter) || help_pressed(i),
                    close_window_pressed(i),
                )
            });
            if close_window {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            } else if close_help {
                self.show_shortcuts_modal = false;
            }
            return;
        }

        // The source view is read-only: a click there (e.g. to select text) takes
        // keyboard focus, but must not turn off the shortcuts.
        let source_focused = self.source_focused;
        let wants_keyboard = ctx.egui_wants_keyboard_input() && !source_focused;
        // Shift + arrows / Home / End extend the selection in the source view.
        let selecting = source_focused && ctx.input(|i| i.modifiers.shift);
        let mut do_escape = false;
        let mut scroll_arrow_delta = 0.0;
        let mut scroll_page_delta = 0.0;
        let mut do_home = false;
        let mut do_end = false;
        let mut do_back = false;
        let mut do_toggle_view = false;
        let mut do_toggle_width = false;
        let mut do_toggle_word_wrap = false;
        let mut do_toggle_font = false;
        let mut do_open_dialog = false;
        let mut do_cycle_theme = false;
        let mut do_toggle_zen = false;
        let mut do_show_help = false;
        let mut font_delta = 0.0;
        let mut font_reset = false;
        let mut do_toggle_search = false;
        let mut do_search_next = false;
        let mut do_search_prev = false;
        let mut do_close_window = false;

        // 1. Collect inputs inside short ctx.input scope
        ctx.input(|i| {
            if i.key_pressed(Key::Escape) {
                do_escape = true;
            }

            // macOS fullscreen convention: Cmd+Ctrl+F toggles Zen mode
            let mac_fullscreen = cfg!(target_os = "macos")
                && i.modifiers.mac_cmd
                && i.modifiers.ctrl
                && i.key_pressed(Key::F);

            // Cmd/Ctrl+F: Open / focus search
            if !mac_fullscreen && i.modifiers.command && i.key_pressed(Key::F) {
                do_toggle_search = true;
            }

            // macOS: Cmd+W closes the window
            if close_window_pressed(i) {
                do_close_window = true;
            }

            // F3 / Shift+F3: Next / Previous search match
            if i.key_pressed(Key::F3) {
                if i.modifiers.shift {
                    do_search_prev = true;
                } else {
                    do_search_next = true;
                }
            }

            // Keyboard document scrolling: ArrowUp / ArrowDown, PageUp / PageDown, Home / End
            if !wants_keyboard && !selecting {
                let up_presses = if !i.modifiers.command && !i.modifiers.alt {
                    i.num_presses(Key::ArrowUp)
                } else {
                    0
                };
                let down_presses = if !i.modifiers.command && !i.modifiers.alt {
                    i.num_presses(Key::ArrowDown)
                } else {
                    0
                };
                if up_presses > 0 || down_presses > 0 {
                    scroll_arrow_delta = (down_presses as f32 - up_presses as f32) * 48.0;
                }

                let pgup_presses = if !i.modifiers.alt {
                    i.num_presses(Key::PageUp)
                } else {
                    0
                };
                let pgdown_presses = if !i.modifiers.alt {
                    i.num_presses(Key::PageDown)
                } else {
                    0
                };
                if pgup_presses > 0 || pgdown_presses > 0 {
                    let page_step = (self.viewport_height * 0.85).max(300.0);
                    scroll_page_delta = (pgdown_presses as f32 - pgup_presses as f32) * page_step;
                }

                // Home/End, plus Cmd+Up/Down on macOS (Mac keyboards often lack Home/End keys)
                let mac_cmd = cfg!(target_os = "macos") && i.modifiers.command;
                if i.key_pressed(Key::Home) || (mac_cmd && i.key_pressed(Key::ArrowUp)) {
                    do_home = true;
                } else if i.key_pressed(Key::End) || (mac_cmd && i.key_pressed(Key::ArrowDown)) {
                    do_end = true;
                }
            }

            // Alt + Left or Backspace: Go back in history (Backspace only when not typing)
            if (i.modifiers.alt && i.key_pressed(Key::ArrowLeft))
                || (!wants_keyboard && i.key_pressed(Key::Backspace))
                || i.pointer.button_pressed(PointerButton::Extra1)
            {
                do_back = true;
            }

            // Cmd/Ctrl+E or Tab: Toggle preview/source (Tab only when not typing)
            if (i.modifiers.command && i.key_pressed(Key::E))
                || (!wants_keyboard && i.key_pressed(Key::Tab))
            {
                do_toggle_view = true;
            }

            // W: Toggle Width (without cmd/alt, not while typing)
            if !wants_keyboard && !i.modifiers.command && !i.modifiers.alt && i.key_pressed(Key::W)
            {
                do_toggle_width = true;
            }

            // Alt + Z: Toggle Word Wrap
            if i.modifiers.alt && i.key_pressed(Key::Z) {
                do_toggle_word_wrap = true;
            }

            // F: Toggle Font (without cmd/alt, not while typing)
            if !wants_keyboard && !i.modifiers.command && !i.modifiers.alt && i.key_pressed(Key::F)
            {
                do_toggle_font = true;
            }

            // Cmd/Ctrl+O: Open file
            if i.modifiers.command && i.key_pressed(Key::O) {
                do_open_dialog = true;
            }

            // Cmd/Ctrl+T: Cycle Theme
            if i.modifiers.command && i.key_pressed(Key::T) {
                do_cycle_theme = true;
            }

            // Zen mode: F11 (Cmd+Ctrl+F on macOS, where F11 is Show Desktop) or Z (not while typing)
            if mac_fullscreen
                || (!cfg!(target_os = "macos") && i.key_pressed(Key::F11))
                || (!wants_keyboard
                    && !i.modifiers.command
                    && !i.modifiers.alt
                    && i.key_pressed(Key::Z))
            {
                do_toggle_zen = true;
            }

            // ?: Shortcuts help (only when not typing)
            if !wants_keyboard && help_pressed(i) {
                do_show_help = true;
            }

            // Font Size: Cmd/Ctrl + Plus / Minus / 0
            if i.modifiers.command && (i.key_pressed(Key::Plus) || i.key_pressed(Key::Equals)) {
                font_delta = 1.0;
            } else if i.modifiers.command && i.key_pressed(Key::Minus) {
                font_delta = -1.0;
            } else if i.modifiers.command && i.key_pressed(Key::Num0) {
                font_reset = true;
            }
        });

        // The keys scroll the page, so they must not move the text cursor as well.
        if source_focused && !selecting {
            ctx.input_mut(|i| {
                i.events.retain(|event| {
                    !matches!(
                        event,
                        egui::Event::Key {
                            key: Key::ArrowUp | Key::ArrowDown | Key::Home | Key::End,
                            ..
                        }
                    )
                });
            });
        }

        // 2. Safely execute actions OUTSIDE ctx.input lock
        if do_close_window {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }

        if do_escape {
            if self.search_state.is_open {
                self.search_state.reset(&mut self.commonmark_cache);
            } else if source_focused {
                // egui takes the focus away; only the next Esc leaves or closes.
            } else if self.is_zen_mode {
                self.toggle_zen_mode();
            } else {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            return;
        }

        if do_toggle_search {
            self.search_state.is_open = true;
            self.search_state.focus_requested = true;
            if !self.search_state.query.trim().is_empty() {
                self.perform_search();
            }
        }

        if do_search_next {
            if self.search_state.is_open {
                self.navigate_search_match(1);
            } else {
                self.search_state.is_open = true;
                self.search_state.focus_requested = true;
                if !self.search_state.query.trim().is_empty() {
                    self.perform_search();
                }
            }
        }

        if do_search_prev && self.search_state.is_open {
            self.navigate_search_match(-1);
        }

        if scroll_arrow_delta != 0.0 {
            let target = (self.current_scroll_offset + scroll_arrow_delta)
                .clamp(0.0, self.max_scroll_offset);
            self.pending_scroll_offset = Some(target);
        } else if scroll_page_delta != 0.0 {
            let target =
                (self.current_scroll_offset + scroll_page_delta).clamp(0.0, self.max_scroll_offset);
            self.pending_scroll_offset = Some(target);
        } else if do_home {
            self.pending_scroll_offset = Some(0.0);
        } else if do_end {
            self.pending_scroll_offset = Some(self.max_scroll_offset);
        }

        if do_back {
            self.go_back(ctx);
        }
        if do_toggle_view && self.current_file.is_some() {
            self.toggle_view();
            // Tab would also move the focus to a button, which then blocks shortcuts.
            ctx.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
        }
        if do_toggle_width {
            self.toggle_width();
        }
        if do_toggle_word_wrap {
            self.toggle_word_wrap();
        }
        if do_toggle_font {
            self.toggle_font();
        }
        if do_open_dialog {
            self.open_file_dialog(ctx);
        }
        if do_cycle_theme {
            self.cycle_theme(ctx);
        }
        if do_toggle_zen {
            self.toggle_zen_mode();
        }
        if do_show_help {
            self.show_shortcuts_modal = true;
        }
        if font_delta != 0.0 {
            self.font_size =
                (self.font_size + font_delta).clamp(*FONT_SIZES.start(), *FONT_SIZES.end());
            self.set_toast(format!("Font Size: {:.0}px", self.font_size));
        } else if font_reset {
            self.font_size = DEFAULT_FONT_SIZE;
            self.set_toast(format!("Font Size: {DEFAULT_FONT_SIZE:.0}px (Reset)"));
        }
    }
}
