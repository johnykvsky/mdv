//! Remembers how large the window was. eframe can do that too, but when the program ends in
//! fullscreen or maximized, it often takes that size for the normal one.

use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindowSize {
    /// Without the frame, when not maximized.
    pub size: [f32; 2],
    pub maximized: bool,
}

impl Default for WindowSize {
    fn default() -> Self {
        Self {
            size: [1020.0, 720.0],
            maximized: false,
        }
    }
}

/// Next to the settings that eframe keeps.
pub fn file() -> Option<PathBuf> {
    Some(eframe::storage_dir("mdv")?.join("window"))
}

impl WindowSize {
    pub fn load(file: &Path) -> Self {
        std::fs::read_to_string(file)
            .ok()
            .and_then(|text| Self::parse(&text))
            .unwrap_or_default()
    }

    fn parse(text: &str) -> Option<Self> {
        let mut words = text.split_whitespace();
        let mut side = || {
            let side = words.next()?.parse::<f32>().ok()?;
            (100.0..=20_000.0).contains(&side).then_some(side)
        };
        Some(Self {
            size: [side()?, side()?],
            maximized: words.next() == Some("maximized"),
        })
    }

    pub fn save(&self, file: &Path) -> std::io::Result<()> {
        let [width, height] = self.size;
        let state = if self.maximized {
            "maximized"
        } else {
            "normal"
        };
        if let Some(folder) = file.parent() {
            std::fs::create_dir_all(folder)?;
        }
        std::fs::write(file, format!("{width:.0} {height:.0} {state}\n"))
    }

    /// Takes over the size of the window, once per frame.
    pub fn note(&mut self, ctx: &egui::Context) {
        let (rect, maximized, fullscreen) = ctx.input(|i| {
            let window = i.viewport();
            (window.inner_rect, window.maximized, window.fullscreen)
        });
        if fullscreen == Some(true) {
            return;
        }
        self.maximized = maximized.unwrap_or(false);
        // While maximized, keep the size to go back to.
        if let Some(rect) = rect
            && !self.maximized
        {
            self.size = rect.size().into();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_only_the_normal_size_is_noted() {
        let mut window = WindowSize::default();
        let mut show = |size: [f32; 2], maximized, fullscreen| {
            let mut input = egui::RawInput::default();
            let info = input.viewports.entry(egui::ViewportId::ROOT).or_default();
            info.inner_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size.into()));
            info.maximized = Some(maximized);
            info.fullscreen = Some(fullscreen);
            egui::Context::default()
                .run_ui(input, |ui| window.note(ui.ctx()))
                .drop_without_applying_deltas();
            (window.size, window.maximized)
        };
        assert_eq!(show([900.0, 600.0], false, false), ([900.0, 600.0], false));
        assert_eq!(show([1900.0, 1000.0], false, true), ([900.0, 600.0], false));
        assert_eq!(show([1900.0, 980.0], true, false), ([900.0, 600.0], true));
        assert_eq!(show([1900.0, 1000.0], true, true), ([900.0, 600.0], true));
    }

    #[test]
    fn test_size_survives_a_restart() {
        let folder = std::env::temp_dir().join(format!("mdv-size-{}", std::process::id()));
        let file = folder.join("sub/window");
        assert_eq!(WindowSize::load(&file), WindowSize::default());
        let window = WindowSize {
            size: [900.0, 601.0],
            maximized: true,
        };
        window.save(&file).unwrap();
        assert_eq!(WindowSize::load(&file), window);
        for damaged in ["", "900", "900 x", "NaN 600", "0 0 normal", "1e9 600"] {
            std::fs::write(&file, damaged).unwrap();
            assert_eq!(WindowSize::load(&file), WindowSize::default(), "{damaged}");
        }
        std::fs::remove_dir_all(folder).unwrap();
    }
}
