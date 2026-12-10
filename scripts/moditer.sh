#!/bin/sh
# The quick loop for getting a mod pack to start on the converted game: converts the jars (vanilla definitions
# included, from the server jar in .vanilla/), debug-builds the simulator and runs a script against it, then prints
# what went wrong.
#
#   scripts/moditer.sh [--skip-convert] [--release] [--profile] SCRIPT JAR...
#
# SCRIPT is a simulator script (scripts/sim/startup.script joins a player and ticks; see crates/modkit/src/sim.rs for
# the commands). The full log is in moditer.log: with CALCITE_TRACE on, every Java exception thrown in converted code
# is printed with its Java stack, and each vanilla bootstrap class reports how long it took to load. --profile turns
# on CALCITE_PROFILE (call counts and inclusive times per converted method; it also turns off the call-site caches,
# so timings with it are slower). Remember `calcite-modport --none` before committing: crates/mods must not hold a
# converted pack in git.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
convert=1 profile=debug prof=
while :; do
  case "${1:-}" in
    --skip-convert) convert=; shift ;;
    --release) profile=release; shift ;;
    --profile) prof=1; shift ;;
    *) break ;;
  esac
done
script=$(cd "$(dirname "$1")" && pwd)/$(basename "$1"); shift
cd "$root"
if [ -n "$convert" ]; then
  cargo build -q --release -p calcite-modport
  ./target/release/calcite-modport --report moditer-report.md "$@" | tail -1
fi
if [ "$profile" = release ]; then
  CARGO_INCREMENTAL=0 cargo build -q --release -p calcite-modrun
else
  CARGO_INCREMENTAL=0 cargo build -q -p calcite-modrun
fi
set +e
if [ -n "$prof" ]; then
  CALCITE_PROFILE=1 CALCITE_TRACE=1 ./target/$profile/calcite-modrun "$script" > moditer.log 2>&1
else
  CALCITE_TRACE=1 ./target/$profile/calcite-modrun "$script" > moditer.log 2>&1
fi
echo "exit $?"
grep -v "^\[trace\]   at" moditer.log | grep -v "ClassNotFoundException" | grep -v "^\[profile\]" | head -60 | cut -c1-260
