#![allow(unused, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::mixin::*;

pub use ::calcite_modbench_part8::m9_library_commons_lang3::c8;
pub use ::calcite_modbench_part8::m9_library_commons_lang3::c16;
pub use ::calcite_modbench_part8::m9_library_commons_lang3::c19;
pub use ::calcite_modbench_part8::m9_library_commons_lang3::c61;
pub use ::calcite_modbench_part8::m9_library_commons_lang3::c62;
pub use ::calcite_modbench_part8::m9_library_commons_lang3::c63;
pub use ::calcite_modbench_part8::m9_library_commons_lang3::c64;
pub use ::calcite_modbench_part8::m9_library_commons_lang3::c65;
pub use ::calcite_modbench_part8::m9_library_commons_lang3::c66;
pub use ::calcite_modbench_part8::m9_library_commons_lang3::c68;
pub use ::calcite_modbench_part8::m9_library_commons_lang3::c69;
pub use ::calcite_modbench_part8::m9_library_commons_lang3::c70;
pub use ::calcite_modbench_part8::m9_library_commons_lang3::c332;
pub use ::calcite_modbench_part8::m9_library_commons_lang3::c333;
pub use ::calcite_modbench_part8::m9_library_commons_lang3::c334;
pub use ::calcite_modbench_part8::m9_library_commons_lang3::c335;
pub use ::calcite_modbench_part8::m9_library_commons_lang3::c336;
pub use ::calcite_modbench_part8::m9_library_commons_lang3::c337;
pub use ::calcite_modbench_part8::m9_library_commons_lang3::c338;
pub use ::calcite_modbench_part8::m9_library_commons_lang3::c339;
pub use ::calcite_modbench_part8::m9_library_commons_lang3::c340;
pub use ::calcite_modbench_part8::m9_library_commons_lang3::c341;
pub use ::calcite_modbench_part8::m9_library_commons_lang3::c342;
pub use ::calcite_modbench_part8::m9_library_commons_lang3::c343;
pub use ::calcite_modbench_part8::m9_library_commons_lang3::c344;

pub static CLASSES: &[&ClassInfo] = &[&c8::CLASS, &c16::CLASS, &c19::CLASS, &c61::CLASS, &c62::CLASS, &c63::CLASS, &c64::CLASS, &c65::CLASS, &c66::CLASS, &c68::CLASS, &c69::CLASS, &c70::CLASS, &c332::CLASS, &c333::CLASS, &c334::CLASS, &c335::CLASS, &c336::CLASS, &c337::CLASS, &c338::CLASS, &c339::CLASS, &c340::CLASS, &c341::CLASS, &c342::CLASS, &c343::CLASS, &c344::CLASS];
pub static MIXINS: &[MixinDef] = &[];
pub static RESOURCES: &[(&str, &[u8])] = &[];
pub static MOD: ModDef = ModDef { id: "library:commons-lang3", name: "commons-lang3", version: "3.20.0", loader: Loader::Fabric, classes: CLASSES, entrypoints: &[], mixins: MIXINS, gaps: &["no bridge for java/lang/Character.codePointCount(Ljava/lang/CharSequence;II)I"], resources: RESOURCES };
