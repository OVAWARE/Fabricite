#![allow(unused, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::mixin::*;

pub use ::calcite_modbench_part3::m2_library_failureaccess::c0;
pub use ::calcite_modbench_part3::m2_library_failureaccess::c1;

pub static CLASSES: &[&ClassInfo] = &[&c0::CLASS, &c1::CLASS];
pub static MIXINS: &[MixinDef] = &[];
pub static RESOURCES: &[(&str, &[u8])] = &[];
pub static MOD: ModDef = ModDef { id: "library:failureaccess", name: "failureaccess", version: "1.0.3", loader: Loader::Fabric, classes: CLASSES, entrypoints: &[], mixins: MIXINS, gaps: &[], resources: RESOURCES };
