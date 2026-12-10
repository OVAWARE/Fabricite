//! calcite-modport: converts Java mod jars (Fabric, Quilt, Forge, NeoForge) into Rust code that runs inside Calcite.

pub mod analyze;
pub mod bytecode;
pub mod classfile;
pub mod codegen;
pub mod constants;
pub mod emit;
pub mod mixins;
pub mod model;
pub mod reach;
pub mod report;
pub mod split;

use std::path::Path;

/// Reads every jar, converts them together (so mixins can reach across mods) and returns the generated crate.
pub fn convert(jars: &[&Path], libraries: &[&Path], options: &codegen::Options) -> Result<(model::Batch, codegen::Output), String> {
    let mut mods = Vec::new();
    for jar in jars {
        let bytes = std::fs::read(jar).map_err(|error| format!("{}: {error}", jar.display()))?;
        model::read_jar(&jar.display().to_string(), bytes, &mut mods).map_err(|error| format!("{}: {error}", jar.display()))?;
    }
    // A provided jar (Fabric API) whose code Calcite implements can still ship data, such as the convention tags:
    // its data pack is kept, as a mod with no code.
    for jar in &mut mods {
        if jar.provided && jar.data_files > 0 {
            jar.classes.clear();
            jar.entrypoints.clear();
            jar.mixins.clear();
            jar.client_mixins.clear();
            jar.mixin_plugins.clear();
            jar.resources.retain(|(name, _)| name.starts_with("data/"));
            jar.provided = false;
            jar.problems.push("code provided by Calcite (Fabric API); only its data pack is kept".to_owned());
        }
    }
    mods.retain(|jar| !jar.client_only && !jar.provided);
    let mut mods = model::dedupe(mods);
    for library in libraries {
        let bytes = std::fs::read(library).map_err(|error| format!("{}: {error}", library.display()))?;
        mods.push(model::read_library(&library.display().to_string(), bytes).map_err(|error| format!("{}: {error}", library.display()))?);
    }
    let batch = model::Batch::new(mods);
    let output = codegen::generate(&batch, options);
    Ok((batch, output))
}

/// Packages of the (unobfuscated) vanilla server itself that are converted like a library: plain data code that
/// behaves the same anywhere, so mods get the game's own behaviour rather than a model of it. `NbtIo`'s file access
/// stays native.
/// What of the vanilla server jar is converted with the mods, as far as they reach it. Entries ending in `/` are
/// packages; others are classes (with their nested classes). The most specific entry of this list and
/// `VANILLA_NATIVE` decides.
///
/// The game's definitions are converted: blocks and their states and shapes, items and their components, fluids,
/// menus, registries, tags, sounds, loot, NBT. Mods extend them (a mod's block is a `Block` subclass calling into
/// `Block`), so converting them gives a mod's content the game's own behaviour.
pub const VANILLA_PACKAGES: &[&str] = &[
    "net/minecraft/",
    "com/mojang/math/",
    "net/minecraft/world/level/storage/loot/",
    // Registry and data classes that sit with entities and the server, which item, block and loot definitions use.
    "net/minecraft/world/entity/EntityType",
    "net/minecraft/world/entity/EntityTypes",
    "net/minecraft/server/packs/metadata/pack/PackFormat",
    // Records and enums of otherwise bridged packages: plain data that vanilla's definitions build and read.
    "net/minecraft/world/level/storage/DataVersion",
    "net/minecraft/server/packs/PackType",
    "net/minecraft/world/level/pathfinder/PathComputationType",
    "net/minecraft/world/entity/npc/villager/VillagerProfession",
    "net/minecraft/world/entity/npc/villager/VillagerData",
    "net/minecraft/world/entity/HumanoidArm",
    "net/minecraft/world/level/biome/Biome$Precipitation",
    "net/minecraft/network/chat/ResolutionContext",
    "net/minecraft/world/entity/EntityTypeIds",
    "net/minecraft/world/entity/EntityDimensions",
    "net/minecraft/world/entity/EntityAttachment",
    "net/minecraft/world/entity/EntityAttachments",
    "net/minecraft/world/entity/EntitySpawnReason",
    "net/minecraft/world/entity/MobCategory",
    "net/minecraft/world/entity/EquipmentSlot",
    "net/minecraft/world/entity/EquipmentSlotGroup",
    "net/minecraft/world/entity/ai/attributes/",
    "net/minecraft/world/entity/decoration/painting/PaintingVariant",
    "net/minecraft/world/entity/decoration/painting/PaintingVariants",
    "net/minecraft/server/network/Filterable",
    "net/minecraft/commands/BrigadierExceptions",
    "net/minecraft/world/entity/animal/chicken/ChickenSoundVariant",
    "net/minecraft/world/entity/animal/chicken/ChickenSoundVariants",
    "net/minecraft/world/entity/animal/cow/CowSoundVariant",
    "net/minecraft/world/entity/animal/cow/CowSoundVariants",
    "net/minecraft/world/entity/animal/feline/CatSoundVariant",
    "net/minecraft/world/entity/animal/feline/CatSoundVariants",
    "net/minecraft/world/entity/animal/pig/PigSoundVariant",
    "net/minecraft/world/entity/animal/pig/PigSoundVariants",
    "net/minecraft/world/entity/animal/wolf/WolfSoundVariant",
    "net/minecraft/world/entity/animal/wolf/WolfSoundVariants",
];
/// Vanilla code Calcite answers itself instead: the world mods act on (the server, levels, chunks, entities,
/// players, the network, commands), process-wide utilities whose static set-up belongs to a JVM, and value types
/// Calcite's own code hands to mods.
pub const VANILLA_NATIVE: &[&str] = &[
    "net/minecraft/client/",
    "net/minecraft/server/",
    "net/minecraft/network/",
    "net/minecraft/commands/",
    "net/minecraft/gametest/",
    "net/minecraft/data/",
    "net/minecraft/stats/",
    "net/minecraft/world/entity/",
    "net/minecraft/world/level/Level",
    "net/minecraft/world/level/chunk/",
    "net/minecraft/world/level/levelgen/",
    "net/minecraft/world/level/storage/",
    "net/minecraft/world/level/lighting/",
    "net/minecraft/world/level/entity/",
    "net/minecraft/world/level/pathfinder/",
    "net/minecraft/world/level/border/",
    "net/minecraft/world/level/saveddata/",
    "net/minecraft/world/level/dimension/",
    "net/minecraft/world/level/biome/",
    "net/minecraft/world/level/portal/",
    "net/minecraft/world/level/timers/",
    "net/minecraft/world/ticks/",
    "net/minecraft/world/scores/",
    "net/minecraft/util/profiling/",
    "net/minecraft/util/thread/",
    "net/minecraft/util/worldupdate/",
    "net/minecraft/nbt/NbtIo",
    "net/minecraft/resources/Identifier",
    "net/minecraft/resources/ResourceKey",
    "net/minecraft/world/phys/Vec3",
];

/// Vanilla classes converted without their static initializer, which sets up the JVM's thread pools and file
/// systems: Calcite gives the fields their methods use values of its own (`calcite_modkit::mc::replaced_init`).
pub const VANILLA_REPLACED_INIT: &[&str] = &["net/minecraft/util/Util"];

/// Methods of converted vanilla classes that are left out, so the bridge's own version runs instead:
/// `Util.fetchChoiceType` checks names against the DataFixer schemas, whose construction is most of a minute of
/// startup and which Calcite's own world storage does not use; without it the call answers null, as vanilla does
/// with the schema check turned off.
pub const VANILLA_REPLACED_METHODS: &[(&str, &str)] = &[("net/minecraft/util/Util", "fetchChoiceType")];

/// Whether a class of the vanilla server jar is converted: the most specific matching entry of `VANILLA_PACKAGES`
/// and `VANILLA_NATIVE` decides.
pub fn vanilla_converted(class: &str) -> bool {
    let matches = |entry: &str| {
        if entry.ends_with('/') {
            class.starts_with(entry)
        } else {
            class == entry || class.starts_with(&format!("{entry}$"))
        }
    };
    let best = |list: &[&str]| list.iter().filter(|entry| matches(entry)).map(|entry| entry.len()).max();
    match (best(VANILLA_PACKAGES), best(VANILLA_NATIVE)) {
        (Some(converted), Some(native)) => converted > native,
        (Some(_), None) => true,
        _ => false,
    }
}

/// Brigadier classes Calcite models itself, because commands registered with them become Calcite's commands: the
/// rest of Brigadier (string readers, exception types, suggestions) is converted like the other libraries.
pub const BRIGADIER_NATIVE: &[&str] = &[
    "com/mojang/brigadier/CommandDispatcher",
    "com/mojang/brigadier/Command",
    "com/mojang/brigadier/ParseResults",
    "com/mojang/brigadier/RedirectModifier",
    "com/mojang/brigadier/SingleRedirectModifier",
    "com/mojang/brigadier/ResultConsumer",
    "com/mojang/brigadier/AmbiguityConsumer",
    "com/mojang/brigadier/arguments/",
    "com/mojang/brigadier/builder/",
    "com/mojang/brigadier/tree/",
    "com/mojang/brigadier/context/",
    "com/mojang/brigadier/exceptions/CommandSyntaxException",
];

/// The libraries of the vanilla server that converted mods may call and Calcite does not model itself: they are
/// converted along with the mods, as far as the mods reach into them.
pub const VANILLA_LIBRARIES: &[&str] = &["server", "brigadier", "gson", "guava", "failureaccess", "datafixerupper", "fastutil", "commons-lang3", "commons-io", "joml", "jopt-simple"];

pub fn vanilla_libraries(root: &Path) -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                pending.push(path);
            } else if path.extension().is_some_and(|ext| ext == "jar") {
                let name = path.file_name().and_then(|name| name.to_str()).unwrap_or_default();
                if VANILLA_LIBRARIES.iter().any(|library| name.starts_with(&format!("{library}-")) && name[library.len() + 1..].starts_with(|c: char| c.is_ascii_digit())) {
                    found.push(path);
                }
            }
        }
    }
    found.sort();
    found
}
