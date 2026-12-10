#!/bin/sh
# Builds target/calcite-extractors.jar: Calcite's Java data extractors (the programs the build scripts run on the
# JVM to read vanilla's blocks, shapes, light, sounds and the rest) plus crates/data/build/Reports.java, compiled
# against the vanilla server in .vanilla/ and packed as a Fabric mod whose `calcite:main` entrypoints are the
# extractors. calcite-modport converts it with a mod pack, and `calcite-modrun extract` then runs the extractors on
# the converted game with the mods loaded, so the generated tables cover the mods' blocks (see scripts/mods.sh).
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$root/vanilla.toml")
vanilla="$root/.vanilla/$version"
jdk=$(ls -d "$root"/.vanilla/jdk-* | head -1)
out="$root/target/calcite-extractors"
rm -rf "$out"
mkdir -p "$out/classes"
classpath="$vanilla/bundle/META-INF/versions/$version/server-$version.jar"
for library in $(find "$vanilla/bundle/META-INF/libraries" -name '*.jar' | sort); do
  classpath="$classpath:$library"
done
sources=$(ls "$root"/crates/data/build/*.java "$root"/crates/physics/build/*.java "$root"/crates/pathfinding/build/*.java \
  "$root"/crates/worldgen/build/*.java | grep -v '/Extractors\.java$')
"$jdk/bin/javac" -nowarn -proc:none -d "$out/classes" -cp "$classpath" $sources
entries=""
for source in $sources; do
  name=$(basename "$source" .java)
  entries="$entries${entries:+,}\"$name\""
done
cat > "$out/classes/fabric.mod.json" <<JSON
{"schemaVersion":1,"id":"calcite_extractors","name":"Calcite data extractors","version":"1","environment":"*",
 "entrypoints":{"calcite:main":[$entries]}}
JSON
(cd "$out/classes" && "$jdk/bin/jar" --create --file "$root/target/calcite-extractors.jar" .)
echo "$root/target/calcite-extractors.jar"
