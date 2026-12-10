#![allow(unused, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::mixin::*;

pub use ::calcite_modbench_part0::m0_bench::c0;
pub use ::calcite_modbench_part0::m0_bench::c1;
pub use ::calcite_modbench_part0::m0_bench::c2;

pub static CLASSES: &[&ClassInfo] = &[&c0::CLASS, &c1::CLASS, &c2::CLASS];
pub static MIXINS: &[MixinDef] = &[];
pub static RESOURCES: &[(&str, &[u8])] = &[("fabric.mod.json", include_bytes!("res/0"))];
pub static MOD: ModDef = ModDef { id: "bench", name: "bench", version: "1.0.0", loader: Loader::Fabric, classes: CLASSES, entrypoints: &[Entrypoint::Initializer("bench/Bench")], mixins: MIXINS, gaps: &[], resources: RESOURCES };
