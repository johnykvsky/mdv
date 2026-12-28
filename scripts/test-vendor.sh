#!/bin/sh
# Runs the tests of the vendored crates (see vendor/README.md), the renderer against
# our backend instead of the published one. Works on a copy in target/, so that
# vendor/ stays unchanged.
set -eu

cargo=${CARGO:-cargo}
root=$(cd "$(dirname "$0")/.." && pwd)
work="$root/target/vendor-test"

rm -rf "$work/src"
mkdir -p "$work/src"
cp -R "$root/vendor/egui_commonmark" "$root/vendor/egui_commonmark_backend" "$work/src/"
# Not part of this project's workspace, although the copy is inside its folder.
for crate in egui_commonmark egui_commonmark_backend; do
    printf '\n[workspace]\n' >> "$work/src/$crate/Cargo.toml"
done
# Not named "build": the cache of CI (rust-cache) would take vendor-test for a cargo
# profile and delete what is in it.
export CARGO_TARGET_DIR="$work/target"

"$cargo" test --manifest-path "$work/src/egui_commonmark_backend/Cargo.toml" --lib \
    --features regex,better_syntax_highlighting
"$cargo" test --manifest-path "$work/src/egui_commonmark/Cargo.toml" --lib \
    --config "patch.crates-io.egui_commonmark_backend.path='$work/src/egui_commonmark_backend'"
