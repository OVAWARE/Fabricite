# calcite-modport: Java mods as Rust

`calcite-modport` turns Minecraft Java mods (Fabric, Quilt, Forge and NeoForge jars) into Rust that is compiled into
Calcite. There is no JVM at run time: each method's bytecode becomes a Rust function, mixins are woven into the
code they target, and calls the mod makes into the JDK, the game or its loader go through a bridge
(`crates/modkit`) that answers them from Calcite's own world.

```
scripts/mods.sh [mods]          # convert every jar in ./mods and build the server with them
```

Then type `restart` in the running server's console. The new build takes over without kicking anyone: players see
a short "reconfiguring" screen, and the new mods reach their clients through the fresh configuration phase (see
`crates/server/src/restart.rs`).

The converter on its own:

```
calcite-modport [--out DIR] [--report FILE] [--top N] [--check] [--keep-all] [--no-libraries] JAR...
calcite-modport [--out DIR] --none
```

- `--report FILE`: writes the conversion report (per-mod numbers, every call the bridge does not answer yet, every
  vanilla mixin target with no Calcite site).
- `--top N`: how many entries each list of the report shows (60 by default).
- `--check`: converts without writing, for CI.
- `--none`: writes the crate with no mods (Calcite as it is without them).
- `--keep-all`: converts every method, not only the ones reachable from the mods' entry points.

## How it works

**Bytecode to Rust.** Every method becomes a `fn(&mut Rt, &[Value]) -> JResult<Value>`: one loop over a `match` on
the bytecode offset, with the operand stack and locals as Rust locals. Exceptions are `Err` values that jump to the
method's handlers. Long, int and float arithmetic follows the JVM exactly (overflow, `/` and `%` signs, NaN rules,
`Float.toString`/`Double.toString`). `invokedynamic` covers lambdas, method references and string concatenation.

**Reachability.** Only code that can run is converted: the mods' entry points and mixins are roots; class literals,
`Class.forName("...")`, `ServiceLoader` providers and reflected members (`getDeclaredMethod("x")`, fields of
serialised classes, record accessors) keep more. A pack of 35 mods and their libraries is about 31,000 methods out
of 250,000.

**Libraries.** Libraries that mods bundle (`META-INF/jars`) are converted with them. Libraries the vanilla server
ships are converted from the server's bundle as far as mods reach them: Gson, Guava, fastutil, DataFixerUpper,
Brigadier (all but the command tree, which becomes Calcite's commands), commons-lang/io, JOML. Some of vanilla
itself is converted the same way, because it is plain data code that behaves the same anywhere: `net.minecraft.nbt`
(tags, `NbtOps`, the SNBT parser) and its packrat parser. Mods then get the game's own behaviour, not a model of it.

**Large output.** Above 6 MB of Rust, the output is split into one crate per strongly connected group of modules, so
`rustc` builds them in parallel and in bounded memory.

**The bridge** (`crates/modkit`). JDK classes are Rust natives over Rust data: strings, boxing, `StringBuilder`,
collections (with Java's iteration order: `HashMap` and `HashSet` by hash bucket, `TreeMap` and `TreeSet` sorted, with
the navigation methods; map views are live and entries write through), streams and collectors, `Optional`,
functional interfaces, regex (Java syntax and replacement rules), `java.time`, `java.nio.file`, readers and writers,
byte streams (`DataInput`/`DataOutput`, `ByteArray*`, file streams, gzip and zlib streams, and a mod's own stream
classes), `NbtIo` over files and streams, `DecimalFormat` (rounding the exact binary value, as Java does), `Math` and
`StrictMath`, reflection with generic signatures and annotations, `MethodHandles`, `Proxy`, `BigInteger`/`BigDecimal`,
`BitSet`, `HexFormat`, `CharBuffer`, `UUID` (including name-based UUIDs), atomics, locks, semaphores, executors and
threads. Which native answers a call is worked out once per call site and kept, so the string-keyed tables are
searched only the first time. Game classes
are handles onto Calcite's world (players, levels, blocks, items, commands, text components, boss bars, world clocks,
the tab list). Mod classes that extend a JDK or game class (a mod's `HashMap`, `Thread` or `BossEvent` subclass) get a
base object that their inherited calls run on.

**Threads.** Converted mods run on the server thread. `Thread.start` runs the thread's `run` at the next tick
(`join` runs it at once), executors run their tasks at tick start, and daemon threads, which are background loops,
are not run (the log says so once).

**Mixins.** Injectors into other mods' (or a library's) classes are woven into the converted target. Injectors into
vanilla methods run where Calcite has a *site*: a place in its Rust code that does what the vanilla method does
(`crates/modkit/src/sites.rs`). Woven code supports `@Inject` (with `CallbackInfo`, cancelling and return values),
`@Redirect`, `@ModifyArg(s)`, `@ModifyVariable`, `@ModifyConstant`, `@Overwrite`, `@Accessor` and `@Invoker`, and
MixinExtras' `@ModifyReturnValue`, `@ModifyExpressionValue` and `@WrapOperation`. A mixin's added fields and
methods (duck interfaces) work on game handles too. Mixins for the client only are skipped.

**Client code.** Instructions that use game client classes are translated too, and fail with
`NoClassDefFoundError` only if they run, as they would on a dedicated server; methods that check `isClientSide`
first never reach them.

## Checking it

`crates/conformance` holds three Java programs that are compiled, run on the JVM, converted and run as Rust, and the
two outputs must be identical line for line (`cargo test -p calcite-conformance`; `scripts/conformance.sh` rebuilds
it):

- the JDK as mods use it, including the failure cases (exceptions and their messages);
- vanilla's own classes, run against the real server jar on the JVM: NBT and `NbtIo`, codecs built with
  `RecordCodecBuilder` over `NbtOps` and `JsonOps`, `Vec3`, `BlockPos`, `Mth`;
- Sponge's configurate object mapper over HOCON, as server mods use it for their config files.

`calcite-modrun SCRIPT` runs converted mods against a simulated server (players joining, commands, ticks), which is
how a pack is tested without clients. `CALCITE_TRACE=1` prints the converted-code stack of every exception the
runtime raises, and the bridge call that raised it, and every command a sender is not allowed to run.

`scripts/modbench.sh` times typical mod workloads (`crates/modbench/java/Bench.java`) on the JVM and converted. On a
2-core machine, after a warm-up on both sides, the converted code was as fast as the JIT on plain arithmetic and
slower everywhere the work goes through objects: about 11 times on maps and lists, 2.5 on strings, 3.5 on Gson and
12 on DataFixerUpper codecs over NBT. Converted objects are reference-counted Rust values and JDK calls go through
the bridge, with no JIT to inline them; for event handlers and commands, which is most of what server mods run, the
cost is small, but a mod that runs heavy work every tick will be slower than on a Java server.

## What does not convert

These are limits of converting to a different server, not of the converter:

- **Vanilla mixin targets without a Calcite site.** A mixin into vanilla only runs where Calcite's Rust code has an
  equivalent place to call it from. The report lists every target that has none; injectors at `@At("INVOKE")` inside
  vanilla methods are the most common. A mod that changes how vanilla behaves (rather than adding to it through
  events and commands) is the hardest case.
- **New blocks, items and entities.** Registering content into the game's registries (`BlockBehaviour.Properties`,
  `Registry.register` of new types) needs Calcite's registries and network sync to take mod entries.
- **World generation changes** (biome modifications) are logged and not applied.
- **Packets a mod builds itself** are sent only for the packet types Calcite models (boss bars, the tab list); others
  are logged once and dropped.
- **Calls the bridge does not answer yet** throw `UnsupportedOperationException` naming the method, which a mod sees
  like any exception (most catch it in the failing feature). The report lists them all, with how often each occurs
  (`--top N` lists more than the first 60).
- **Threads that wait for each other.** A mod's thread runs on the server thread at the next tick, to the end.
  `Semaphore.acquire` or `CountDownLatch.await` that would have to wait for another thread throws
  `IllegalStateException` saying so, since nothing else can run meanwhile. Chunky's pregeneration task is the main
  example: its commands, settings and progress work, generating does not.
- **AWT and image I/O** (`ImageIO`, `BufferedImage`) are not provided.
- `BigInteger` and `BigDecimal` hold 128 bits; larger values throw `ArithmeticException` saying so.
