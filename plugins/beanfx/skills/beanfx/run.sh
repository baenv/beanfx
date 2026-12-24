#!/usr/bin/env bash
# Run from a draft directory. Reuse the library built by setup.sh when it matches
# this draft exactly. Cargo remains the authority for custom or older drafts.
set -eu
skill="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
draft="$(basename "$PWD")"
cache="$(cd ../.. && pwd -P)/.beanfx"
release="$cache/target/release"
cargo_run() {
  exec cargo run --release -q -- "$@"
}

[ -f src/main.rs ] && [ -f kit/Cargo.toml ] || { echo 'beanfx: run from drafts/<name>' >&2; exit 2; }
case "$draft" in *[!a-zA-Z0-9_-]*) cargo_run "$@" ;; esac
if [ -f build.rs ] || [ -f kit/build.rs ] || ! cmp -s Cargo.lock "$skill/kit/Cargo.lock" ||
    [ ! -f "$release/libbeanfx.rlib" ] ||
   ! cmp -s Cargo.toml <(sed "s/@draft@/$draft/g" "$skill/tools/draft.toml") ||
   ! cmp -s kit/Cargo.toml <(sed "1,/^name = /s/^name = .*/name = \"beanfx-$draft\"/" "$skill/kit/Cargo.toml") ||
   ! cmp -s kit/Cargo.lock "$skill/kit/Cargo.lock" ||
   ! diff -qr kit/src "$skill/kit/src" >/dev/null; then
  cargo_run "$@"
fi

# Cargo checks freshness, including toolchain changes. Only the small draft
# needs compiling. Keep the executable separate from Cargo's own artifacts.
cargo build --release --locked -q --lib --manifest-path "$skill/kit/Cargo.toml" --target-dir "$cache/target" || cargo_run "$@"
# Older cargos keep the kit's own crates in deps/, cargo 1.100 in build/<package>/<hash>/out.
libs=(-L "dependency=$release/deps")
for out in "$release"/build/*/*/out; do
  [ ! -d "$out" ] || libs+=(-L "dependency=$out")
done
mkdir -p "$cache/fast"
bin="$cache/fast/$draft"
CARGO_PKG_NAME="$draft" CARGO_MANIFEST_DIR="$PWD" CARGO_PKG_VERSION=0.1.0 \
  rustc --edition=2021 -O --crate-name "${draft//-/_}" src/main.rs \
  --extern "beanfx=$release/libbeanfx.rlib" "${libs[@]}" -o "$bin" || cargo_run "$@"
exec "$bin" "$@"
