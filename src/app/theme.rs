//! Light / dark palettes and embedded fonts.

use egui::Color32;

use super::{MdvApp, ThemeMode};

impl MdvApp {
    pub fn cycle_theme(&mut self, ctx: &egui::Context) {
        self.theme_mode = match self.theme_mode {
            ThemeMode::Auto => {
                self.set_toast("Theme: Light");
                ThemeMode::Light
            }
            ThemeMode::Light => {
                self.set_toast("Theme: Dark");
                ThemeMode::Dark
            }
            ThemeMode::Dark => {
                self.set_toast("Theme: System Auto");
                ThemeMode::Auto
            }
        };
        self.apply_theme(ctx);
    }

    pub fn apply_theme(&self, ctx: &egui::Context) {
        match self.theme_mode {
            ThemeMode::Auto => {
                let is_light = ctx.system_theme() == Some(egui::Theme::Light);
                if is_light {
                    ctx.set_visuals(Self::light_visuals());
                } else {
                    ctx.set_visuals(Self::dark_visuals());
                }
            }
            ThemeMode::Light => {
                ctx.set_visuals(Self::light_visuals());
            }
            ThemeMode::Dark => {
                ctx.set_visuals(Self::dark_visuals());
            }
        }
    }

    pub(super) fn dark_visuals() -> egui::Visuals {
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = Color32::from_rgb(22, 22, 26);
        visuals.window_fill = Color32::from_rgb(26, 26, 32);
        visuals.code.bg_color = Color32::from_rgb(36, 38, 46);
        visuals
    }

    pub(super) fn light_visuals() -> egui::Visuals {
        let mut visuals = egui::Visuals::light();
        visuals.panel_fill = Color32::from_rgb(252, 252, 253);
        visuals.window_fill = Color32::from_rgb(255, 255, 255);
        visuals
    }
}

pub(super) fn setup_custom_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    // Register Source Sans 3 (Modern Clean Humanist Sans - High Readability)
    fonts.font_data.insert(
        "SourceSans3-Regular".to_owned(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../../fonts/SourceSans3-Regular.ttf"
        ))),
    );
    fonts.font_data.insert(
        "SourceSans3-Bold".to_owned(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../../fonts/SourceSans3-Bold.ttf"
        ))),
    );

    // Register JetBrains Mono NL (Programmer's Font - No Ligatures)
    fonts.font_data.insert(
        "JetBrainsMonoNL-Regular".to_owned(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../../fonts/JetBrainsMonoNL-Regular.ttf"
        ))),
    );
    fonts.font_data.insert(
        "JetBrainsMonoNL-Bold".to_owned(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../../fonts/JetBrainsMonoNL-Bold.ttf"
        ))),
    );

    // Register Phosphor Icons (Regular vector icons)
    fonts.font_data.insert(
        "Phosphor".to_owned(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../../fonts/Phosphor.ttf"
        ))),
    );

    // Register dedicated Phosphor FontFamily
    fonts.families.insert(
        egui::FontFamily::Name("Phosphor".into()),
        vec!["Phosphor".to_owned()],
    );

    // Source Sans 3 as primary proportional font (with Phosphor fallback for icons)
    let prop_family = fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default();
    prop_family.insert(0, "SourceSans3-Regular".to_owned());
    prop_family.push("Phosphor".to_owned());

    // JetBrains Mono NL as primary monospace font (with Phosphor fallback for icons)
    let mono_family = fonts
        .families
        .entry(egui::FontFamily::Monospace)
        .or_default();
    mono_family.insert(0, "JetBrainsMonoNL-Regular".to_owned());
    mono_family.push("Phosphor".to_owned());

    ctx.set_fonts(fonts);
}
