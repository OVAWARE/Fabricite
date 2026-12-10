//! What calcite-modport generates for each converted mod: its classes, their methods as Rust functions, and how it starts.

use crate::rt::Rt;
use crate::value::Value;

pub type JResult<T> = Result<T, crate::rt::Thrown>;

/// A converted Java method. Arguments arrive in Java order, with the receiver first for instance methods.
pub type MethodFn = fn(&mut Rt<'_>, &[Value]) -> JResult<Value>;

pub struct MethodInfo {
    pub name: &'static str,
    pub descriptor: &'static str,
    pub is_static: bool,
    /// `None` for abstract and native methods, and for methods the converter could not translate.
    pub code: Option<MethodFn>,
    /// The event class of a NeoForge or Forge `@SubscribeEvent` method.
    pub subscribes: Option<&'static str>,
    /// Reflection data.
    pub meta: Meta,
    /// For an element of an annotation interface: its default value.
    pub default: Option<AnnotationValue>,
}

/// What reflection needs about a class member: access flags, generic signature, run-time annotations.
#[derive(Clone, Copy)]
pub struct Meta {
    pub access: u16,
    pub signature: Option<&'static str>,
    pub annotations: &'static [Annotation],
}

impl Meta {
    pub const NONE: Meta = Meta { access: 0x0001, signature: None, annotations: &[] };
}

/// A run-time annotation with the values written on it (defaults come from the annotation interface).
pub struct Annotation {
    pub descriptor: &'static str,
    pub values: &'static [(&'static str, AnnotationValue)],
}

pub enum AnnotationValue {
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    Bool(bool),
    Char(u16),
    Str(&'static str),
    Enum(&'static str, &'static str),
    Class(&'static str),
    Annotation(&'static Annotation),
    Array(&'static [AnnotationValue]),
}

pub enum Constant {
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    Str(&'static str),
}

pub struct FieldInfo {
    pub name: &'static str,
    pub descriptor: &'static str,
    pub is_static: bool,
    pub constant: Option<Constant>,
    pub meta: Meta,
}

pub struct ClassInfo {
    pub name: &'static str,
    pub super_name: &'static str,
    pub interfaces: &'static [&'static str],
    pub is_interface: bool,
    pub methods: &'static [MethodInfo],
    pub fields: &'static [FieldInfo],
    /// Descriptors of the class's runtime-visible annotations, such as `Lnet/neoforged/fml/common/Mod;`.
    pub annotations: &'static [&'static str],
    /// Access flags, generic signature and run-time annotations with their values.
    pub meta: Meta,
    /// A record's components: name, descriptor, generic signature.
    pub record: &'static [(&'static str, &'static str, Option<&'static str>)],
}

impl ClassInfo {
    pub fn method(&self, name: &str, descriptor: &str) -> Option<&'static MethodInfo> {
        self.methods.iter().find(|method| method.name == name && method.descriptor == descriptor)
    }

    pub fn simple_name(&self) -> &'static str {
        let tail = self.name.rsplit('/').next().unwrap_or(self.name);
        tail.rsplit('$').next().unwrap_or(tail)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loader {
    Fabric,
    Quilt,
    NeoForge,
    Forge,
}

/// How a mod starts.
pub enum Entrypoint {
    /// Fabric or Quilt: construct the class and call `onInitialize` (or Quilt's `onInitialize(ModContainer)`).
    Initializer(&'static str),
    /// NeoForge or Forge: construct the `@Mod` class, whose constructor registers everything.
    ModClass(&'static str),
    /// A class whose static `@SubscribeEvent` methods join the game event bus on their own.
    Subscriber(&'static str),
    /// A program whose `static main(String[])` runs only when asked for (`Rt::run_main`), not at start.
    Main(&'static str),
}

pub struct ModDef {
    pub id: &'static str,
    pub name: &'static str,
    pub version: &'static str,
    pub loader: Loader,
    pub classes: &'static [&'static ClassInfo],
    pub entrypoints: &'static [Entrypoint],
    /// Mixins aimed at Minecraft's own classes; mixins aimed at other converted mods are already woven into them.
    pub mixins: &'static [crate::mixin::MixinDef],
    /// Things the converter could not translate, as written in the mod's report.
    pub gaps: &'static [&'static str],
    /// Files from the mod's jar other than classes, by path: data packs, translations, defaults it reads.
    pub resources: &'static [(&'static str, &'static [u8])],
}

impl ModDef {
    pub fn resource(&self, path: &str) -> Option<&'static [u8]> {
        self.resources.iter().find(|(name, _)| *name == path).map(|(_, bytes)| *bytes)
    }
}
