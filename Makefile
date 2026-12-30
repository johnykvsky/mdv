# rustup installs into ~/.cargo/bin; find it even if it is not in PATH.
export PATH := $(HOME)/.cargo/bin:$(PATH)

# Installs for the current user by default. For everyone:
#   make build && sudo make install PREFIX=/usr/local
CARGO  ?= cargo
PREFIX ?= $(HOME)/.local
BIN    := target/release/mdv
FILE   ?=
ARGS   ?=
BINDIR  := $(DESTDIR)$(PREFIX)/bin
APPDIR  := $(DESTDIR)$(PREFIX)/share/applications
HICOLOR := $(DESTDIR)$(PREFIX)/share/icons/hicolor
MIME_TYPES := text/markdown text/x-markdown

# Under sudo, HOME is root's: the default PREFIX would install into /root/.local.
define not_root_home
	@if [ "$$(id -u)" = 0 ] && [ "$(origin PREFIX)" = file ]; then \
		echo "as root, give PREFIX: sudo make $@ PREFIX=/usr/local (or run make $@ without sudo)"; exit 1; fi
endef

# Builds first, but never as root: that would leave root-owned files in target/.
define build_unless_root
	@if [ "$$(id -u)" != 0 ]; then $(MAKE) --no-print-directory build; \
	elif [ ! -x $(BIN) ]; then echo "$(BIN) not found: run 'make build' first, without sudo"; exit 1; fi
endef

# Tells the desktop about the change. Skipped for staged installs. An icon cache
# is only updated if there is one: a new one would hide icons added later.
define refresh
	@if [ -z "$(DESTDIR)" ]; then \
		update-desktop-database -q "$(APPDIR)" 2>/dev/null; \
		if [ -f "$(HICOLOR)/icon-theme.cache" ]; then gtk-update-icon-cache -qtf "$(HICOLOR)"; fi; \
		touch "$(HICOLOR)" 2>/dev/null; \
	fi; true
endef

# The default app is a per-user setting: root would only set its own, and a staged
# install must not touch the settings of whoever builds the package.
define associate_unless_staged
	@if [ -n "$(DESTDIR)" ]; then :; \
	elif [ "$$(id -u)" = 0 ]; then echo "To open Markdown files with mdv by default, run without sudo: make associate-mime"; \
	else $(MAKE) --no-print-directory associate-mime; fi
endef

.DEFAULT_GOAL := help
.PHONY: help build release run dev test lint fmt check install associate-mime uninstall clean test-vendor deps-arch deps-mint

help: ## Show this list
	@awk -F ':.*## ' '/^[a-z-]+:.*## / {printf "  make %-15s %s\n", $$1, $$2}' $(MAKEFILE_LIST)

build: ## Build the optimised app (target/release/mdv)
	$(CARGO) build --release --locked

release: build

run: ## Build and start (make run FILE=SAMPLE.md)
	$(CARGO) run --release -- $(if $(FILE),"$(FILE)") $(ARGS)

dev: ## Build and start a debug version
	$(CARGO) run -- $(if $(FILE),"$(FILE)") $(ARGS)

test: ## Run all tests
	$(CARGO) test --locked

test-vendor: ## Run the tests of the patched crates in vendor/
	@CARGO="$(CARGO)" sh scripts/test-vendor.sh

lint: ## Check formatting and common mistakes
	$(CARGO) fmt --all --check
	$(CARGO) clippy --all-targets --locked -- -D warnings

fmt: ## Format the code
	$(CARGO) fmt --all

check: lint test test-vendor ## What CI runs: do this before a push

install: ## Build and install the app, make it the default for Markdown
	$(not_root_home)
	$(build_unless_root)
	install -Dm755 $(BIN) "$(BINDIR)/mdv"
	install -Dm644 icons/mdv.desktop "$(APPDIR)/mdv.desktop"
	sed -i 's|@BIN@|$(PREFIX)/bin/mdv|' "$(APPDIR)/mdv.desktop"
	for s in 16 32 48 64 128 256; do \
		install -Dm644 "icons/$${s}x$${s}.png" "$(HICOLOR)/$${s}x$${s}/apps/mdv.png" || exit 1; \
	done
	install -Dm644 icons/icon.png "$(HICOLOR)/512x512/apps/mdv.png"
	install -Dm644 icons/icon.svg "$(HICOLOR)/scalable/apps/mdv.svg"
	$(refresh)
	$(associate_unless_staged)

associate-mime: ## Make mdv the default app for Markdown files
	@for mime in $(MIME_TYPES); do \
		xdg-mime default mdv.desktop $$mime 2>/dev/null || true; \
		gio mime $$mime mdv.desktop >/dev/null 2>&1 || true; \
	done

uninstall: ## Remove what install added
	$(not_root_home)
	rm -f "$(BINDIR)/mdv" "$(APPDIR)/mdv.desktop" \
		"$(HICOLOR)"/*/apps/mdv.png "$(HICOLOR)/scalable/apps/mdv.svg"
	$(refresh)

clean: ## Delete build files (target/)
	$(CARGO) clean

# Dependency helpers for distros (no WebKit required!)
deps-arch: ## Install what the build needs on Arch Linux
	@echo "Arch Linux dependencies:"
	sudo pacman -S --needed base-devel libxkbcommon
deps-mint: ## Install what the build needs on Linux Mint, Ubuntu or Debian
	@echo "Linux Mint / Ubuntu LTS dependencies:"
	sudo apt update && sudo apt install -y build-essential libxkbcommon-dev pkg-config
