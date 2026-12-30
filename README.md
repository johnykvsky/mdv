# mdv — Native Markdown Focus Viewer (Linux)

**mdv** is a lightweight, distraction-free **Markdown Focus Reader** and viewer for Linux. Built in **100% pure Rust** using **egui** and **egui_commonmark** — zero WebKit, zero JavaScript, and zero browser engine overhead.

[![CI](https://github.com/johnykvsky/mdv/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/johnykvsky/mdv/actions/workflows/ci.yml)
![Version](https://img.shields.io/badge/dynamic/toml?url=https%3A%2F%2Fraw.githubusercontent.com%2Fjohnykvsky%2Fmdv%2Fmain%2FCargo.toml&query=%24.package.version&prefix=v&label=version&color=brightgreen)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE)
![Platform](https://img.shields.io/badge/platform-Linux-lightgrey)
![Language](https://img.shields.io/badge/language-Rust-orange)
![GUI](https://img.shields.io/badge/GUI-egui%20%2F%20eframe-blue)

---

![Screenshot](mdv.jpg)

---

## Key Features

* **Pure Rust & egui**: Zero browser engine overhead (no WebKit), single self-contained native process, about 90 MB of RAM and a window in under 0.2 s ([measured](#performance)).
* **Single-Viewport Toggle**: Toggle between rendered Markdown preview and raw source (<kbd>Ctrl</kbd> + <kbd>E</kbd> or <kbd>Tab</kbd>) inside the same window — no side-by-side split panes.
* **Scroll Position Sync**: Seamlessly preserves reading position and relative scroll offset across view toggles.
* **Responsive Column Width**: Adapts to full window width by default, with an instant toggle to a centered reading column (<kbd>W</kbd>).
* **Font Switching**: Toggle between clean proportional typography (**Source Sans 3**) and programmer's monospace (**JetBrains Mono NL**) (<kbd>F</kbd>) for unambiguous glyph discrimination (`0`/`O`, `1`/`l`/`I`).
* **Document Navigation History**: Seamlessly traverse previously viewed documents with <kbd>Alt</kbd> + <kbd>←</kbd>, <kbd>Backspace</kbd>, or mouse thumb back button (button 3 / `Extra1`).
* **Live Auto-Reload (Inotify / FSEvents)**: Real-time file watching updates the view immediately whenever you save in any text editor (Vim, Helix, Micro, VSCode), with full support for atomic write-and-rename swaps. If the file is deleted or renamed, mdv says so and keeps showing its last version.
* **Syntax Highlighting**: Hardware-accelerated code block syntax highlighting.
* **Light and Dark Themes**: Automatically matches system dark/light preferences (`auto`; on Linux through the XDG desktop portal) or manual cycling (<kbd>Ctrl</kbd> + <kbd>T</kbd>).
* **Zen Focus Mode**: Fills the screen and hides the toolbar and window frame (<kbd>F11</kbd> or <kbd>Z</kbd>), leaving pure text. Hover near the top edge to smoothly reveal controls.
* **Fast on Large Files**: Only the visible part of a document is laid out while scrolling.
* **Real Bold & Local Images**: Bold text uses true bold fonts, and image paths are resolved relative to the document.
* **Remembers Your Settings**: Theme, font, font size, column width, word wrap and window size are kept between launches.
* **Careful with Links**: Linked programs and scripts are blocked, and mdv asks before opening other files that might run code.
* **Other Scripts & Encodings**: Emoji, Chinese, Arabic and other scripts are shown with the fonts of your system. Files that are not UTF-8 (UTF-16, Windows-1250 and others) are recognized.
* **Front Matter**: YAML metadata at the start of a note is shown as a block of its own.
* **Drag and Drop**: Drop a Markdown file on the window to open it (on X11; not available on native Wayland).
* **CLI Support**: Open files directly from your terminal (`mdv document.md`, `mdv ~/notes.md`). Several files open in a window each.

---

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| <kbd>Ctrl</kbd> + <kbd>E</kbd> or <kbd>Tab</kbd> | **Toggle View (Preview / Markdown Source)** |
| <kbd>Ctrl</kbd> + <kbd>C</kbd> | **Copy Selected Text (Source / Code View)** |
| <kbd>Ctrl</kbd> + <kbd>F</kbd> | **Find in Document (Preview / Source)** |
| <kbd>F3</kbd> / <kbd>Shift</kbd> + <kbd>F3</kbd> | **Next / Previous Search Match** |
| <kbd>Alt</kbd> + <kbd>Z</kbd> | **Toggle Word Wrap (Source / Code View)** |
| <kbd>W</kbd> | **Toggle Width (Full Window / Centered Column)** |
| <kbd>F</kbd> | **Toggle Font (Source Sans 3 / JetBrains Mono NL)** |
| <kbd>Alt</kbd> + <kbd>←</kbd>, <kbd>Backspace</kbd> or Mouse 3 | **Back in Document History** |
| <kbd>Ctrl</kbd> + <kbd>T</kbd> | **Cycle Theme (Auto / Light / Dark)** |
| <kbd>F11</kbd> or <kbd>Z</kbd> | **Zen / Fullscreen Mode** |
| <kbd>Ctrl</kbd> + <kbd>O</kbd> | Open file via native file dialog |
| <kbd>Ctrl</kbd> + <kbd>+</kbd> / <kbd>-</kbd> | Font size in / out |
| <kbd>Ctrl</kbd> + <kbd>0</kbd> | Reset font size |
| <kbd>↑</kbd> / <kbd>↓</kbd> | Scroll up / down |
| <kbd>PgUp</kbd> / <kbd>PgDn</kbd> | Scroll page up / down |
| <kbd>Home</kbd> / <kbd>End</kbd> | Jump to top / bottom of document |
| <kbd>?</kbd> | Show keyboard shortcuts & help dialog |
| <kbd>Enter</kbd> | Close help / Confirm opening a linked file |
| <kbd>Esc</kbd> | Close help / Leave source text / Exit Zen mode / Close application |

---

## Download

[Releases](https://github.com/johnykvsky/mdv/releases) have a build for x86-64, made on Ubuntu 24.04: it needs glibc 2.39 or newer, and OpenGL.

To install it for the current user, with `~/.local/bin` in your `PATH`:

```bash
tar -xzf mdv-*-linux-x86_64.tar.gz -C ~/.local --strip-components=1
update-desktop-database ~/.local/share/applications
```

---

## System Requirements & Build

`mdv` compiles into a standalone, optimized native binary. It does not require WebKitGTK or Node.js!

### System Dependencies

* **Arch Linux:**
  ```bash
  make deps-arch
  # or manually: sudo pacman -S --needed base-devel libxkbcommon
  ```

* **Linux Mint / Ubuntu / Debian:**
  ```bash
  make deps-mint
  # or manually: sudo apt update && sudo apt install -y build-essential libxkbcommon-dev pkg-config
  ```

### Build & Makefile Targets

The following commands are available in the project directory:

```bash
# Display all available targets:
make help

# Build optimized release binary:
make build

# Build and run (FILE is optional):
make run FILE=SAMPLE.md

# Build and run a debug version:
make dev

# Everything CI runs (lint, test, test-vendor): do this before a push:
make check

# Check formatting and common mistakes:
make lint

# Format the code:
make fmt

# Run Rust test suite (needs dbus-daemon):
make test

# Run tests of the patched crates in vendor/:
make test-vendor

# Remove compiled binaries and cargo build artifacts:
make clean
```

---

## System Installation & File Associations

To launch `mdv` anywhere from your terminal or open Markdown files with a double-click in your file manager:

### Method 1: Automatic (Recommended)

```bash
# Build and install to ~/.local: binary, menu entry and icons.
# Also makes mdv the default application for .md files:
make install

# Uninstall binary, menu entry and icons:
make uninstall
```

To install for all users:

```bash
make build && sudo make install PREFIX=/usr/local
make associate-mime   # each user, without sudo: make mdv the default for .md files
```

---

### Method 2: Manual Configuration

#### Step 1: Copy executable binary
```bash
mkdir -p ~/.local/bin
cp target/release/mdv ~/.local/bin/mdv
chmod +x ~/.local/bin/mdv
```

#### Step 2: Create desktop launcher (`.desktop`)
Create `~/.local/share/applications/mdv.desktop`:

```ini
[Desktop Entry]
Type=Application
Name=mdv
GenericName=Markdown Viewer
Comment=Minimalist Markdown Focus Reader
Exec=/home/<username>/.local/bin/mdv %f
Icon=mdv
Terminal=false
Categories=Utility;Viewer;Office;
MimeType=text/markdown;text/x-markdown;
StartupNotify=true
StartupWMClass=mdv
```
*(Replace `<username>` with your actual Linux user name)*

Then update the desktop database:
```bash
update-desktop-database ~/.local/share/applications/
```

#### Step 3: Register `mdv` as default handler for `.md` files
```bash
gio mime text/markdown mdv.desktop
gio mime text/x-markdown mdv.desktop
xdg-mime default mdv.desktop text/markdown
xdg-mime default mdv.desktop text/x-markdown
```

---

## Project Structure

```
mdv/
├── Makefile                # Build, installation, MIME association scripts
├── Cargo.toml              # Rust crate dependencies (eframe, egui, egui_commonmark, notify, rfd)
├── README.md               # User guide and setup documentation
├── SAMPLE.md               # Demonstration markdown document
├── fonts/                  # Embedded fonts and their licenses
├── vendor/                 # Patched egui_commonmark crates (see vendor/README.md)
├── icons/                  # Application icon assets for desktop launchers
└── src/
    ├── main.rs             # Entry point and window setup
    ├── cli.rs              # Command line parsing
    ├── startup_notify.rs   # Tells the Linux desktop that the window is there, to get the focus
    ├── system_theme.rs     # Linux desktop light/dark preference (XDG portal)
    ├── text.rs             # Reading files in any encoding
    ├── app/                # Application (egui UI and state)
    │   ├── mod.rs              # App state and eframe::App frame loop
    │   ├── document.rs         # File loading, reload, history, links
    │   ├── document_view.rs    # Central panel (preview / source / empty state)
    │   ├── source_view.rs      # Raw source view with line numbers
    │   ├── search.rs           # Find-in-document logic and search bar
    │   ├── shortcuts.rs        # Keyboard and mouse shortcuts
    │   ├── toolbar.rs          # Top toolbar
    │   ├── overlays.rs         # Status bar, shortcuts dialog, toasts
    │   ├── toggles.rs          # View, width, font and zen toggles
    │   ├── settings.rs         # Settings kept between launches
    │   ├── theme.rs            # Palettes and embedded fonts
    │   └── tests.rs            # App tests
    ├── watcher.rs          # Background filesystem watcher (inotify / FSEvents) with atomic save handling
    └── window_size.rs      # Remembers the size of the window
```

---

## Performance

Measured on Linux x86_64 (X11, Cinnamon) with `SAMPLE.md` open: 92 MB of RAM (PSS, 40 MB of it private to mdv) and 158 ms until the window is visible.

---

## Contributing

* **Keep it 100% pure Rust**: no webviews, Tauri, Electron, Node.js, WebKit, or HTML/JS build chains.
* **Keep the single viewport**: no split or side-by-side preview.
* **Preserve atomic save handling** in `src/watcher.rs`: editors like Vim/Neovim save by renaming temporary files.
* **Check theme contrast**: blockquotes, tables, inline code, task list checkboxes, and syntax highlighting must stay legible in both light and dark themes.

---

## License

mdv is licensed under the [MIT license](LICENSE).

It includes Source Sans 3 and JetBrains Mono NL (SIL Open Font License 1.1) and Phosphor Icons (MIT); their licenses are in [`fonts/`](fonts/). The crates in [`vendor/`](vendor/) are MIT or Apache 2.0.
