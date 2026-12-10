#!/bin/sh
# Converts the Java mods in a folder (default: ./mods) to Rust and rebuilds the server with them.
#
#   scripts/mods.sh [MODS_DIR]
#
# Then type `restart` in the running server's console: the new build takes over without kicking anyone (players see
# a short "reconfiguring" screen). The conversion report, with every call the bridge does not answer yet and every
# vanilla mixin target with no Calcite site, is written to mods-report.md.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
mods=${1:-mods}
[ -d "$mods" ] || { echo "no folder $mods: put mod jars (Fabric, Quilt, Forge or NeoForge) there" >&2; exit 1; }
set -- "$mods"/*.jar
[ -e "$1" ] || { echo "no jars in $mods" >&2; exit 1; }
cargo run -q --release --manifest-path "$root/Cargo.toml" -p calcite-modport -- --report mods-report.md "$@"
# Each converted mod is its own crate: incremental build data for them is large and rarely reused.
CARGO_INCREMENTAL=0 cargo build --release --manifest-path "$root/Cargo.toml" -p calcite-server
echo "built $root/target/release/calcite-server: type restart in the server console to switch to it"
