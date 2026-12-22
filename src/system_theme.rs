//! Light/dark preference of the Linux desktop.
//!
//! winit does not report the system theme on Linux, so it is read from the XDG
//! desktop portal, which also tells us when it changes. Other platforms report
//! their theme through egui.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU8, Ordering};

use egui::Theme;
use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::{OwnedValue, Value};

const APPEARANCE: &str = "org.freedesktop.appearance";
const COLOR_SCHEME: &str = "color-scheme";
const INTERFACE: &str = "org.gnome.desktop.interface";
const GTK_THEME: &str = "gtk-theme";

const UNKNOWN: u8 = 0;
const LIGHT: u8 = 1;
const DARK: u8 = 2;

static CURRENT: AtomicU8 = AtomicU8::new(UNKNOWN);
/// Used to repaint when the desktop theme changes.
static EGUI_CTX: OnceLock<egui::Context> = OnceLock::new();

/// The desktop's theme, or `None` if it is not known (yet).
pub fn current() -> Option<Theme> {
    match CURRENT.load(Ordering::Relaxed) {
        LIGHT => Some(Theme::Light),
        DARK => Some(Theme::Dark),
        _ => None,
    }
}

pub fn set_egui_context(ctx: &egui::Context) {
    let _ = EGUI_CTX.set(ctx.clone());
}

/// Reads the theme and follows its changes in a background thread. Without a
/// session bus or portal the theme just stays unknown.
pub fn start() {
    std::thread::spawn(|| {
        let _ = follow();
    });
}

fn follow() -> zbus::Result<()> {
    let connection = Connection::session()?;
    let proxy = Proxy::new(
        &connection,
        "org.freedesktop.portal.Desktop",
        "/org/freedesktop/portal/desktop",
        "org.freedesktop.portal.Settings",
    )?;
    // Subscribe first, so that a change right after reading is not missed.
    let changes = proxy.receive_signal("SettingChanged")?;
    update(&proxy);
    for change in changes {
        if let Ok((namespace, key, _)) = change.body().deserialize::<(String, String, OwnedValue)>()
            && ((namespace == APPEARANCE && key == COLOR_SCHEME)
                || (namespace == INTERFACE && key == GTK_THEME))
        {
            update(&proxy);
        }
    }
    Ok(())
}

fn update(proxy: &Proxy<'_>) {
    let read = |namespace: &str, key: &str| -> Option<OwnedValue> {
        proxy.call("Read", &(namespace, key)).ok()
    };
    let scheme = read(APPEARANCE, COLOR_SCHEME).and_then(|v| match inner(&v) {
        Value::U32(scheme) => Some(*scheme),
        _ => None,
    });
    let gtk_theme = read(INTERFACE, GTK_THEME).and_then(|v| match inner(&v) {
        Value::Str(name) => Some(name.to_string()),
        _ => None,
    });
    let theme = match resolve(scheme, gtk_theme.as_deref()) {
        Some(Theme::Light) => LIGHT,
        Some(Theme::Dark) => DARK,
        None => UNKNOWN,
    };
    if CURRENT.swap(theme, Ordering::Relaxed) != theme
        && let Some(ctx) = EGUI_CTX.get()
    {
        ctx.request_repaint();
    }
}

/// `Read` wraps its result in one variant more than needed.
fn inner<'a>(value: &'a Value<'a>) -> &'a Value<'a> {
    match value {
        Value::Value(value) => inner(value),
        value => value,
    }
}

/// `color-scheme` is 1 for dark, 2 for light and 0 for "no preference". Desktops
/// that only have a dark GTK theme report 0, so then the theme's name decides.
fn resolve(color_scheme: Option<u32>, gtk_theme: Option<&str>) -> Option<Theme> {
    match color_scheme {
        Some(1) => Some(Theme::Dark),
        Some(2) => Some(Theme::Light),
        _ => gtk_theme.map(|name| {
            if name.to_lowercase().contains("dark") {
                Theme::Dark
            } else {
                Theme::Light
            }
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resolve_theme() {
        assert_eq!(resolve(Some(1), Some("Adwaita")), Some(Theme::Dark));
        assert_eq!(resolve(Some(2), Some("Adwaita-dark")), Some(Theme::Light));
        assert_eq!(resolve(Some(0), Some("Mint-Y-Dark")), Some(Theme::Dark));
        assert_eq!(resolve(Some(0), Some("Adwaita")), Some(Theme::Light));
        assert_eq!(resolve(None, None), None);
    }

    #[test]
    fn test_unwraps_nested_variants() {
        let nested = Value::Value(Box::new(Value::U32(2)));
        assert_eq!(inner(&nested), &Value::U32(2));
    }
}
