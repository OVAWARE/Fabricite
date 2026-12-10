#![allow(unused, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::mixin::*;

pub mod c0;
pub mod c1;
pub mod c7;
pub mod c9;
pub mod c11;
pub mod c12;
pub mod c15;
pub mod c17;
pub mod c18;
pub mod c20;
pub mod c21;

pub static CLASSES: &[&ClassInfo] = &[&c0::CLASS, &c1::CLASS, &c7::CLASS, &c9::CLASS, &c11::CLASS, &c12::CLASS, &c15::CLASS, &c17::CLASS, &c18::CLASS, &c20::CLASS, &c21::CLASS];
pub static MIXINS: &[MixinDef] = &[];
pub static RESOURCES: &[(&str, &[u8])] = &[];
pub static MOD: ModDef = ModDef { id: "library:brigadier", name: "brigadier", version: "1.3.11", loader: Loader::Fabric, classes: CLASSES, entrypoints: &[], mixins: MIXINS, gaps: &[], resources: RESOURCES };
