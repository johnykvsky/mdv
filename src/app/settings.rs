//! Remembers view settings between launches. The size of the window is in `window_size.rs`.

use super::{FontMode, MdvApp, ThemeMode, WidthMode};

const THEME: &str = "theme";
const FONT: &str = "font";
const FONT_SIZE: &str = "font_size";
const WIDTH: &str = "width";
const WORD_WRAP: &str = "word_wrap";

pub(super) const DEFAULT_FONT_SIZE: f32 = 16.0;
pub(super) const FONT_SIZES: std::ops::RangeInclusive<f32> = 10.0..=32.0;

impl MdvApp {
    /// Missing or unknown values keep their defaults.
    pub(super) fn load_settings(&mut self, storage: &dyn eframe::Storage) {
        let get = |key| storage.get_string(key);
        match get(THEME).as_deref() {
            Some("auto") => self.theme_mode = ThemeMode::Auto,
            Some("light") => self.theme_mode = ThemeMode::Light,
            Some("dark") => self.theme_mode = ThemeMode::Dark,
            _ => {}
        }
        match get(FONT).as_deref() {
            Some("sans") => self.font_mode = FontMode::Sans,
            Some("mono") => self.font_mode = FontMode::Mono,
            _ => {}
        }
        match get(WIDTH).as_deref() {
            Some("full") => self.width_mode = WidthMode::Full,
            Some("centered") => self.width_mode = WidthMode::Centered,
            _ => {}
        }
        if let Some(size) = get(FONT_SIZE).and_then(|s| s.parse::<f32>().ok())
            && FONT_SIZES.contains(&size)
        {
            self.font_size = size;
        }
        if let Some(wrap) = get(WORD_WRAP).and_then(|s| s.parse().ok()) {
            self.word_wrap = wrap;
        }
    }

    pub(super) fn save_settings(&self, storage: &mut dyn eframe::Storage) {
        let theme = match self.theme_mode {
            ThemeMode::Auto => "auto",
            ThemeMode::Light => "light",
            ThemeMode::Dark => "dark",
        };
        let font = match self.font_mode {
            FontMode::Sans => "sans",
            FontMode::Mono => "mono",
        };
        let width = match self.width_mode {
            WidthMode::Full => "full",
            WidthMode::Centered => "centered",
        };
        storage.set_string(THEME, theme.to_owned());
        storage.set_string(FONT, font.to_owned());
        storage.set_string(WIDTH, width.to_owned());
        storage.set_string(FONT_SIZE, self.font_size.to_string());
        storage.set_string(WORD_WRAP, self.word_wrap.to_string());
    }
}
