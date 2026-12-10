#![allow(unused, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::mixin::*;

pub mod c0;
pub mod c1;
pub mod c2;
pub mod c4;
pub mod c5;
pub mod c6;
pub mod c7;
pub mod c8;
pub mod c9;
pub mod c10;
pub mod c12;
pub mod c13;
pub mod c14;
pub mod c16;
pub mod c17;
pub mod c19;
pub mod c20;
pub mod c22;
pub mod c23;
pub mod c24;
pub mod c25;
pub mod c26;
pub mod c27;
pub mod c28;
pub mod c29;
pub mod c30;
pub mod c31;

pub static CLASSES: &[&ClassInfo] = &[&c0::CLASS, &c1::CLASS, &c2::CLASS, &c4::CLASS, &c5::CLASS, &c6::CLASS, &c7::CLASS, &c8::CLASS, &c9::CLASS, &c10::CLASS, &c12::CLASS, &c13::CLASS, &c14::CLASS, &c16::CLASS, &c17::CLASS, &c19::CLASS, &c20::CLASS, &c22::CLASS, &c23::CLASS, &c24::CLASS, &c25::CLASS, &c26::CLASS, &c27::CLASS, &c28::CLASS, &c29::CLASS, &c30::CLASS, &c31::CLASS];
pub static MIXINS: &[MixinDef] = &[];
pub static RESOURCES: &[(&str, &[u8])] = &[("fabric.mod.json", include_bytes!("res/0"))];
pub static MOD: ModDef = ModDef { id: "io_leangen_geantyref_geantyref", name: "geantyref", version: "1.3.11", loader: Loader::Fabric, classes: CLASSES, entrypoints: &[], mixins: MIXINS, gaps: &["no bridge for java/lang/annotation/Annotation.annotationType()Ljava/lang/Class;"], resources: RESOURCES };
