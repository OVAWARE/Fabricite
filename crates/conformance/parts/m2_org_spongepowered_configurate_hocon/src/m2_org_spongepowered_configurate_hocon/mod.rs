#![allow(unused, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::mixin::*;

pub mod c0;
pub mod c1;
pub mod c2;

pub static CLASSES: &[&ClassInfo] = &[&c0::CLASS, &c1::CLASS, &c2::CLASS];
pub static MIXINS: &[MixinDef] = &[];
pub static RESOURCES: &[(&str, &[u8])] = &[("fabric.mod.json", include_bytes!("res/0"))];
pub static MOD: ModDef = ModDef { id: "org_spongepowered_configurate-hocon", name: "configurate-hocon", version: "4.1.2", loader: Loader::Fabric, classes: CLASSES, entrypoints: &[], mixins: MIXINS, gaps: &["no bridge for java/lang/Object.comment(Ljava/lang/String;)Lorg/spongepowered/configurate/CommentedConfigurationNodeIntermediary;", "no bridge for java/lang/Object.node([Ljava/lang/Object;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", "no bridge for java/lang/Object.raw(Ljava/lang/Object;)Lorg/spongepowered/configurate/ScopedConfigurationNode;"], resources: RESOURCES };
