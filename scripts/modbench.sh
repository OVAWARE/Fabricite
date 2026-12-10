#!/bin/sh
# Runs the benchmark workloads of crates/modbench on the JVM and converted, one after the other, for comparison.
#
#   scripts/modbench.sh
#
# Needs a JDK 25 (`java` and `javac` on PATH, or JAVA_HOME), the vanilla server bundle in .vanilla/ (as the parity
# tests use) and FABRIC_LOADER set to a Fabric Loader jar (Bench is a Fabric mod). The JVM numbers come from the same Bench.java the converted crate was made from; each workload
# runs a warm-up tenth first on both sides.
set -eu
: "${FABRIC_LOADER:?set FABRIC_LOADER to a Fabric Loader jar}"
root=$(cd "$(dirname "$0")/.." && pwd)
version=$(ls "$root/.vanilla" | grep -E '^[0-9]' | sort -V | tail -1)
bundle="$root/.vanilla/$version/bundle/META-INF"
server="$bundle/versions/$version/server-$version.jar"
libraries=$(find "$bundle/libraries" -name '*.jar' | tr '\n' ':')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
java=${JAVA_HOME:+$JAVA_HOME/bin/}java
javac=${JAVA_HOME:+$JAVA_HOME/bin/}javac
"$javac" -nowarn -d "$work" -cp "$FABRIC_LOADER:$server:$libraries" "$root/crates/modbench/java/Bench.java"
echo "JVM:"
(cd "$work" && "$java" -cp "$work:$FABRIC_LOADER:$server:$libraries" bench.Bench)
echo "Converted:"
CARGO_INCREMENTAL=0 cargo test -q --release --manifest-path "$root/Cargo.toml" -p calcite-modbench -- --nocapture 2>&1 | grep '^bench'
