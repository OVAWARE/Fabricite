use std::env;
use std::path::Path;
use std::process::Command;

use calcite_vanilla::Vanilla;

use crate::inputs;

const LAUNCHER: &str = "build/Extractors.java";

pub struct Extraction {
    pub source: &'static str,
    pub outputs: &'static [&'static str],
}

/// For modded builds: the datagen reports (registries.json, blocks.json) written by the converted game with the mods
/// loaded, in place of vanilla's (see `Vanilla::modded`).
pub const REPORTS: Extraction =
    Extraction { source: "build/Reports.java", outputs: &["registries.json", "blocks.json", "mod_item_components.json"] };

/// Extractors whose output does not depend on blocks (or covers content Calcite does not take from mods yet: entity
/// types, mob effects, attributes). In a modded build they may fail on the converted game, and then run on the JVM
/// against vanilla. Any other extractor failing there fails the build, since its tables would miss the mods' blocks.
const VANILLA_IN_MODDED_BUILDS: &[&str] = &[
    "build/CommandTrees.java",
    "build/DebugNames.java",
    "build/GameEvents.java",
    "build/GameRuleDefinitions.java",
    "build/EnvironmentAttributes.java",
    "build/SlotRanges.java",
    "build/AttributeDefaults.java",
    "build/MobEffectDefinitions.java",
    "build/EntityTypeDefinitions.java",
    "build/EntityDataLayouts.java",
    "build/SpawnRules.java",
    "build/CraftingData.java",
];

pub fn run(manifest_dir: &Path, vanilla: &Vanilla, out_dir: &Path, extractions: &[&Extraction]) {
    let Some(runner) = Vanilla::modded() else {
        run_with(manifest_dir, vanilla, out_dir, extractions, None);
        return;
    };
    // A modded build runs every extractor twice: on the JVM against vanilla, then on the converted game with the
    // mods loaded. The converted output is used; where an extractor could not compute part of it there (it wrote
    // null for a top-level key), or failed and is allowed to, vanilla's is used.
    let shipped = out_dir.join("vanilla");
    std::fs::create_dir_all(&shipped).expect("OUT_DIR is writable");
    let on_jvm: Vec<&Extraction> = extractions.iter().copied().filter(|extraction| extraction.source != REPORTS.source).collect();
    run_with(manifest_dir, vanilla, &shipped, &on_jvm, None);
    let failed_list = out_dir.join("extract-failed.txt");
    let _ = std::fs::remove_file(&failed_list);
    run_with(manifest_dir, vanilla, out_dir, extractions, Some(&runner));
    let failed = std::fs::read_to_string(&failed_list).unwrap_or_default();
    let failed: Vec<&str> = failed.lines().filter(|line| !line.is_empty()).collect();
    for extraction in &on_jvm {
        let stem = Path::new(extraction.source).file_stem().and_then(|stem| stem.to_str()).unwrap_or_default();
        if failed.contains(&stem) {
            assert!(
                VANILLA_IN_MODDED_BUILDS.contains(&extraction.source),
                "{} failed on the converted game (see the build output), and its tables must cover the mods' blocks",
                extraction.source
            );
            println!("cargo::warning={} does not run on the converted game yet: vanilla's data is used", extraction.source);
            // An extractor that writes a whole folder (its output is ".") runs on the JVM again, into the real
            // folder: copying the vanilla folder would replace the other extractors' converted output.
            if extraction.outputs.iter().any(|output| shipped.join(output).is_dir()) {
                run_with(manifest_dir, vanilla, out_dir, &[*extraction], None);
                continue;
            }
            for output in extraction.outputs {
                std::fs::copy(shipped.join(output), out_dir.join(output)).expect("the extractor wrote its output");
            }
            continue;
        }
        for output in extraction.outputs.iter().filter(|output| output.ends_with(".json")) {
            fill_from_vanilla(&out_dir.join(output), &shipped.join(output), extraction.source);
        }
    }
    assert!(!failed.contains(&"Reports"), "build/Reports.java failed on the converted game");
}

/// Top-level keys of a converted extractor's JSON output that it wrote as null take vanilla's value.
fn fill_from_vanilla(converted: &Path, vanilla: &Path, source: &str) {
    let read = |path: &Path| -> serde_json::Value {
        let text = std::fs::read_to_string(path).unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
        serde_json::from_str(&text).unwrap_or_else(|error| panic!("{} is not JSON: {error}", path.display()))
    };
    let mut ours = read(converted);
    let Some(object) = ours.as_object_mut() else {
        return;
    };
    let missing: Vec<String> = object.iter().filter(|(_, value)| value.is_null()).map(|(key, _)| key.clone()).collect();
    if missing.is_empty() {
        return;
    }
    let theirs = read(vanilla);
    for key in missing {
        println!("cargo::warning={source}: {key} is not computed on the converted game yet: vanilla's is used");
        object.insert(key.clone(), theirs[&key].clone());
    }
    std::fs::write(converted, ours.to_string()).expect("OUT_DIR is writable");
}

fn run_with(manifest_dir: &Path, vanilla: &Vanilla, out_dir: &Path, extractions: &[&Extraction], runner: Option<&Path>) {
    let launcher = manifest_dir.join(LAUNCHER);
    let mut command = match runner {
        // calcite-modrun takes the launcher's own arguments and runs the converted extractors.
        Some(runner) => {
            let mut command = Command::new(runner);
            command.arg("extract");
            command
        }
        None => {
            let classpath =
                env::join_paths(vanilla.classpath()).expect("classpath entries contain a separator");
            let mut command = Command::new(vanilla.java());
            command.arg("-cp").arg(classpath).arg(&launcher);
            command
        }
    };
    for extraction in extractions {
        command.arg(manifest_dir.join(extraction.source));
        command.arg(extraction.outputs.len().to_string());
        for output in extraction.outputs {
            command.arg(out_dir.join(output));
        }
    }
    let status = command
        .current_dir(out_dir)
        .status()
        .unwrap_or_else(|error| panic!("cannot start the extractors: {error}"));
    // In a modded build, failures are listed in extract-failed.txt and handled by `run`.
    assert!(status.success() || (runner.is_some() && status.code() == Some(2)), "the extractors failed with {status}");
    inputs::watch(&launcher);
    for extraction in extractions {
        inputs::watch(&manifest_dir.join(extraction.source));
    }
}
