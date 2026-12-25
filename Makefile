# ==============================================================================
# mdv - Native Markdown Focus Viewer (Pure Rust & egui, Linux)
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

# Colors for terminal output
CYAN  := \033[0;36m
GREEN := \033[0;32m
RESET := \033[0m

.PHONY: all help build release run dev check lint test test-vendor clean install install-desktop associate-mime uninstall deps-arch deps-mint

all: dev

help:
	@echo "$(CYAN)mdv - Native Markdown Focus Viewer (Pure Rust & egui)$(RESET)"
	@echo ""
	@echo "Available targets:"
	@echo "  $(GREEN)make build$(RESET)           Build optimized release binary ($(TARGET_DIR)/release/mdv)"
	@echo "  $(GREEN)make run FILE=doc.md$(RESET)     Build & run with a specific file"
	@echo "  $(GREEN)make dev$(RESET)             Run debug binary without opening a file"
	@echo "  $(GREEN)make check$(RESET)           Run cargo check for fast compilation verification"
	@echo "  $(GREEN)make lint$(RESET)            Check formatting and common mistakes, as CI does"
	@echo "  $(GREEN)make test$(RESET)            Run Rust test suite"
	@echo "  $(GREEN)make test-vendor$(RESET)     Run tests of the patched crates in vendor/"
	@echo "  $(GREEN)make install$(RESET)         Install/update binary only to $(BIN_DIR)/mdv"
	@echo "  $(GREEN)make install-desktop$(RESET) Install desktop shortcut & icon, list mdv under Open With"
	@echo "  $(GREEN)make associate-mime$(RESET)  Set mdv as default application for .md files"
	@echo "  $(GREEN)make uninstall$(RESET)       Remove binary, desktop file and icon"
	@echo "  $(GREEN)make clean$(RESET)           Clean cargo build artifacts"
	@echo "  $(GREEN)make deps-arch$(RESET)       Show/install Arch Linux system dependencies"
	@echo "  $(GREEN)make deps-mint$(RESET)       Show/install Linux Mint/Ubuntu system dependencies"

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

# Formatting and clippy, the same as in CI
lint:
	$(CARGO) fmt --check
	$(CARGO) clippy --all-targets --locked -- -D warnings

# Test suite (needs dbus-daemon)
test:
	$(CARGO) test --locked

# Tests of the patched crates in vendor/
test-vendor:
	@CARGO="$(CARGO)" sh scripts/test-vendor.sh

# Clean cargo cache
clean:
	$(CARGO) clean

# Install/update only the binary into user environment (~/.local/bin)
install: release
	@mkdir -p $(BIN_DIR)
	@install -m 755 $(TARGET_DIR)/release/mdv $(BIN_DIR)/mdv
	@echo "$(GREEN)Installed mdv binary to $(BIN_DIR)/mdv$(RESET)"

# Setup desktop shortcut (.desktop) and application icon
install-desktop:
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
	@printf "[Desktop Entry]\nType=Application\nName=mdv\nGenericName=Markdown Viewer\nComment=Minimalist Markdown Focus Reader\nExec=$(BIN_DIR)/mdv %%f\nIcon=mdv\nTerminal=false\nCategories=Utility;Viewer;Office;\nMimeType=text/markdown;text/x-markdown;\nStartupNotify=true\nStartupWMClass=mdv\n" > $(APP_DIR)/mdv.desktop
	@update-desktop-database $(APP_DIR) 2>/dev/null || true
	@gtk-update-icon-cache -f -t $(HICOLOR_DIR) 2>/dev/null || true
	@echo "$(GREEN)Created desktop shortcut: $(APP_DIR)/mdv.desktop$(RESET)"
	@echo "$(GREEN)Installed icons into $(HICOLOR_DIR)/$(RESET)"
	@echo "To open .md files with mdv by default: make associate-mime"

# Set mdv as default app for markdown files
associate-mime:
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
deps-arch:
	@echo "Arch Linux dependencies:"
	sudo pacman -S --needed base-devel libxkbcommon
deps-mint:
	@echo "Linux Mint / Ubuntu LTS dependencies:"
	sudo apt update && sudo apt install -y build-essential libxkbcommon-dev pkg-config
