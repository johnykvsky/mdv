# ==============================================================================
# mdv - Native Markdown Focus Viewer (Pure Rust & egui, Linux & macOS)
# Makefile
# ==============================================================================

export PATH := $(HOME)/.cargo/bin:$(PATH)

CARGO ?= cargo
PREFIX ?= $(HOME)/.local
BIN_DIR ?= $(PREFIX)/bin
APP_DIR ?= $(PREFIX)/share/applications
ICON_DIR ?= $(PREFIX)/share/icons/hicolor/128x128/apps
HICOLOR_DIR ?= $(PREFIX)/share/icons/hicolor
TARGET_DIR = target
UNAME_S := $(shell uname -s)
VERSION := $(shell sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)

# macOS app bundle
MACOS_APP := $(TARGET_DIR)/release/mdv.app
MACOS_INSTALL_DIR ?= /Applications
# CLI symlink (on PATH by default via /etc/paths on Intel and Apple Silicon)
MACOS_BIN_DIR ?= /usr/local/bin
MACOS_BIN_TARGET = $(MACOS_INSTALL_DIR)/mdv.app/Contents/MacOS/mdv

# Colors for terminal output
CYAN  := \033[0;36m
GREEN := \033[0;32m
RESET := \033[0m

.PHONY: all help build release run dev check test packages clean install install-desktop associate-mime uninstall deps-arch deps-mint macos-app install-macos uninstall-macos deps-macos require-macos require-not-macos

all: dev

help:
	@echo "$(CYAN)mdv - Native Markdown Focus Viewer (Pure Rust & egui)$(RESET)"
	@echo ""
	@echo "Available targets:"
	@echo "  $(GREEN)make build$(RESET)           Build optimized release binary ($(TARGET_DIR)/release/mdv)"
	@echo "  $(GREEN)make run FILE=doc.md$(RESET)     Build & run with a specific file"
	@echo "  $(GREEN)make dev$(RESET)             Run debug binary without opening a file"
	@echo "  $(GREEN)make check$(RESET)           Run cargo check for fast compilation verification"
	@echo "  $(GREEN)make test$(RESET)            Run Rust test suite"
	@echo "  $(GREEN)make packages$(RESET)        List newer versions of dependencies (changes nothing)"
	@echo "  $(GREEN)make install$(RESET)         Install/update binary only to $(BIN_DIR)/mdv"
	@echo "  $(GREEN)make install-desktop$(RESET) Install desktop shortcut, icon & file associations"
	@echo "  $(GREEN)make associate-mime$(RESET)  Set mdv as default application for .md files"
	@echo "  $(GREEN)make uninstall$(RESET)       Remove binary, desktop file and icon"
	@echo "  $(GREEN)make clean$(RESET)           Clean cargo build artifacts"
	@echo "  $(GREEN)make deps-arch$(RESET)       Show/install Arch/Manjaro system dependencies"
	@echo "  $(GREEN)make deps-mint$(RESET)       Show/install Linux Mint/Ubuntu system dependencies"
	@echo "$(CYAN)macOS targets:$(RESET)"
	@echo "  $(GREEN)make macos-app$(RESET)       Build macOS app bundle ($(MACOS_APP))"
	@echo "  $(GREEN)make install-macos$(RESET)   Install app bundle to $(MACOS_INSTALL_DIR)/mdv.app + $(MACOS_BIN_DIR)/mdv symlink"
	@echo "  $(GREEN)make uninstall-macos$(RESET) Remove $(MACOS_INSTALL_DIR)/mdv.app and the $(MACOS_BIN_DIR)/mdv symlink"
	@echo "  $(GREEN)make deps-macos$(RESET)      Show macOS build prerequisites"

# Build optimized release binary
build: release

release:
	@echo "$(CYAN)Building release binary...$(RESET)"
	$(CARGO) build --release
	@echo "$(GREEN)Release build complete: $(TARGET_DIR)/release/mdv$(RESET)"

# Build and run with optional file argument: make run FILE=SAMPLE.md
run:
	$(CARGO) run -- $(FILE)

# Dev mode without arguments (starts with no document open)
dev:
	$(CARGO) run

# Fast type check
check:
	$(CARGO) check

# Test suite
test:
	$(CARGO) test

# List newer versions of dependencies (read-only, needs network)
packages:
	@CARGO="$(CARGO)" sh scripts/packages.sh .

# Clean cargo cache
clean:
	$(CARGO) clean

# Install/update only the binary into user environment (~/.local/bin)
install: release
	@mkdir -p $(BIN_DIR)
	@install -m 755 $(TARGET_DIR)/release/mdv $(BIN_DIR)/mdv
	@echo "$(GREEN)Installed mdv binary to $(BIN_DIR)/mdv$(RESET)"

# Fails fast on macOS for Linux desktop targets (xdg / .desktop / apt / pacman)
require-not-macos:
	@if [ "$(UNAME_S)" = "Darwin" ]; then \
		echo "Error: this target is for Linux. On macOS use 'make install-macos' (see 'make help')."; \
		exit 1; \
	fi

# Setup desktop shortcut (.desktop), application icon, and file associations
install-desktop: require-not-macos
	@mkdir -p $(APP_DIR)
	@mkdir -p $(HICOLOR_DIR)/scalable/apps
	@mkdir -p $(HICOLOR_DIR)/16x16/apps
	@mkdir -p $(HICOLOR_DIR)/32x32/apps
	@mkdir -p $(HICOLOR_DIR)/48x48/apps
	@mkdir -p $(HICOLOR_DIR)/64x64/apps
	@mkdir -p $(HICOLOR_DIR)/128x128/apps
	@mkdir -p $(HICOLOR_DIR)/256x256/apps
	@mkdir -p $(HICOLOR_DIR)/512x512/apps
	@install -m 644 icons/icon.svg $(HICOLOR_DIR)/scalable/apps/mdv.svg
	@install -m 644 icons/16x16.png $(HICOLOR_DIR)/16x16/apps/mdv.png
	@install -m 644 icons/32x32.png $(HICOLOR_DIR)/32x32/apps/mdv.png
	@install -m 644 icons/48x48.png $(HICOLOR_DIR)/48x48/apps/mdv.png
	@install -m 644 icons/64x64.png $(HICOLOR_DIR)/64x64/apps/mdv.png
	@install -m 644 icons/128x128.png $(HICOLOR_DIR)/128x128/apps/mdv.png
	@install -m 644 icons/256x256.png $(HICOLOR_DIR)/256x256/apps/mdv.png
	@install -m 644 icons/icon.png $(HICOLOR_DIR)/512x512/apps/mdv.png
	@printf "[Desktop Entry]\nType=Application\nName=mdv\nGenericName=Markdown Viewer\nComment=Minimalist Markdown Focus Reader\nExec=$(BIN_DIR)/mdv %%F\nIcon=mdv\nTerminal=false\nCategories=Utility;Viewer;Office;\nMimeType=text/markdown;text/x-markdown;\nStartupNotify=true\nStartupWMClass=mdv\n" > $(APP_DIR)/mdv.desktop
	@update-desktop-database $(APP_DIR) 2>/dev/null || true
	@gtk-update-icon-cache -f -t $(HICOLOR_DIR) 2>/dev/null || true
	@xdg-mime default mdv.desktop text/markdown 2>/dev/null || true
	@xdg-mime default mdv.desktop text/x-markdown 2>/dev/null || true
	@gio mime text/markdown mdv.desktop 2>/dev/null || true
	@gio mime text/x-markdown mdv.desktop 2>/dev/null || true
	@echo "$(GREEN)Created desktop shortcut: $(APP_DIR)/mdv.desktop$(RESET)"
	@echo "$(GREEN)Installed icons into $(HICOLOR_DIR)/$(RESET)"
	@echo "$(GREEN)Associated .md files with mdv$(RESET)"

# Set mdv as default app for markdown files
associate-mime: require-not-macos
	@xdg-mime default mdv.desktop text/markdown
	@xdg-mime default mdv.desktop text/x-markdown
	@gio mime text/markdown mdv.desktop 2>/dev/null || true
	@gio mime text/x-markdown mdv.desktop 2>/dev/null || true
	@echo "$(GREEN)mdv is now set as the default viewer for Markdown files (.md)$(RESET)"

uninstall:
	@rm -f $(BIN_DIR)/mdv
	@rm -f $(APP_DIR)/mdv.desktop
	@rm -f $(HICOLOR_DIR)/scalable/apps/mdv.svg
	@rm -f $(HICOLOR_DIR)/*/apps/mdv.png
	@update-desktop-database $(APP_DIR) 2>/dev/null || true
	@gtk-update-icon-cache -f -t $(HICOLOR_DIR) 2>/dev/null || true
	@echo "Removed mdv binary, desktop entry, and icons."

# Dependency helpers for distros (no WebKit required!)
deps-arch: require-not-macos
	@echo "Arch / Manjaro dependencies:"
	sudo pacman -S --needed base-devel libxkbcommon
deps-mint: require-not-macos
	@echo "Linux Mint / Ubuntu LTS dependencies:"
	sudo apt update && sudo apt install -y build-essential libxkbcommon-dev pkg-config

# Dependency helper for macOS
deps-macos:
	@echo "macOS prerequisites:"
	@echo "  xcode-select --install"
	@echo "  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"

# Build a self-contained macOS .app bundle
# Fails fast on non-macOS hosts (a bundle of a Linux binary is useless on a Mac)
require-macos:
	@if [ "$(UNAME_S)" != "Darwin" ]; then \
		echo "Error: macOS targets must be run on macOS (this host is $(UNAME_S))."; \
		exit 1; \
	fi

macos-app: require-macos
	@$(MAKE) --no-print-directory release
	@echo "$(CYAN)Creating macOS app bundle...$(RESET)"
	@rm -rf "$(MACOS_APP)"
	@mkdir -p "$(MACOS_APP)/Contents/MacOS" "$(MACOS_APP)/Contents/Resources"
	@cp "$(TARGET_DIR)/release/mdv" "$(MACOS_APP)/Contents/MacOS/mdv"
	@cp icons/icon.icns "$(MACOS_APP)/Contents/Resources/icon.icns"
	@sed 's/__VERSION__/$(VERSION)/g' packaging/macos/Info.plist > "$(MACOS_APP)/Contents/Info.plist"
	@codesign --force --sign - "$(MACOS_APP)" 2>/dev/null || true
	@echo "$(GREEN)Built $(MACOS_APP)$(RESET)"

# Install the app bundle (registers Markdown document types with LaunchServices)
install-macos: macos-app
	@mkdir -p "$(MACOS_INSTALL_DIR)"
	@rm -rf "$(MACOS_INSTALL_DIR)/mdv.app"
	@cp -R "$(MACOS_APP)" "$(MACOS_INSTALL_DIR)/mdv.app"
	@echo "$(GREEN)Installed $(MACOS_INSTALL_DIR)/mdv.app$(RESET)"
	@if { mkdir -p "$(MACOS_BIN_DIR)" && ln -sfn "$(MACOS_BIN_TARGET)" "$(MACOS_BIN_DIR)/mdv"; } 2>/dev/null; then :; else \
		echo "$(MACOS_BIN_DIR) is not writable, using sudo to create the mdv symlink..."; \
		sudo mkdir -p "$(MACOS_BIN_DIR)" && sudo ln -sfn "$(MACOS_BIN_TARGET)" "$(MACOS_BIN_DIR)/mdv"; \
	fi
	@echo "$(GREEN)Linked $(MACOS_BIN_DIR)/mdv -> $(MACOS_BIN_TARGET)$(RESET)"
	@echo "Launch from terminal: mdv file.md"
	@echo "Or open from Finder / 'open -a mdv file.md'"

uninstall-macos: require-macos
	@rm -rf "$(MACOS_INSTALL_DIR)/mdv.app"
	@echo "Removed $(MACOS_INSTALL_DIR)/mdv.app"
	@# Only remove the symlink if it is ours (points into the app bundle)
	@if [ -L "$(MACOS_BIN_DIR)/mdv" ] && [ "$$(readlink "$(MACOS_BIN_DIR)/mdv")" = "$(MACOS_BIN_TARGET)" ]; then \
		rm -f "$(MACOS_BIN_DIR)/mdv" 2>/dev/null || sudo rm -f "$(MACOS_BIN_DIR)/mdv"; \
		echo "Removed $(MACOS_BIN_DIR)/mdv"; \
	fi
