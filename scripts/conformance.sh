#!/bin/sh
# Rebuilds the conformance check: compiles crates/conformance/java with javac, records what the JVM prints in
# expected.txt, converts the jar into crates/conformance with calcite-modport, then runs the test.
#
# Three programs run in one jar, and the converted Rust must print exactly what the JVM printed:
#   Conformance       the JDK as mods use it (strings, collections and their iteration order, streams, reflection,
#                     proxies, regex, files, time, Gson, threads, big numbers, ...)
#   GameConformance   vanilla's own classes (NBT and NbtIo, DataFixerUpper codecs over NbtOps and JsonOps, Vec3,
#                     BlockPos, Mth), run against the real server jar on the JVM
#   ConfigConformance Sponge's configurate over HOCON (object mapping, as server mods use for their config files)
#
# Needs JDK 25 (javac, java, jar), the vanilla server unpacked in .vanilla/26.3 (run the server once), the Fabric
# loader jar for ModInitializer (FABRIC_LOADER=/path/to/fabric-loader.jar) and a folder with the configurate jars
# (CONFIG_LIBS=/path holding config-1.4.1, configurate-core-4.1.2, configurate-hocon-4.1.2 and geantyref-1.3.11:
# many mods bundle them in META-INF/jars).
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
crate="$root/crates/conformance"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
: "${FABRIC_LOADER:?set FABRIC_LOADER to a fabric-loader jar}"
: "${CONFIG_LIBS:?set CONFIG_LIBS to a folder with the configurate jars}"
vanilla="$root/.vanilla/26.3/bundle/META-INF"
server=$(find "$vanilla/versions" -name 'server-*.jar' | head -n 1)
[ -n "$server" ] || { echo "no server jar under .vanilla: run the server once to unpack the vanilla bundle" >&2; exit 1; }
libraries=$(find "$vanilla/libraries" -name '*.jar' | tr '\n' ':')
config_jars="config-1.4.1.jar configurate-core-4.1.2.jar configurate-hocon-4.1.2.jar geantyref-1.3.11.jar"
config=""
for jar in $config_jars; do config="$config:$CONFIG_LIBS/$jar"; done
classpath="$FABRIC_LOADER:$server:$libraries$config"
javac -nowarn -d "$work/classes" -cp "$classpath" "$crate"/java/*.java
cp "$crate/java/fabric.mod.json" "$work/classes/"
mkdir -p "$work/classes/META-INF/jars"
for jar in $config_jars; do cp "$CONFIG_LIBS/$jar" "$work/classes/META-INF/jars/"; done
(cd "$work/classes" && jar cf "$work/conformance.jar" fabric.mod.json conf META-INF/jars)
mkdir "$work/run"
(cd "$work/run" && java -Dstdout.encoding=UTF-8 -Dfile.encoding=UTF-8 -cp "$work/classes:$classpath" Run) > "$crate/expected.txt"
cargo run -q --release -p calcite-modport -- --out "$crate" "$work/conformance.jar"
cargo test -q -p calcite-conformance
