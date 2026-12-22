mod app;
mod cli;
mod icons;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "linux")]
mod system_theme;
mod watcher;

use app::MdvApp;
use std::path::Path;

#[cfg(not(target_os = "linux"))]
fn ensure_window_focus() {}

#[cfg(target_os = "linux")]
fn ensure_window_focus() {
    // Some X11 window managers enforce Focus Stealing Prevention (FSP)
    // when launched from file managers like Double Commander.
    // If running under X11 and xdotool is present, send an external activation signal
    // as a fallback. Skip entirely on Wayland or if xdotool is missing.
    if std::env::var_os("WAYLAND_DISPLAY").is_some() {
        return;
    }

    std::thread::spawn(|| {
        let pid = std::process::id();
        for _ in 0..20 {
            std::thread::sleep(std::time::Duration::from_millis(50));
            match std::process::Command::new("xdotool")
                .args(["search", "--pid", &pid.to_string(), "--onlyvisible"])
                .output()
            {
                Ok(out) => {
                    if let Ok(stdout) = String::from_utf8(out.stdout)
                        && let Some(win_id) = stdout.lines().next()
                    {
                        let win_id = win_id.trim();
                        if !win_id.is_empty() {
                            let _ = std::process::Command::new("xdotool")
                                .args(["windowactivate", win_id])
                                .status();
                            break;
                        }
                    }
                }
                // If xdotool is not installed (NotFound) or cannot run, stop immediately
                Err(_) => break,
            }
        }
    });
}

fn load_icon() -> Option<egui::IconData> {
    let icon_bytes = include_bytes!("../icons/256x256.png");
    if let Ok(image) = image::load_from_memory(icon_bytes) {
        let rgba = image.to_rgba8();
        let (width, height) = rgba.dimensions();
        return Some(egui::IconData {
            rgba: rgba.into_raw(),
            width,
            height,
        });
    }
    None
}

/// A window shows one document, so further files each get their own process.
fn open_in_new_window(file: &Path) {
    let result = std::env::current_exe()
        .and_then(|exe| std::process::Command::new(exe).arg("--").arg(file).spawn());
    if let Err(error) = result {
        eprintln!("mdv: cannot open {}: {error}", file.display());
    }
}

fn main() -> eframe::Result<()> {
    let files = match cli::parse(std::env::args_os().skip(1)) {
        Ok(cli::Command::Help) => {
            println!("{}", cli::HELP);
            return Ok(());
        }
        Ok(cli::Command::Version) => {
            println!("mdv v{}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        Ok(cli::Command::Open(files)) => files,
        Err(error) => {
            eprintln!("mdv: {error}");
            std::process::exit(2);
        }
    };
    let mut files = files.into_iter();
    let target_file = files.next();
    for file in files {
        open_in_new_window(&file);
    }

    #[cfg(target_os = "linux")]
    system_theme::start();

    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1020.0, 720.0])
        .with_min_inner_size([500.0, 360.0])
        .with_title(format!("mdv v{}", env!("CARGO_PKG_VERSION")))
        .with_app_id("mdv")
        .with_active(true)
        .with_visible(true);

    if let Some(icon) = load_icon() {
        viewport = viewport.with_icon(icon);
    }

    let native_options = eframe::NativeOptions {
        viewport,
        // Only view settings are remembered (see app/settings.rs).
        persist_window: false,
        ..Default::default()
    };

    ensure_window_focus();

    #[cfg(target_os = "macos")]
    macos::install_event_handler();

    eframe::run_native(
        "mdv",
        native_options,
        Box::new(move |cc| {
            #[cfg(target_os = "macos")]
            {
                macos::install_delegate_handler();
                macos::set_egui_context(&cc.egui_ctx);
            }
            #[cfg(target_os = "linux")]
            system_theme::set_egui_context(&cc.egui_ctx);
            let app = MdvApp::new(cc, target_file);
            Ok(Box::new(app))
        }),
    )
}
