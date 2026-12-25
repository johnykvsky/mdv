# Vendored crates

`egui_commonmark` and `egui_commonmark_backend` are copies of version **0.27.0** from
crates.io with the changes below. `[patch.crates-io]` in the top `Cargo.toml` puts them
in use. Newer changes are marked with `mdv:` in the code.

## Changes

`egui_commonmark`

* Headings can be linked to by their text (`#my-heading`), not only by an explicit
  `{#id}`. Percent-encoding and leading numbers are handled, and the first of several
  headings with the same text wins.
* `show_scrollable` returns the scroll area's output, and `CommonMarkScrollOptions` has
  `vertical_scroll_offset`, `padding` and `layout_key`. mdv uses these to lay out only
  the visible part of a document.
* Tables have ids based on their place in the source, and positions are cached only once
  the size of all tables is known. Otherwise a partial render puts content in the wrong place.
* `strong_families` sets real bold fonts.
* Metadata (YAML front matter) at the start of a document is shown like a code block.
* A code block at the very start of a document has the whole width in scrollable views.

`egui_commonmark_backend`

* The copy button on code blocks has a text label.
* Links to headings show their target on hover.
* Remote images are shown as links, as mdv does not download anything.
* Absolute image paths ignore the base folder in `default_implicit_uri_scheme`.
* `strong_family` / `strong_code_family` options and `ViewerCache::layout_key`, for the above.

## Updating

See the exact changes against the published version (same for `egui_commonmark_backend`):

```bash
curl -L https://static.crates.io/crates/egui_commonmark/egui_commonmark-0.27.0.crate | tar xz -C /tmp
diff -ru /tmp/egui_commonmark-0.27.0/src vendor/egui_commonmark/src
```

Copy in the new version, apply the changes again, then run `make test-vendor` and `make test`.
`test_partial_layout_*` in `src/app/tests.rs` checks that partial and full rendering agree.
