//! Runtime for Java mods that calcite-modport converted to Rust.
//!
//! Converted code keeps Java's semantics: objects are shared and mutable, exceptions unwind as `Err(Thrown)`, integer
//! arithmetic wraps, and strings, boxes, collections and lambdas behave as the JDK's do. Calls a mod makes to Minecraft,
//! Fabric API, NeoForge, Brigadier or a logger go through [`mc`], which answers them with what Calcite's [`Host`] can do.

pub mod bignum;
pub mod bits;
pub mod boss;
pub mod class;
pub mod codecs;
pub mod conditions;
pub mod descriptor;
pub mod events;
pub mod executor;
pub mod handles;
pub mod host;
pub mod inherit;
pub mod io;
pub mod reflect;
pub mod regex;
pub mod reload;
pub mod sim;
pub mod jdk;
pub mod jdk_classes;
pub mod jdk_methods;
pub mod mc;
pub mod mixin;
pub mod mth;
pub mod buffers;
pub mod bytes;
pub mod cache;
pub mod linker;
pub mod nbt;
pub mod numfmt;
pub mod order;
pub mod rt;
pub mod sites;
pub mod streams;
pub mod text;
pub mod time;
pub mod value;

pub use class::{Annotation, AnnotationValue, ClassInfo, Constant, Entrypoint, FieldInfo, JResult, Loader, Meta, MethodFn, MethodInfo, ModDef};
pub use events::{GameEvent, fire, run_command, start};
pub use host::{Host, LogLevel, Sender, Text};
pub use mixin::{Accessor, At, Injector, InjectorKind, MixinDef, Point};
pub use rt::{Call, ModState, Rt, Thrown};
pub use value::{Array, Kind, Obj, Ref, Target, Value};
