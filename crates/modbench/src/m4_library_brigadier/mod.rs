#![allow(unused, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::mixin::*;

pub use ::calcite_modbench_part5::m4_library_brigadier::c0;
pub use ::calcite_modbench_part5::m4_library_brigadier::c1;
pub use ::calcite_modbench_part5::m4_library_brigadier::c7;
pub use ::calcite_modbench_part5::m4_library_brigadier::c9;
pub use ::calcite_modbench_part5::m4_library_brigadier::c11;
pub use ::calcite_modbench_part5::m4_library_brigadier::c12;
pub use ::calcite_modbench_part5::m4_library_brigadier::c15;
pub use ::calcite_modbench_part5::m4_library_brigadier::c17;
pub use ::calcite_modbench_part5::m4_library_brigadier::c18;
pub use ::calcite_modbench_part5::m4_library_brigadier::c20;
pub use ::calcite_modbench_part5::m4_library_brigadier::c21;

pub static CLASSES: &[&ClassInfo] = &[&c0::CLASS, &c1::CLASS, &c7::CLASS, &c9::CLASS, &c11::CLASS, &c12::CLASS, &c15::CLASS, &c17::CLASS, &c18::CLASS, &c20::CLASS, &c21::CLASS];
pub static MIXINS: &[MixinDef] = &[];
pub static RESOURCES: &[(&str, &[u8])] = &[];
pub static MOD: ModDef = ModDef { id: "library:brigadier", name: "brigadier", version: "1.3.11", loader: Loader::Fabric, classes: CLASSES, entrypoints: &[], mixins: MIXINS, gaps: &[], resources: RESOURCES };
