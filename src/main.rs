mod app;
mod cli;
mod icons;
mod startup_notify;
mod system_theme;
mod text;
mod watcher;
mod window_size;

use app::MdvApp;
use std::path::Path;
use window_size::WindowSize;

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
    // Before anything is started that would inherit it.
    let startup_id = startup_notify::take_startup_id();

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

    let size_file = window_size::file();
    let window = size_file
        .as_deref()
        .map(WindowSize::load)
        .unwrap_or_default();
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size(window.size)
        .with_maximized(window.maximized)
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
        // See window_size.rs.
        persist_window: false,
        ..Default::default()
    };

    eframe::run_native(
        "mdv",
        native_options,
        Box::new(move |cc| {
            {
                use raw_window_handle::HasWindowHandle as _;
                let window = cc.window_handle().ok().map(|handle| handle.as_raw());
                startup_notify::complete_startup(window, startup_id.as_deref());
            }
            let mut app = MdvApp::new(cc, target_file);
            app.window = window;
            app.saved_window = window;
            app.size_file = size_file;
            Ok(Box::new(app))
        }),
    )
}
