//! Reading mixin classes: what they target, their injectors, accessors, shadows and overwrites.

use std::collections::{HashMap, HashSet};

use calcite_modkit::{InjectorKind, Point};

use crate::classfile::{Annotation, AnnotationValue, ClassFile};
use crate::model::Batch;

pub const MIXIN: &str = "Lorg/spongepowered/asm/mixin/Mixin;";
pub const SHADOW: &str = "Lorg/spongepowered/asm/mixin/Shadow;";
pub const OVERWRITE: &str = "Lorg/spongepowered/asm/mixin/Overwrite;";
pub const ACCESSOR: &str = "Lorg/spongepowered/asm/mixin/gen/Accessor;";
pub const INVOKER: &str = "Lorg/spongepowered/asm/mixin/gen/Invoker;";

const INJECTORS: &[(&str, InjectorKind)] = &[
    ("Lorg/spongepowered/asm/mixin/injection/Inject;", InjectorKind::Inject),
    ("Lorg/spongepowered/asm/mixin/injection/Redirect;", InjectorKind::Redirect),
    ("Lorg/spongepowered/asm/mixin/injection/ModifyArg;", InjectorKind::ModifyArg),
    ("Lorg/spongepowered/asm/mixin/injection/ModifyArgs;", InjectorKind::ModifyArgs),
    ("Lorg/spongepowered/asm/mixin/injection/ModifyVariable;", InjectorKind::ModifyVariable),
    ("Lorg/spongepowered/asm/mixin/injection/ModifyConstant;", InjectorKind::ModifyConstant),
    ("Lcom/llamalad7/mixinextras/injector/ModifyReturnValue;", InjectorKind::ModifyReturnValue),
    ("Lcom/llamalad7/mixinextras/injector/ModifyExpressionValue;", InjectorKind::ModifyExpressionValue),
    ("Lcom/llamalad7/mixinextras/injector/wrapoperation/WrapOperation;", InjectorKind::WrapOperation),
    ("Lcom/llamalad7/mixinextras/injector/v2/WrapWithCondition;", InjectorKind::WrapWithCondition),
    ("Lcom/llamalad7/mixinextras/injector/WrapWithCondition;", InjectorKind::WrapWithCondition),
    ("Lcom/llamalad7/mixinextras/injector/wrapmethod/WrapMethod;", InjectorKind::WrapMethod),
];

#[derive(Clone, Debug)]
pub struct AtSpec {
    pub point: Point,
    pub raw: String,
    pub target: String,
    pub ordinal: i32,
    pub shift: i8,
}

#[derive(Clone, Debug)]
pub struct InjectorSpec {
    pub kind: InjectorKind,
    pub methods: Vec<String>,
    pub at: AtSpec,
    pub cancellable: bool,
    pub index: i32,
    /// Index of the handler among the mixin class's methods.
    pub handler: usize,
    pub constant: Option<AnnotationValue>,
}

#[derive(Clone, Debug)]
pub enum AccessorSpec {
    Get(String),
    Set(String),
    Invoke(String),
}

pub struct MixinClass {
    pub name: String,
    pub mod_index: usize,
    pub targets: Vec<String>,
    pub priority: i32,
    pub injectors: Vec<InjectorSpec>,
    pub accessors: Vec<(String, String, AccessorSpec)>,
    pub shadows: HashSet<String>,
    pub overwrites: Vec<usize>,
}

impl MixinClass {
    /// Whether the mixin's targets are classes of converted mods, so it is woven in at translation.
    pub fn woven(&self, batch: &Batch) -> bool {
        self.targets.iter().all(|target| batch.class(target).is_some())
    }

    /// Whether a member the mixin's code refers to is a `@Shadow` of the target rather than the mixin's own.
    pub fn is_shadow(&self, name: &str) -> bool {
        self.shadows.contains(name)
    }
}

fn point(value: &str) -> Point {
    match value {
        "HEAD" => Point::Head,
        "RETURN" => Point::Return,
        "TAIL" => Point::Tail,
        "INVOKE" | "INVOKE_ASSIGN" | "INVOKE_STRING" | "MIXINEXTRAS:EXPRESSION" => Point::Invoke,
        "FIELD" => Point::Field,
        "CONSTANT" => Point::Constant,
        "NEW" => Point::New,
        "LOAD" => Point::Load,
        "STORE" => Point::Store,
        _ => Point::JumpOrOther,
    }
}

fn at_spec(annotation: Option<&AnnotationValue>) -> AtSpec {
    let at = annotation.and_then(|value| value.items().into_iter().next().cloned());
    let Some(AnnotationValue::Annotation(at)) = at else {
        return AtSpec { point: Point::Head, raw: "HEAD".to_owned(), target: String::new(), ordinal: -1, shift: 0 };
    };
    let raw = at.get("value").and_then(AnnotationValue::as_str).unwrap_or("HEAD").to_owned();
    let mut target = at.get("target").and_then(AnnotationValue::as_str).unwrap_or_default().to_owned();
    if raw == "INVOKE_ASSIGN" {
        // INVOKE_ASSIGN injects after the call, like INVOKE shifted AFTER.
    }
    target = target.replace('.', "/").replace("/<init>", ".<init>");
    let shift = match at.get("shift") {
        Some(AnnotationValue::Enum(_, name)) if name == "AFTER" => 1,
        Some(AnnotationValue::Enum(_, name)) if name == "BEFORE" => -1,
        _ if raw == "INVOKE_ASSIGN" => 1,
        _ => 0,
    };
    AtSpec { point: point(&raw), raw, target, ordinal: at.get("ordinal").and_then(AnnotationValue::as_int).unwrap_or(-1), shift }
}

fn strings(value: Option<&AnnotationValue>) -> Vec<String> {
    value.map(|value| value.items().into_iter().filter_map(|item| item.as_str().map(str::to_owned)).collect()).unwrap_or_default()
}

fn targets_of(annotation: &Annotation) -> Vec<String> {
    let mut targets: Vec<String> = Vec::new();
    if let Some(value) = annotation.get("value") {
        for item in value.items() {
            if let AnnotationValue::Class(descriptor) = item {
                targets.push(calcite_modkit::descriptor::class_of(descriptor).to_owned());
            }
        }
    }
    targets.extend(strings(annotation.get("targets")).into_iter().map(|target| target.replace('.', "/")));
    targets
}

/// Accessor names follow `getFoo`/`setFoo`/`isFoo` and invoker names `callFoo`/`invokeFoo` when no value is given,
/// as Mixin infers them: a mod's own prefix (`modid$getFoo`) may come first, and a name starting with two capitals (a
/// constant's, `setRECIPE_PROPERTY_SETS`) keeps its case.
fn accessor_name(prefixes: &[&str], method: &str) -> String {
    let unprefixed = match method.split_once('$') {
        Some((namespace, rest)) if !namespace.is_empty() && namespace.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_') => rest,
        _ => method,
    };
    for prefix in prefixes {
        if let Some(rest) = unprefixed.strip_prefix(prefix)
            && let Some(first) = rest.chars().next()
            && first.is_uppercase()
        {
            // As `Introspector.decapitalize`: two leading capitals (a constant, an acronym) keep the case.
            if rest.chars().nth(1).is_some_and(char::is_uppercase) {
                return rest.to_owned();
            }
            return first.to_lowercase().chain(rest.chars().skip(1)).collect();
        }
    }
    method.to_owned()
}

pub fn read(class: &ClassFile, mod_index: usize) -> Option<MixinClass> {
    let annotation = class.annotation(MIXIN)?;
    let mut mixin = MixinClass {
        name: class.name.clone(),
        mod_index,
        targets: targets_of(annotation),
        priority: annotation.get("priority").and_then(AnnotationValue::as_int).unwrap_or(1000),
        injectors: Vec::new(),
        accessors: Vec::new(),
        shadows: HashSet::new(),
        overwrites: Vec::new(),
    };
    for field in &class.fields {
        if field.annotation(SHADOW).is_some() {
            mixin.shadows.insert(field.name.clone());
        }
    }
    for (index, method) in class.methods.iter().enumerate() {
        if method.annotation(SHADOW).is_some() {
            mixin.shadows.insert(method.name.clone());
        }
        if method.annotation(OVERWRITE).is_some() {
            mixin.overwrites.push(index);
        }
        if let Some(accessor) = method.annotation(ACCESSOR) {
            let field = accessor.get("value").and_then(AnnotationValue::as_str).map_or_else(|| accessor_name(&["get", "is", "set"], &method.name), str::to_owned);
            let spec = if method.descriptor.ends_with(")V") { AccessorSpec::Set(field) } else { AccessorSpec::Get(field) };
            mixin.accessors.push((method.name.clone(), method.descriptor.clone(), spec));
        }
        if let Some(invoker) = method.annotation(INVOKER) {
            let target = invoker.get("value").and_then(AnnotationValue::as_str).map_or_else(|| accessor_name(&["call", "invoke"], &method.name), str::to_owned);
            mixin.accessors.push((method.name.clone(), method.descriptor.clone(), AccessorSpec::Invoke(target)));
        }
        for (descriptor, kind) in INJECTORS {
            let Some(annotation) = method.annotation(descriptor) else {
                continue;
            };
            let at = match kind {
                InjectorKind::ModifyConstant => AtSpec { point: Point::Constant, raw: "CONSTANT".to_owned(), target: String::new(), ordinal: -1, shift: 0 },
                InjectorKind::WrapMethod => AtSpec { point: Point::Head, raw: "HEAD".to_owned(), target: String::new(), ordinal: -1, shift: 0 },
                _ => at_spec(annotation.get("at")),
            };
            let index = match kind {
                InjectorKind::ModifyArg => annotation.get("index").and_then(AnnotationValue::as_int).unwrap_or(-1),
                InjectorKind::ModifyVariable => annotation.get("index").and_then(AnnotationValue::as_int).unwrap_or(-1),
                _ => -1,
            };
            mixin.injectors.push(InjectorSpec {
                kind: *kind,
                methods: strings(annotation.get("method")),
                at,
                cancellable: annotation.get("cancellable").and_then(AnnotationValue::as_bool).unwrap_or(false),
                index,
                handler: index_of(class, method),
                constant: annotation.get("constant").cloned(),
            });
        }
    }
    let _ = index_of;
    Some(mixin)
}

fn index_of(class: &ClassFile, method: &crate::classfile::Member) -> usize {
    class.methods.iter().position(|candidate| std::ptr::eq(candidate, method)).unwrap_or(0)
}

/// Whether an injector's method selector picks a method of the target.
pub fn selects(selector: &str, name: &str, descriptor: &str) -> bool {
    let selector = selector.trim();
    let selector = match selector.find(';') {
        Some(at) if selector.starts_with('L') && selector[..at].contains('/') => &selector[at + 1..],
        _ => selector,
    };
    if selector == "*" {
        return !name.starts_with('<');
    }
    if let Some(at) = selector.find('(') {
        return &selector[..at] == name && &selector[at..] == descriptor;
    }
    if let Some(prefix) = selector.strip_suffix('*') {
        return name == prefix || name.starts_with(prefix) && !name.starts_with('<');
    }
    selector == name
}

/// Mixins by the converted class they are woven into.
pub fn weave_plan(mixins: &[MixinClass], batch: &Batch) -> HashMap<String, Vec<usize>> {
    let mut plan: HashMap<String, Vec<usize>> = HashMap::new();
    for (index, mixin) in mixins.iter().enumerate() {
        if mixin.woven(batch) {
            for target in &mixin.targets {
                plan.entry(target.clone()).or_default().push(index);
            }
        }
    }
    for list in plan.values_mut() {
        list.sort_by_key(|index| mixins[*index].priority);
    }
    plan
}

#[cfg(test)]
mod accessor_name_tests {
    use super::accessor_name;

    #[test]
    fn names_are_inferred_as_mixin_does() {
        assert_eq!(accessor_name(&["get", "is", "set"], "getMaxDamage"), "maxDamage");
        assert_eq!(accessor_name(&["get", "is", "set"], "isOpen"), "open");
        assert_eq!(accessor_name(&["get", "is", "set"], "fdrf$setRECIPE_PROPERTY_SETS"), "RECIPE_PROPERTY_SETS");
        assert_eq!(accessor_name(&["get", "is", "set"], "mymod$getX"), "x");
        assert_eq!(accessor_name(&["call", "invoke"], "invokeTick"), "tick");
        assert_eq!(accessor_name(&["get", "is", "set"], "settings"), "settings");
    }
}
