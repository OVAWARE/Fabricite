# Handoff: Java mods on Calcite (the `java-mod-conversion` branch)

This file is for whoever picks up this work next. It covers the following, in order:

1. What the owner asked for.
2. How the conversion works.
3. What is done and what is not.
4. How to run the work loop, with the costs and traps found so far.
5. What to do next.

Read it whole before changing anything.

Two other documents go into more detail:

- `crates/modport/README.md` covers the converter, the runtime and the benchmarks.
- The doc comments at the top of each module in `crates/modkit/src/` cover the runtime.

## 1. Goals (from the owner)

Calcite is a Minecraft Java Edition server written in Rust. Upstream is `tinuxongit/calcite`, which takes no PRs. This fork is `OVAWARE/Fabricite`.

The owner asked for:

- **Java mods made to work by converting them to Rust.** In the owner's words: "a converter turning java mods into rust mods", a full port, "not just some" call sites.
- **Mixins working.** That includes mixins that inject into *other mods*, not only into vanilla.
- **The kickless restart working with mods.** A running server takes over a new build without disconnecting anyone.
- **Testing and benchmarking with big mods**, until the result is at 100%.
- **Modded clients only.** The owner settled this: blocks with behaviour, shown 1:1 to vanilla clients, are not possible. So Fabric clients with the same mods installed are the target.

  The server must support all functionality of any mod. In the owner's words: "blocks items liquids uis mobs keybinds etc".

- **Speed matters.** The owner called the earlier state "really terrible", meaning both that it was slow and that mods could not add blocks.

The owner expects real progress reports and does not want claims of "done" that were not tested in game. The plan agreed with the owner has four phases and a speed track:

| Phase | Content | State |
|---|---|---|
| 1. Registries and sync | Load mods before the world. Extend Calcite's block, state, item and fluid tables at startup. Fabric registry sync for modded clients. Mod data packs (recipes, loot, tags). | **In progress.** Mod registration works. Tables are generated at build time by running Calcite's extractors converted (see "Modded builds" in section 3). Registry sync and mod data packs are written. None of it has been tried with a client. |
| 2. Blocks and items in the world | Placing, breaking, drops, `use`, neighbour updates, ticks, item use, all through the mods' converted code | Not started |
| 3. Block entities, menus (UIs), custom packets | `BlockEntity` tick/save/load, `MenuType` and screens over the network, mod payloads | Not started |
| 4. Fluids, entities and mobs | Mod fluids, entity types, AI, spawning | Not started |
| Speed | Covered in section 5 | Partly done |

A phase is only done when it works with a real Fabric client in game, not just in the simulator.

## 2. How it works

### Crates

| Crate | What it is |
|---|---|
| `calcite-modport` | The converter. It reads mod jars, mixin configs and nested jars, plus the vanilla server jar. It writes Rust into `crates/mods`. |
| `calcite-modkit` | The runtime the generated code runs on. It provides the values and objects, the JDK and library natives, the bridge to Calcite's world, the mixin runtime, events, and the simulator (`sim.rs`). |
| `calcite-mods` | The generated crate. **It must be empty in git**: run `./target/release/calcite-modport --none` before committing. |
| `calcite-modrun` | Runs the converted mods against the simulator. This is the fast test loop. |
| `crates/conformance` | Java programs that must print exactly what the JVM printed (`expected.txt`). The generated `parts/` are committed. Regenerate with `scripts/conformance.sh`. |
| `crates/modbench` | JVM vs converted benchmarks. Run them with `scripts/modbench.sh`. |
| Server integration | `crates/server/src/game/converted_mods.rs` and `crates/server/src/restart.rs` (the kickless restart onto a new build). |

### The conversion model

- Every JVM method becomes `fn(&mut Rt, &[Value]) -> JResult<Value>`.
  - `Value` is `Void | I | J | F | D | R(Ref)`.
  - Objects are `Rc<RefCell<Kind>>`. A converted object is `Kind::Instance { class, fields: Vec<(&str, Value)> }`, and fields are found by name.
  - Many JDK types are native kinds (`Kind::List`, `Kind::Map(JMap)`, `Kind::Str`, ...).
- **Calls:**
  - Direct paths (`rt.enter(crate::mX::cY::mZ)`) are used where the target is known.
  - Other calls go through `rt.invoke(...)`, or `rt.invoke_at(site, ...)` for virtual and interface calls.
  - Anything not converted goes to the **bridge**: the natives in `jdk.rs`, `mc.rs`, `time.rs`, `handles.rs` and the rest.
- **Splitting:** output is packed into independent ~3 MB chunk crates (`parts/partN`). Cross-chunk calls go through `calcite_modkit::linked!` (`linker.rs`, `modport/src/split.rs`). A single 64 MB crate makes rustc run out of memory on this machine.
- **The `server` library (new this session):** vanilla's *definition* layer is converted from the server jar like a library.
  - That means blocks, block states, items, fluids, registries, sounds, voxel shapes, loot, NBT and codecs.
  - The *world* layer stays native or bridged: server, levels, chunks, entities, network, commands.
  - Which vanilla classes are converted is decided in `crates/modport/src/lib.rs`, by `VANILLA_PACKAGES` and `VANILLA_NATIVE`. The most specific entry wins. Entries ending in `/` are packages; others match a class and its `$` inner classes.
  - `VANILLA_REPLACED_INIT` drops a class's `<clinit>` in favour of `mc::replaced_init`.
  - `VANILLA_REPLACED_METHODS` drops single methods so that a bridge native answers instead.
- **Vanilla bootstrap:** `Rt::bootstrap_vanilla` (in `rt.rs`) runs before mods start.
  - It runs `SharedConstants.tryDetectVersion`, which reads `version.json`; that file is kept from the server jar.
  - It then initialises SoundEvents, Fluids, Blocks, EntityTypes, Items, BlockEntityType, MenuType, RecipeType, RecipeSerializer and DataComponents.
  - This puts vanilla ids first and mod ids after them, the same order a Fabric client builds. Registry sync depends on that.
  - The same classes are reach roots (`BRIDGE_BUILT` in `modport/src/reach.rs`), because reachability pruning would otherwise drop them.
- **Fabric API** (`fabric-api.jar` and its nested modules) is *provided* by Calcite: it is not converted. Missing pieces get natives in `mc.rs`.
  - Natives exist for `FabricParticleTypes`, `FabricBlockEntityTypeBuilder`, `FabricCreativeModeTab.builder`, `addValidBlock` and `addAlias`, plus no-op recipe/lookup/condition registrations.
  - Fabric also injects interfaces into vanilla classes. The list is in the `*.classtweaker` files of the nested jars, under `transitive-inject-interface`.
- **Lazy block state caches:** converted code's calls to `BlockState.initCache()` are deferred. The cache is built the first time one of its fields is read (`Rt::state_field` and `defer_state_cache`, with the emit side in `modport/src/emit.rs`). This skips building caches for about 30k vanilla states that Calcite's world never reads.
- **Call-site caches (new this session):** every converted virtual or interface call, static field access, field access and static-initialiser check has a site number.
  - Numbers are given out by `next_site()` in `emit.rs`.
  - Under that number the runtime (`Rt::*_at` in `rt.rs`, `Site`) keeps the receiver class and the code it ran, the static slot, or the field index.
  - Static fields now live in slots (`static_values`).
  - **`CALCITE_PROFILE=1` turns the call caches off**, so profiled timings are pessimistic.

## 3. State right now

### Tests and checks

- The conformance test passes; its output is identical to the JVM's.
- modkit and modport unit tests pass.
- `cargo check` of the server and modrun passes with `--none`.
- `cargo test -p calcite-server` has 8–9 `creation_parity` failures: amplified_world, command_line, hive_under_fire, game_test_server_* and normal_world.
  - They are caused by timeouts, "Can't keep up" and the JVM printing `Picked up JAVA_TOOL_OPTIONS`.
  - A pristine upstream checkout fails the same way, so they are environmental and not regressions.
  - They were last run before this session's runtime changes and have not been re-run since.

### Modded builds: Calcite's tables with mod blocks

Calcite's per-state tables (shapes, light, sounds, physics, interactions, ...) are generated at build time by Java extractors in `crates/*/build/*.java`. For a modded build, `scripts/mods.sh` converts those extractors along with the mods. It then builds the server with `CALCITE_MODDED` set to a `calcite-modrun` binary, and the build scripts run `calcite-modrun extract` instead of the JVM. The tables come out with the mods' blocks after vanilla's.

- **Nothing is specific to a mod.** A mod's behaviour comes only from converting its code; fixes go in the converter or the runtime.
- **Extractors that may fail** in a modded build are listed in `VANILLA_IN_MODDED_BUILDS` (`crates/data/build/extractor.rs`); vanilla's JVM output is used for them. They are CommandTrees, DebugNames, GameEvents, GameRuleDefinitions, EnvironmentAttributes, SlotRanges, AttributeDefaults, MobEffectDefinitions, EntityTypeDefinitions, EntityDataLayouts, SpawnRules and CraftingData. A top-level JSON key written as `null` is filled from vanilla's output.
- **Mod classes in the generators.** The generators map a block's declaring classes to Calcite's ported rules. In a modded build, an unknown (mod) class takes the rule of its vanilla base class (`crates/data/build/unmapped.rs`). Each such class is listed in `OUT_DIR/mod-hooks.txt` with a cargo warning: those are the places where phase 2 must run the mod's own code. A vanilla build still fails on an unknown class.
- **Runtime pieces this needed:**
  - Constants of natively answered vanilla classes are evaluated at conversion (`crates/modport/src/constants.rs`, written to the `calcite/native-constants.txt` resource and answered by `mc::native_constant`).
  - Reference equality follows Java's box caches (`Rt::strings_equal`).
  - Accessors and invokers of mixins woven into converted classes have generated bodies.
  - `CALCITE_TRACE=1` traces converted `throw`s with their Java stack.
- **Mod block and fluid states are numbered** before the registries freeze (`Rt::number_late_states`), as Fabric API does: vanilla numbers only its own states in `Blocks.<clinit>`. With FD, its 2580 states take ids 35723–38302, after vanilla's.
- **Mods' overrides of block hooks** take the rule of the vanilla class below them and are listed: `mod-hooks.txt` in the `calcite-data` and `calcite-worldgen` build output folders, and a cargo warning. These are what phase 2 has to run as mod code.
- **Mod items' default components** come from `Reports.java` (`mod_item_components.json`), built with the game's component initializers. The converted game loads no data-driven registries, so a lookup with stand-ins answers them (`Reports.lenientLookup`). That was checked on the JVM against vanilla's report.
- **Items' components are not bound at run time** in the converted game (`Item.components()` throws "Components not bound yet"). Mod code that reads them will fail until the runtime binds them after mod init, which needs the same stand-in lookup.
- **Native resource keys keep their registry** (`Mc::ResourceKey(id, registry)`); before, an item key equalled the block key with the same id.
- **State (FD + Fabric API):** every required extractor runs on the converted game (`scripts/modded-extract.py`). The full `scripts/mods.sh` server build is being worked through: each failure so far was a generator or extractor assuming vanilla-only content.

Test an extraction without building the server (about 2 minutes, after `scripts/extractors.sh`, a conversion that includes `target/calcite-extractors.jar`, and a release build of `calcite-modrun`):

```
scripts/modded-extract.py target/release/calcite-modrun /some/out/dir
```

It prints the extractors that failed; the full log, with Java stacks, is `extract.log` in that folder.

### Resource conditions

`fabric:load_conditions` are applied as a data load lists files (`converted_mods::load_conditions_hold`, called from `packs/resources.rs`). Fabric's built-in conditions are answered by the server. Condition types that mods register (`ResourceConditions.register`) are run through the mod's converted code (`crates/modkit/src/conditions.rs`): the codec reads the condition through `JsonOps`, then `test` decides. Mods start after the first data load, so those conditions count as holding until `Game::decide_mod_conditions` runs; if one does not hold, the data loads again. Only the mods' own packs are filtered, not world data packs.

### Earlier work (before the vanilla-conversion phase)

- Many simpler mods convert and run, including Chunky and command/utility mods.
- The kickless restart onto a new build was tested live with a bot connected. `/heal` failed before the restart and worked after it, with no disconnect.
- At that point 91.8% of calls in the pack report were bridged.

### Farmer's Delight (the big test mod)

The test jars are:

- Farmer's Delight Refabricated `26.3-3.6.31+refabricated`.
- Fabric API `0.169.0+26.3`.

Both are on Modrinth. They were kept outside the repo, at `/home/claude/content/FarmersDelight.jar` and `/home/claude/corpus/jars/fabric-api.jar`; download them again into a folder of your own.

- **FD's whole `onInitialize` completes on the converted game.** Its blocks, items, block entity types, particles, creative tab and recipe serializers register into the real converted registries, after vanilla's.
- The only error left in the simulator log is FD's `SERVER_STARTING` handler, `VillageStructures.addNewVillageBuilding`. It needs `RegistryAccess.lookup` for the template-pool registry.
  - A native for `RegistryAccess.lookup` was written last and is **committed but untested**: it answers built-in registries from the converted `BuiltInRegistries.REGISTRY`, and data-driven ones as empty.
  - With that native, FD's handler should then fail on "Missing registry" for template pools. Mod worldgen is not wired in, and Calcite has native worldgen.
- Mod blocks **do not exist in Calcite's world yet**. That is the next part of phase 1.

### Speed

Benchmarks before this session, JVM vs converted, in ms:

| Workload | JVM | Converted |
|---|---|---|
| arith | 11 | 9 |
| collections | 38 | 416 |
| strings | 58 | 148 |
| gson | 132 | 474 |
| nbt | 77 | 969 |

They have not been re-run since the site caches went in. The modbench `nbt` workload was broken by an earlier vanilla-conversion experiment and needs re-checking.

Vanilla block bootstrap (`Blocks.<clinit>`):

| Build | Time |
|---|---|
| Debug, with the profiler | about 160 s |
| Debug, with site caches | about 97 s |
| **Release (opt-level 1)** | **14 s** |
| JVM | about 1–2 s |

Nearly all of the release time is voxel-shape work, mostly `WallBlock.makeShapes`. The chain is `Shapes.join` → `IndirectMerger.forMergedIndexes` → lambdas → `BitSetDiscreteVoxelShape` (see the profile from `--profile`).

A callgrind profile of the release build was taken but **not analysed**. It was in `/tmp` and is lost. Retake it with:

```
valgrind --tool=callgrind ./target/release/calcite-modrun scripts/sim/startup.script
```

That takes about 15 minutes.

Likely costs, all unconfirmed:

- **Lambda calls.** In `rt.invoke` the lambda path calls `descriptor::parameters()` and allocates on *every* call.
- **Calls on native receivers.** Calls on native objects such as fastutil's `DoubleArrayList.getDouble` go through `bridge` and native lookup.
- **Stack growth checks.** `stacker::maybe_grow` runs on every `enter`.
- **Fields found by name.**
- **Copying.** Many collection natives still copy the whole collection: `list_items(...)` clones, then `set_items`. `set`, `remove(int)`, `add(int,…)`, `poll`/`pop` and `clear` were made in-place this session through `in_list`, but `addAll`, `removeIf`, `sort`, `replaceAll`, the `Vector` ops and others still copy.

## 4. The work loop and its traps

```
cargo build --release -p calcite-modport
scripts/moditer.sh scripts/sim/startup.script /path/FarmersDelight.jar /path/fabric-api.jar
scripts/moditer.sh --skip-convert scripts/sim/startup.script                 # after modkit-only changes
scripts/moditer.sh --skip-convert --profile scripts/sim/startup.script       # call counts and inclusive times
```

- **Vanilla bundle.** Conversion needs the vanilla server bundle in `.vanilla/`, the same one the parity tests download.
- **Logs.** Output goes to `moditer.log`. `CALCITE_TRACE` prints every Java exception with its Java stack, and "(no bridge for X on a Y receiver: kind)" lines that show exactly which native is missing.
- **Build costs.** The machine has 2 CPUs and 7 GB.
  - The debug loop for FD plus vanilla takes about 6–8 minutes: about 5 to build and about 100 s for bootstrap.
  - A release build of the FD conversion (about 117 MB of Rust) takes about 20–35 minutes.
  - Any change in `calcite-modkit` rebuilds every part crate.
  - Batch several fixes per loop. Look ahead in the report: `--report` with `--top 3000` lists every call and field with no bridge, by count.
- **Before every commit**, run `./target/release/calcite-modport --none`.
- **`unsafe_code = "forbid"`** applies across the workspace, which is why site caches live in `Rt` and not in statics.
- **Natives vs converted classes.**
  - When adding natives for a vanilla class that is *converted*, the converted code wins unless the method is removed (`VANILLA_REPLACED_METHODS`). Bridge natives only answer when no converted code exists.
  - When moving a vanilla class from native to converted, check that the bridge never hands that class's objects to mod code as `Mc` values. Enums are the risk: an `Mc::MinecraftValue` will not `==` a converted enum constant.
- **Known weakness:** fields are found by name, so a private field shadowed by a same-named field in a subclass collides. This is not fixed yet.
- **Commits** go to `java-mod-conversion` on the fork (remote `fork` in the original working copy). The owner has not asked for PRs anywhere.

## 5. What to do next (suggested order)

1. **Speed first.** Every later step is slower to iterate on while bootstrap takes this long.
   - Retake the callgrind profile and fix what it shows.
   - Lambda shapes are now cached per target and erased descriptor (`LambdaShape`), and native call sites are cached. The profile from before that is stale.
   - Make collection natives in-place.
   - Reconsider `stacker` per call.
   - Re-run `scripts/modbench.sh` and record the numbers in `crates/modport/README.md`.
   - Target: vanilla bootstrap well under 2 s in release.
2. **Phase 1: the tables.** Done at build time instead of the runtime extension once planned: see "Modded builds" in section 3. What remains is getting the full build through and reading `mod-hooks.txt`.
3. **Finish the modded build and test it with a client.** Run `scripts/mods.sh` with FD and Fabric API to the end, read `mod-hooks.txt`, start the server and join with a Fabric client that has the same mods. Registry sync (`crates/server/src/registry_sync.rs`, `fabric:registry/sync`) and the mod data packs are written but untested in game.
4. **Mod data packs in world data.** Only the mods' own packs are filtered by resource conditions; Fabric filters every pack's JSON.
5. **Consider converting most of Fabric API** instead of providing it.
   - Its mixins into the now-converted vanilla definitions, such as registry sync, object builders and the item API, would then simply work, instead of being re-implemented as natives one by one.
   - Keep the world-facing parts (events, networking, lifecycle, commands) provided, because Calcite fires those events natively.
   - The selection could be a list like `VANILLA_NATIVE`.
6. Then phases 2–4. Test each with a real Fabric client (Fabric Loader plus the same mods) against `calcite-server` before calling it done.
