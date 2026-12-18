# mdv — Native Markdown Focus Viewer (Linux & macOS)

**mdv** is a lightweight, distraction-free **Markdown Focus Reader** and viewer for Linux and macOS. Built in **100% pure Rust** using **egui** and **egui_commonmark** — zero WebKit, zero JavaScript, and zero browser engine overhead.

---

![Screenshot](mdv.jpg)

---

## Key Features

* **Pure Rust & egui**: Zero browser engine overhead (no WebKit), single self-contained native process, ~20–35 MB RAM footprint, and instantaneous launch (<20 ms).
* **Single-Viewport Toggle**: Toggle between rendered Markdown preview and raw source (<kbd>Ctrl</kbd> + <kbd>E</kbd> or <kbd>Tab</kbd>) inside the same window — no side-by-side split panes.
* **Scroll Position Sync**: Seamlessly preserves reading position and relative scroll offset across view toggles.
* **Responsive Column Width**: Adapts to full window width by default, with an instant toggle to a centered reading column (<kbd>W</kbd>).
* **Font Switching**: Toggle between clean proportional typography (**Source Sans 3**) and programmer's monospace (**JetBrains Mono NL**) (<kbd>F</kbd>) for unambiguous glyph discrimination (`0`/`O`, `1`/`l`/`I`).
* **Document Navigation History**: Seamlessly traverse previously viewed documents with <kbd>Alt</kbd> + <kbd>←</kbd>, <kbd>Backspace</kbd>, or mouse thumb back button (button 3 / `Extra1`).
* **Live Auto-Reload (Inotify / FSEvents)**: Real-time file watching updates the view immediately whenever you save in any text editor (Vim, Helix, Micro, VSCode), with full support for atomic write-and-rename swaps.
* **Syntax Highlighting**: Hardware-accelerated code block syntax highlighting.
* **Light and Dark Themes**: Automatically matches system dark/light preferences (`auto`) or manual cycling (<kbd>Ctrl</kbd> + <kbd>T</kbd>).
* **Zen Focus Mode**: Completely hides toolbar and window chrome (<kbd>F11</kbd> or <kbd>Z</kbd>; <kbd>⌘</kbd> + <kbd>⌃</kbd> + <kbd>F</kbd> or <kbd>Z</kbd> on macOS), leaving pure text. Hover near the top edge to smoothly reveal controls.
* **CLI Support**: Open files directly from your terminal (`mdv document.md`, `mdv ~/notes.md`).

---

## Keyboard Shortcuts

> On macOS, <kbd>Ctrl</kbd> is replaced by <kbd>⌘ Cmd</kbd> and <kbd>Alt</kbd> by <kbd>⌥ Option</kbd>. <kbd>Home</kbd>/<kbd>End</kbd> also work as <kbd>⌘↑</kbd>/<kbd>⌘↓</kbd>. Zen mode is <kbd>⌘</kbd> + <kbd>⌃</kbd> + <kbd>F</kbd> instead of <kbd>F11</kbd> (which macOS uses for Show Desktop), and <kbd>⌘</kbd> + <kbd>W</kbd> closes the window.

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
| <kbd>F11</kbd> or <kbd>Z</kbd> (macOS: <kbd>⌘</kbd> + <kbd>⌃</kbd> + <kbd>F</kbd> or <kbd>Z</kbd>) | **Zen / Fullscreen Mode** |
| <kbd>Ctrl</kbd> + <kbd>O</kbd> | Open file via native file dialog |
| <kbd>Ctrl</kbd> + <kbd>+</kbd> / <kbd>-</kbd> | Zoom UI & font size in / out |
| <kbd>Ctrl</kbd> + <kbd>0</kbd> | Reset zoom to 100% |
| <kbd>↑</kbd> / <kbd>↓</kbd> | Scroll up / down |
| <kbd>PgUp</kbd> / <kbd>PgDn</kbd> | Scroll page up / down |
| <kbd>Home</kbd> / <kbd>End</kbd> | Jump to top / bottom of document |
| <kbd>?</kbd> | Show keyboard shortcuts & help dialog |
| <kbd>Esc</kbd> | Close help / Exit Zen mode / Close application |

---

## System Requirements & Build

`mdv` compiles into a standalone, optimized native binary. It does not require WebKitGTK or Node.js!

### System Dependencies

* **macOS:**
  ```bash
  make deps-macos
  # or manually: xcode-select --install  (plus Rust via rustup)
  ```
  No other system libraries are needed.

* **Arch Linux / Manjaro:**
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

# Run debug build without opening a file:
make dev

# Run with a specific file:
make run FILE=SAMPLE.md

# Quick type checking (cargo check):
make check

# Run Rust test suite:
make test

# Remove compiled binaries and cargo build artifacts:
make clean
```

### macOS App Bundle

```bash
# Build target/release/mdv.app (with icon and .md document types):
make macos-app

# Install to /Applications (registers Markdown files with LaunchServices)
# and link /usr/local/bin/mdv to the bundled binary:
make install-macos

# Remove from /Applications:
make uninstall-macos
```

Once installed, double-clicking a `.md` file (or `open -a mdv file.md`) passes the file to mdv via macOS open-document events.

---

## System Installation & File Associations

### macOS

```bash
make install-macos        # builds mdv.app, copies it to /Applications, links /usr/local/bin/mdv
make uninstall-macos      # removes /Applications/mdv.app and the /usr/local/bin/mdv link
```

`install-macos` symlinks `/usr/local/bin/mdv` (on `PATH` by default on Intel and Apple Silicon) to the binary inside the app bundle, so `mdv file.md` in a terminal and the Finder app are always the same version. If `/usr/local/bin` is missing or not writable (common on Apple Silicon), it asks for `sudo`. Use another directory with `make install-macos MACOS_BIN_DIR=~/bin`.

Installing does not change your default Markdown app; mdv appears under **Open With**. To make mdv the default: in Finder select any `.md` file → **Get Info** (<kbd>⌘</kbd> + <kbd>I</kbd>) → **Open with:** mdv → **Change All…**

---

### Linux

To launch `mdv` anywhere from your terminal or open Markdown files with a double-click in your file manager:

### Method 1: Automatic (Recommended)

```bash
# 1. Compile and install binary to ~/.local/bin/mdv:
make install

# 2. Create desktop entry (~/.local/share/applications), install icon & register MIME associations:
make install-desktop

# 3. (Optional) Set mdv as default application for .md files:
make associate-mime

# 4. Uninstall binary, desktop shortcut, and icon:
make uninstall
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
Exec=/home/<username>/.local/bin/mdv %F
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

## Archived Version (`legacy_tauri/`) — READ-ONLY

The `legacy_tauri/` folder contains an earlier prototype of `mdv`. **This version is completely deprecated, no longer maintained or supported, and the directory is strictly read-only — no changes should ever be made there.**

### How Does Legacy Differ from the Current Version?

| Aspect | Current Version (`mdv` / root) | Legacy Version (`legacy_tauri/`) |
| :--- | :--- | :--- |
| **Architecture** | **100% Pure Rust** (`egui` + `eframe`) | **Tauri v2** + Rust backend + web frontend (HTML/CSS/JS) |
| **Rendering Engine** | Direct native vector / GPU rendering (`egui_commonmark`) | Browser webview engine (**WebKitGTK**) |
| **Technology Stack** | Standalone native Rust binary, zero browser stack | Hybrid: Rust, Tauri IPC, DOM tree, JavaScript, CSS stylesheets |
| **Markdown Parsing** | Direct CommonMark parsing into native `egui` widgets | External JavaScript libraries (`marked.min.js`, `highlight.min.js`) |
| **System Dependencies** | Standard Linux system libraries (e.g. `libxkbcommon`) | Heavy WebKit ecosystem: `webkit2gtk-4.1`, `libsoup-3.0`, `gtk3`, `javascriptcoregtk-4.1` |
| **Memory Footprint (RAM)** | **~20–35 MB** | **~100+ MB** (multi-process browser runtime and JS engine) |
| **Startup Latency** | Instantaneous (<20 ms) | Noticeable delay initializing WebKit and executing scripts |
| **Status** | **Actively developed main version** | **Archived, unsupported, read-only (do not modify)** |

> [!CAUTION]
> **The `legacy_tauri/` directory is strictly archival and read-only.** No bug fixes, refactoring, or modifications should be performed there. All ongoing development and codebase improvements take place exclusively in the root pure-Rust `egui` project.

---

## Project Structure

```
mdv/
├── Makefile                # Build, installation, MIME association and macOS bundle scripts
├── Cargo.toml              # Rust crate dependencies (eframe, egui, egui_commonmark, notify, rfd)
├── packaging/macos/        # macOS Info.plist template (version substituted at bundle time)
├── README.md               # User guide and setup documentation
├── SAMPLE.md               # Demonstration markdown document
├── icons/                  # Application icon assets for desktop launchers
├── legacy_tauri/           # ARCHIVED & READ-ONLY: Deprecated Tauri + WebKitGTK version
└── src/
    ├── main.rs             # CLI entry point, window setup, and argument parsing
    ├── macos.rs            # macOS Finder open-document event integration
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
    │   ├── theme.rs            # Palettes and embedded fonts
    │   └── tests.rs            # App tests
    └── watcher.rs          # Background filesystem watcher (inotify / FSEvents) with atomic save handling
```

---

## Contributing

* **Keep it 100% pure Rust**: no webviews, Tauri, Electron, Node.js, WebKit, or HTML/JS build chains.
* **Keep the single viewport**: no split or side-by-side preview.
* **Preserve atomic save handling** in `src/watcher.rs`: editors like Vim/Neovim save by renaming temporary files.
* **Check theme contrast**: blockquotes, tables, inline code, task list checkboxes, and syntax highlighting must stay legible in both light and dark themes.
* **Don't modify `legacy_tauri/`**.

---

## License

This project is licensed under the MIT / Apache 2.0 license.
