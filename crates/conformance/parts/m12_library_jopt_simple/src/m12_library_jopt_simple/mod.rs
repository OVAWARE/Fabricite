#![allow(unused, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::mixin::*;


pub static CLASSES: &[&ClassInfo] = &[];
pub static MIXINS: &[MixinDef] = &[];
pub static RESOURCES: &[(&str, &[u8])] = &[];
pub static MOD: ModDef = ModDef { id: "library:jopt-simple", name: "jopt-simple", version: "5.0.4", loader: Loader::Fabric, classes: CLASSES, entrypoints: &[], mixins: MIXINS, gaps: &[], resources: RESOURCES };
