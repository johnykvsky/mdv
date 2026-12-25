//! Find-in-document state, matching and the search bar.

use egui::{FontId, Key, RichText, Ui, Vec2};
use egui_commonmark::CommonMarkCache;

use super::toolbar::icon_button;
use super::{MdvApp, ViewMode, preview_id};
use crate::icons;

#[derive(Default, Debug, Clone)]
pub struct SearchState {
    pub is_open: bool,
    pub query: String,
    pub active_index: usize,
    pub total_matches: usize,
    pub focus_requested: bool,
    pub should_scroll_source: bool,
    pub matches_source: Vec<std::ops::Range<usize>>,
}

impl SearchState {
    pub fn reset(&mut self, cache: &mut CommonMarkCache) {
        self.is_open = false;
        self.query.clear();
        self.active_index = 0;
        self.total_matches = 0;
        self.focus_requested = false;
        self.should_scroll_source = false;
        self.matches_source.clear();
        let sc = cache.search_cache_mut(&preview_id());
        sc.search_query.clear();
        sc.search_ranges.clear();
        sc.active_match = None;
        sc.active_search_range = None;
    }
}

impl MdvApp {
    pub fn perform_search(&mut self) {
        let source_id = preview_id();
        if self.search_state.query.trim().is_empty() {
            self.search_state.total_matches = 0;
            self.search_state.active_index = 0;
            self.search_state.matches_source.clear();
            let sc = self.commonmark_cache.search_cache_mut(&source_id);
            sc.search_query.clear();
            sc.search_ranges.clear();
            sc.active_match = None;
            sc.active_search_range = None;
            return;
        }

        if let Some(ref file) = self.current_file {
            match self.view_mode {
                ViewMode::Preview => {
                    let sc = self.commonmark_cache.search_cache_mut(&source_id);
                    sc.search_query.clone_from(&self.search_state.query);
                    self.commonmark_cache
                        .update_search_matches(&source_id, &file.content);
                    let ranges = self.commonmark_cache.search_ranges(&source_id);
                    self.search_state.total_matches = ranges.len();
                    self.search_state.active_index = self
                        .commonmark_cache
                        .active_match(&source_id)
                        .map(|idx| idx + 1)
                        .unwrap_or(if ranges.is_empty() { 0 } else { 1 });
                }
                ViewMode::Source => {
                    self.search_state.matches_source =
                        find_case_insensitive_matches(&file.content, &self.search_state.query);
                    self.search_state.total_matches = self.search_state.matches_source.len();
                    if self.search_state.total_matches > 0 {
                        self.search_state.active_index = 1;
                        self.search_state.should_scroll_source = true;
                    } else {
                        self.search_state.active_index = 0;
                    }
                }
            }
        }
    }

    /// Recomputes matches after the content changed, keeping the view where it is.
    pub(super) fn refresh_search(&mut self) {
        if self.search_state.query.trim().is_empty() {
            return;
        }
        let previous_index = self.search_state.active_index;
        self.perform_search();

        // Both search paths ask to scroll to the active match; cancel that.
        match self.view_mode {
            ViewMode::Preview => {
                self.commonmark_cache
                    .search_cache_mut(&preview_id())
                    .take_pending_scroll_to_active_match();
            }
            ViewMode::Source => {
                let total = self.search_state.total_matches;
                if total > 0 {
                    self.search_state.active_index = previous_index.clamp(1, total);
                }
                self.search_state.should_scroll_source = false;
            }
        }
    }

    pub fn navigate_search_match(&mut self, delta: isize) {
        if self.search_state.total_matches == 0 {
            return;
        }
        match self.view_mode {
            ViewMode::Preview => {
                let source_id = preview_id();
                self.commonmark_cache.go_to_match(&source_id, delta);
                self.search_state.active_index = self
                    .commonmark_cache
                    .active_match(&source_id)
                    .map(|idx| idx + 1)
                    .unwrap_or(0);
            }
            ViewMode::Source => {
                let len = self.search_state.total_matches as isize;
                let current_0 = (self.search_state.active_index.saturating_sub(1)) as isize;
                let next_0 = (current_0 + delta).rem_euclid(len) as usize;
                self.search_state.active_index = next_0 + 1;
                self.search_state.should_scroll_source = true;
            }
        }
    }

    pub(super) fn render_search_bar(&mut self, ui: &mut Ui, _ctx: &egui::Context) {
        let mut do_nav_next = false;
        let mut do_nav_prev = false;
        let mut do_close = false;

        ui.horizontal(|ui| {
            ui.add_space(4.0);
            ui.label(
                RichText::new(icons::MAGNIFYING_GLASS)
                    .font(FontId::new(15.0, egui::FontFamily::Name("Phosphor".into()))),
            );

            let text_edit = egui::TextEdit::singleline(&mut self.search_state.query)
                .hint_text("Find in document... (Enter/F3: next, Shift+Enter/Shift+F3: prev)")
                .desired_width(280.0)
                .id_salt("search_query_input");

            let response = ui.add(text_edit);

            if self.search_state.focus_requested {
                response.request_focus();
                self.search_state.focus_requested = false;
            }

            if response.changed() {
                self.perform_search();
            }

            // Enter takes the focus away from the field.
            if response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                response.request_focus();
                if ui.input(|i| i.modifiers.shift) {
                    do_nav_prev = true;
                } else {
                    do_nav_next = true;
                }
            }

            // Match count indicator
            if !self.search_state.query.trim().is_empty() {
                let (count_text, color) = if self.search_state.total_matches == 0 {
                    ("0/0 (No matches)".to_string(), ui.visuals().error_fg_color)
                } else {
                    (
                        format!(
                            "{}/{}",
                            self.search_state.active_index, self.search_state.total_matches
                        ),
                        ui.visuals().text_color(),
                    )
                };
                ui.label(
                    RichText::new(count_text)
                        .color(color)
                        .monospace()
                        .size(13.0),
                );
            }

            ui.add_space(6.0);

            // Previous button (▲)
            let prev_btn = ui
                .add_enabled(
                    self.search_state.total_matches > 0,
                    egui::Button::new("▲").min_size(Vec2::new(24.0, 20.0)),
                )
                .on_hover_text("Previous match (Shift+Enter / Shift+F3)");
            if prev_btn.clicked() {
                do_nav_prev = true;
            }

            // Next button (▼)
            let next_btn = ui
                .add_enabled(
                    self.search_state.total_matches > 0,
                    egui::Button::new("▼").min_size(Vec2::new(24.0, 20.0)),
                )
                .on_hover_text("Next match (Enter / F3)");
            if next_btn.clicked() {
                do_nav_next = true;
            }

            // Close button (✕)
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if icon_button(ui, icons::X, "")
                    .on_hover_text("Close search (Esc)")
                    .clicked()
                {
                    do_close = true;
                }
            });
        });

        if do_close {
            self.search_state.reset(&mut self.commonmark_cache);
        } else if do_nav_next {
            self.navigate_search_match(1);
        } else if do_nav_prev {
            self.navigate_search_match(-1);
        }
    }
}

pub fn find_case_insensitive_matches(haystack: &str, needle: &str) -> Vec<std::ops::Range<usize>> {
    if needle.is_empty() || haystack.is_empty() {
        return Vec::new();
    }
    let needle_lower = needle.to_lowercase();
    let needle_chars: Vec<char> = needle_lower.chars().collect();
    let haystack_chars: Vec<(usize, char)> = haystack.char_indices().collect();
    let mut matches = Vec::new();

    if haystack_chars.len() < needle_chars.len() {
        return matches;
    }

    let mut i = 0;
    while i <= haystack_chars.len() - needle_chars.len() {
        let is_match = needle_chars
            .iter()
            .enumerate()
            .all(|(idx, &nc)| haystack_chars[i + idx].1.to_lowercase().any(|c| c == nc));
        if is_match {
            let start = haystack_chars[i].0;
            let end = if i + needle_chars.len() < haystack_chars.len() {
                haystack_chars[i + needle_chars.len()].0
            } else {
                haystack.len()
            };
            matches.push(start..end);
            i += needle_chars.len();
        } else {
            i += 1;
        }
    }
    matches
}
