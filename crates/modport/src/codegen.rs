//! Writing the Rust crate: a module per mod, a file per class, and the tables the runtime reads.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::Path;

use calcite_modkit::{InjectorKind, Loader, Point};

use crate::classfile::{ACC_ABSTRACT, ACC_NATIVE, ClassFile, Constant, Member};
use crate::emit::{Method, Rewrite, Stats, Woven, rust_string};
use crate::mixins::{self, AccessorSpec, MixinClass, selects};
use crate::model::{Batch, Entry};

const PRELUDE: &str = "#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]\nuse calcite_modkit::class::*;\nuse calcite_modkit::rt::{Call, Rt, Thrown};\nuse calcite_modkit::value::*;\n\n";

#[derive(Default)]
pub struct Options {
    /// Convert every method, not only those reachable from the mods' entrypoints.
    pub keep_all: bool,
}

pub struct Output {
    pub stats: Vec<Stats>,
    pub files: BTreeMap<String, String>,
    /// Resource files the generated code includes with `include_bytes!`.
    pub resources: BTreeMap<String, Vec<u8>>,
    pub problems: Vec<Vec<String>>,
}

struct Context<'a> {
    batch: &'a Batch,
    mixins: Vec<MixinClass>,
    mixin_index: HashMap<String, usize>,
    plan: HashMap<String, Vec<usize>>,
    woven_classes: HashSet<String>,
    mixin_fields: HashMap<String, Vec<String>>,
    reach: Option<crate::reach::Reach>,
}

fn method_info(name: &str, descriptor: &str, is_static: bool, code: Option<String>, subscribes: Option<String>, member: Option<&Member>) -> String {
    format!(
        "MethodInfo {{ name: {}, descriptor: {}, is_static: {is_static}, code: {}, subscribes: {}, meta: {}, default: {} }}",
        rust_string(name),
        rust_string(descriptor),
        code.map_or_else(|| "None".to_owned(), |path| format!("Some({path} as MethodFn)")),
        subscribes.map_or_else(|| "None".to_owned(), |event| format!("Some({})", rust_string(&event))),
        member.map_or_else(|| "Meta::NONE".to_owned(), |member| meta_code(member.access, member.signature.as_deref(), &member.annotations)),
        member.and_then(|member| member.annotation_default.as_ref()).map_or_else(|| "None".to_owned(), |value| format!("Some({})", annotation_value_code(value)))
    )
}

fn field_info(field: &Member) -> String {
    format!(
        "FieldInfo {{ name: {}, descriptor: {}, is_static: {}, constant: {}, meta: {} }}",
        rust_string(&field.name),
        rust_string(&field.descriptor),
        field.is_static(),
        field.constant.as_ref().map_or_else(|| "None".to_owned(), constant_code),
        meta_code(field.access, field.signature.as_deref(), &field.annotations)
    )
}

/// Reflection data: access flags, signature and run-time annotations.
fn meta_code(access: u16, signature: Option<&str>, annotations: &[crate::classfile::Annotation]) -> String {
    let visible: Vec<String> = annotations.iter().filter(|annotation| annotation.visible).map(annotation_code).collect();
    if signature.is_none() && visible.is_empty() {
        return format!("Meta {{ access: {access:#x}, signature: None, annotations: &[] }}");
    }
    format!(
        "Meta {{ access: {access:#x}, signature: {}, annotations: &[{}] }}",
        signature.map_or_else(|| "None".to_owned(), |signature| format!("Some({})", rust_string(signature))),
        visible.join(", ")
    )
}

fn annotation_code(annotation: &crate::classfile::Annotation) -> String {
    let values: Vec<String> = annotation.values.iter().map(|(name, value)| format!("({}, {})", rust_string(name), annotation_value_code(value))).collect();
    format!("Annotation {{ descriptor: {}, values: &[{}] }}", rust_string(&annotation.descriptor), values.join(", "))
}

fn annotation_value_code(value: &crate::classfile::AnnotationValue) -> String {
    use crate::classfile::AnnotationValue as V;
    match value {
        V::Int(value) => format!("AnnotationValue::Int({value})"),
        V::Long(value) => format!("AnnotationValue::Long({value})"),
        V::Float(value) => format!("AnnotationValue::Float(f32::from_bits({:#x}))", value.to_bits()),
        V::Double(value) => format!("AnnotationValue::Double(f64::from_bits({:#x}))", value.to_bits()),
        V::Bool(value) => format!("AnnotationValue::Bool({value})"),
        V::Char(value) => format!("AnnotationValue::Char({value})"),
        V::Str(text) => format!("AnnotationValue::Str({})", rust_string(text)),
        V::Enum(class, name) => format!("AnnotationValue::Enum({}, {})", rust_string(class), rust_string(name)),
        V::Class(class) => format!("AnnotationValue::Class({})", rust_string(class)),
        V::Annotation(annotation) => format!("AnnotationValue::Annotation(&{})", annotation_code(annotation)),
        V::Array(items) => format!("AnnotationValue::Array(&[{}])", items.iter().map(annotation_value_code).collect::<Vec<_>>().join(", ")),
    }
}

fn constant_code(constant: &Constant) -> String {
    match constant {
        Constant::Int(value) => format!("Some(Constant::Int({value}))"),
        Constant::Long(value) => format!("Some(Constant::Long({value}))"),
        Constant::Float(value) => format!("Some(Constant::Float(f32::from_bits({:#x})))", value.to_bits()),
        Constant::Double(value) => format!("Some(Constant::Double(f64::from_bits({:#x})))", value.to_bits()),
        Constant::Str(text) => format!("Some(Constant::Str({}))", rust_string(text)),
        _ => "None".to_owned(),
    }
}

const SUBSCRIBE: &[&str] = &["Lnet/neoforged/bus/api/SubscribeEvent;", "Lnet/minecraftforge/eventbus/api/SubscribeEvent;", "Lnet/minecraftforge/eventbus/api/listener/SubscribeEvent;"];

fn point_code(point: Point) -> &'static str {
    match point {
        Point::Head => "Point::Head",
        Point::Return => "Point::Return",
        Point::Tail => "Point::Tail",
        Point::Invoke => "Point::Invoke",
        Point::Field => "Point::Field",
        Point::Constant => "Point::Constant",
        Point::New => "Point::New",
        Point::Load => "Point::Load",
        Point::Store => "Point::Store",
        Point::JumpOrOther => "Point::JumpOrOther",
    }
}

fn kind_code(kind: InjectorKind) -> String {
    format!("InjectorKind::{kind:?}")
}

pub fn generate(batch: &Batch, options: &Options) -> Output {
    let mut mixins = Vec::new();
    let mut client_skipped = vec![0usize; batch.mods.len()];
    for (mod_index, jar) in batch.mods.iter().enumerate() {
        for class in &jar.classes {
            if jar.client_mixins.contains(&class.name) && !jar.mixins.contains(&class.name) {
                client_skipped[mod_index] += 1;
                continue;
            }
            if let Some(mixin) = mixins::read(class, mod_index) {
                mixins.push(mixin);
            }
        }
    }
    let mixin_index: HashMap<String, usize> = mixins.iter().enumerate().map(|(index, mixin)| (mixin.name.clone(), index)).collect();
    let plan = mixins::weave_plan(&mixins, batch);
    let woven_classes: HashSet<String> = plan.keys().cloned().collect();
    let mut mixin_fields: HashMap<String, Vec<String>> = HashMap::new();
    for mixin in &mixins {
        if let Some(class) = batch.class(&mixin.name) {
            for target in &mixin.targets {
                mixin_fields.entry(target.clone()).or_default().extend(class.fields.iter().map(|field| field.name.clone()));
                mixin_fields.entry(mixin.name.clone()).or_default().extend(class.fields.iter().map(|field| field.name.clone()));
            }
        }
    }
    let mixin_names: HashSet<String> = mixins.iter().map(|mixin| mixin.name.clone()).collect();
    let reach = (!options.keep_all).then(|| crate::reach::reach(batch, &mixin_names));
    let cx = Context { batch, mixins, mixin_index, plan, woven_classes, mixin_fields, reach };
    let mut files = BTreeMap::new();
    let mut resources = BTreeMap::new();
    let mut all_stats = Vec::new();
    let mut problems = Vec::new();
    let mut lib = String::from("//! Mods converted from Java by calcite-modport. Generated: do not edit.\n#![allow(clippy::all, unused)]\n\n");
    let mut list = String::from("pub fn all() -> Vec<&'static calcite_modkit::ModDef> {\n    vec![\n");
    for (mod_index, jar) in batch.mods.iter().enumerate() {
        let module = batch.module(mod_index);
        let mut stats = Stats { client_mixins_skipped: client_skipped[mod_index], ..Stats::default() };
        let mut applied: HashMap<String, usize> = HashMap::new();
        let mut module_text = String::from("#![allow(unused, clippy::all)]\nuse calcite_modkit::class::*;\nuse calcite_modkit::mixin::*;\n\n");
        let mut class_paths = Vec::new();
        let mut mixin_defs = Vec::new();
        for (class_index, class) in jar.classes.iter().enumerate() {
            if jar.client_mixins.contains(&class.name) && !jar.mixins.contains(&class.name) {
                continue;
            }
            if cx.reach.as_ref().is_some_and(|reach| !reach.keeps(&class.name)) {
                stats.unreachable += class.methods.len();
                continue;
            }
            let source = cx.class_file(class, class_index, &mut stats, &mut applied);
            files.insert(format!("src/{module}/c{class_index}.rs"), source);
            let _ = writeln!(module_text, "pub mod c{class_index};");
            let mixin = cx.mixin_index.get(&class.name).map(|index| &cx.mixins[*index]);
            match mixin {
                Some(mixin) if mixin.woven(batch) => {}
                Some(mixin) => {
                    class_paths.push(format!("&c{class_index}::CLASS"));
                    mixin_defs.push(cx.mixin_def(mixin, class, class_index, &mut stats));
                }
                None => class_paths.push(format!("&c{class_index}::CLASS")),
            }
        }
        // Injectors woven into converted classes that found nothing to inject into.
        for mixin in cx.mixins.iter().filter(|mixin| mixin.mod_index == mod_index) {
            stats.mixins += 1;
            stats.injectors += mixin.injectors.len();
            stats.accessors += mixin.accessors.len();
            if mixin.woven(batch) {
                let class = batch.class(&mixin.name).expect("mixins are classes of the batch");
                for injector in &mixin.injectors {
                    stats.injectors_woven += 1;
                    let label = format!("{}.{}", mixin.name, class.methods[injector.handler].name);
                    if applied.get(&label).copied().unwrap_or(0) > 0 {
                        stats.injectors_applied += 1;
                    } else {
                        stats.not_applied.push(format!("{label} ({:?} at {} {})", injector.kind, injector.at.raw, injector.at.target));
                    }
                }
            }
        }
        let entrypoints: Vec<String> = jar
            .entrypoints
            .iter()
            .filter(|entry| match entry {
                Entry::Initializer(class) | Entry::ModClass(class) | Entry::Subscriber(class) | Entry::Main(class) => batch.class(class).is_some(),
            })
            .map(|entry| match entry {
                Entry::Initializer(class) => format!("Entrypoint::Initializer({})", rust_string(class)),
                Entry::ModClass(class) => format!("Entrypoint::ModClass({})", rust_string(class)),
                Entry::Subscriber(class) => format!("Entrypoint::Subscriber({})", rust_string(class)),
                Entry::Main(class) => format!("Entrypoint::Main({})", rust_string(class)),
            })
            .collect();
        let mut gaps: Vec<String> = stats.failed.clone();
        gaps.extend(stats.unbridged.keys().take(200).map(|call| format!("no bridge for {call}")));
        gaps.extend(stats.unbound.keys().map(|site| format!("no Calcite site for mixin target {site}")));
        let loader = match jar.loader {
            Loader::Fabric => "Loader::Fabric",
            Loader::Quilt => "Loader::Quilt",
            Loader::NeoForge => "Loader::NeoForge",
            Loader::Forge => "Loader::Forge",
        };
        let _ = writeln!(module_text, "\npub static CLASSES: &[&ClassInfo] = &[{}];", class_paths.join(", "));
        let _ = writeln!(module_text, "pub static MIXINS: &[MixinDef] = &[{}];", mixin_defs.join(",\n"));
        let mut resource_entries = Vec::new();
        for (index, (path, bytes)) in jar.resources.iter().enumerate() {
            resources.insert(format!("src/{module}/res/{index}"), bytes.clone());
            resource_entries.push(format!("({}, include_bytes!(\"res/{index}\"))", rust_string(path)));
        }
        let _ = writeln!(module_text, "pub static RESOURCES: &[(&str, &[u8])] = &[{}];", resource_entries.join(",\n"));
        let _ = writeln!(
            module_text,
            "pub static MOD: ModDef = ModDef {{ id: {}, name: {}, version: {}, loader: {loader}, classes: CLASSES, entrypoints: &[{}], mixins: MIXINS, gaps: &[{}], resources: RESOURCES }};",
            rust_string(&jar.id),
            rust_string(&jar.name),
            rust_string(&jar.version),
            entrypoints.join(", "),
            gaps.iter().map(|gap| rust_string(gap)).collect::<Vec<_>>().join(", ")
        );
        files.insert(format!("src/{module}/mod.rs"), module_text);
        let _ = writeln!(lib, "pub mod {module};");
        let _ = writeln!(list, "        &{module}::MOD,");
        all_stats.push(stats);
        problems.push(jar.problems.clone());
    }
    list.push_str("    ]\n}\n");
    lib.push('\n');
    lib.push_str(&list);
    files.insert("src/lib.rs".to_owned(), lib);
    Output { stats: all_stats, files, resources, problems }
}

/// The body Mixin generates for an accessor or invoker of a mixin woven into `target`.
fn accessor_function(function: &str, target: &str, member: &crate::classfile::Member, spec: &AccessorSpec) -> String {
    let owner = rust_string(target);
    let is_static = member.is_static();
    let body = match spec {
        AccessorSpec::Get(field) => {
            let descriptor = rust_string(calcite_modkit::descriptor::return_type(&member.descriptor));
            if is_static {
                format!("rt.get_static({owner}, {}, {descriptor})", rust_string(field))
            } else {
                format!("rt.get_field({owner}, {}, {descriptor}, &args[0].r())", rust_string(field))
            }
        }
        AccessorSpec::Set(field) => {
            if is_static {
                format!("rt.put_static({owner}, {}, args[0].clone()).map(|()| Value::Void)", rust_string(field))
            } else {
                format!("rt.put_field({owner}, {}, &args[0].r(), args[1].clone()).map(|()| Value::Void)", rust_string(field))
            }
        }
        AccessorSpec::Invoke(method) => {
            let call = if is_static { "Call::Static" } else { "Call::Virtual" };
            format!("rt.invoke({call}, {owner}, {}, {}, args)", rust_string(method), rust_string(&member.descriptor))
        }
    };
    format!("pub fn {function}(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {{ {body} }}\n\n")
}

impl Context<'_> {
    fn rewrite_for<'a>(&'a self, class: &'a ClassFile) -> Option<Rewrite<'a>> {
        let mixin = &self.mixins[*self.mixin_index.get(&class.name)?];
        Some(Rewrite { mixin, mixin_class: class, target: mixin.targets.first().cloned().unwrap_or_default(), merged: mixin.woven(self.batch) })
    }

    /// The injectors from woven mixins aimed at one method of a converted class.
    fn woven_for(&self, class: &ClassFile, name: &str, descriptor: &str) -> Vec<Woven> {
        let Some(list) = self.plan.get(&class.name) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for mixin_index in list {
            let mixin = &self.mixins[*mixin_index];
            let mixin_class = self.batch.class(&mixin.name).expect("mixins are classes of the batch");
            let path = self.batch.class_path(&mixin.name).unwrap_or_default();
            for injector in &mixin.injectors {
                if !injector.methods.iter().any(|selector| selects(selector, name, descriptor)) {
                    continue;
                }
                let handler = &mixin_class.methods[injector.handler];
                out.push(Woven {
                    kind: injector.kind,
                    at: injector.at.clone(),
                    handler_path: format!("{path}::m{}", injector.handler),
                    handler_descriptor: handler.descriptor.clone(),
                    handler_static: handler.is_static(),
                    cancellable: injector.cancellable,
                    index: injector.index,
                    label: format!("{}.{}", mixin.name, handler.name),
                    constant: injector.constant.clone(),
                });
            }
        }
        out
    }

    fn class_file(&self, class: &ClassFile, class_index: usize, stats: &mut Stats, applied: &mut HashMap<String, usize>) -> String {
        let mut text = String::from(PRELUDE);
        let rewrite = self.rewrite_for(class);
        stats.classes += 1;
        let client_class = client_annotated(class);
        let mut methods = Vec::new();
        for (index, member) in class.methods.iter().enumerate() {
            let name = format!("m{index}");
            let reachable = self.reach.as_ref().is_none_or(|reach| reach.reaches(&class.name, index));
            if reachable {
                stats.methods += 1;
            } else {
                stats.unreachable += 1;
            }
            let has_code = reachable && member.code.is_some() && member.access & (ACC_ABSTRACT | ACC_NATIVE) == 0;
            let code = if has_code {
                let woven = self.woven_for(class, &member.name, &member.descriptor);
                let mut method = Method {
                    batch: self.batch,
                    class,
                    member,
                    rewrite: rewrite.as_ref(),
                    woven: &woven,
                    woven_classes: &self.woven_classes,
                    mixin_targets: &self.mixin_fields,
                    stats,
                    applied,
                };
                let translated = if client_class { Err(format!("{}annotated for the client", crate::emit::CLIENT_ONLY)) } else { method.translate(&name) };
                match translated {
                    Ok(code) => {
                        stats.translated += 1;
                        text.push_str(&code);
                        text.push('\n');
                        Some(format!("{name}"))
                    }
                    Err(error) if error.starts_with(crate::emit::CLIENT_ONLY) || client_class => {
                        stats.client_methods += 1;
                        let message = format!("{}.{}{} runs only on a game client ({error})", class.name, member.name, member.descriptor);
                        let _ = writeln!(text, "pub fn {name}(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {{ Err(rt.throwable(\"java/lang/NoClassDefFoundError\", Some({}.to_owned()))) }}\n", rust_string(&message));
                        Some(name.clone())
                    }
                    Err(error) => {
                        stats.failed.push(format!("{}.{}{}: {error}", class.name, member.name, member.descriptor));
                        let message = format!("{}.{}{} could not be converted: {error}", class.name, member.name, member.descriptor);
                        let _ = writeln!(text, "pub fn {name}(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {{ Err(rt.unsupported({})) }}\n", rust_string(&message));
                        Some(name.clone())
                    }
                }
            } else {
                None
            };
            let subscribes = member
                .annotations
                .iter()
                .any(|annotation| SUBSCRIBE.contains(&annotation.descriptor.as_str()))
                .then(|| calcite_modkit::descriptor::parameters(&member.descriptor).last().map(|parameter| calcite_modkit::descriptor::class_of(parameter).to_owned()))
                .flatten();
            methods.push((member.name.clone(), member.descriptor.clone(), member.is_static(), code, subscribes, Some(member)));
        }
        // Members that woven mixins add to this class, and methods they overwrite.
        let mut interfaces = class.interfaces.clone();
        let mut fields: Vec<String> = class.fields.iter().map(field_info).collect();
        if let Some(list) = self.plan.get(&class.name) {
            for mixin_index in list {
                let mixin = &self.mixins[*mixin_index];
                let mixin_class = self.batch.class(&mixin.name).expect("mixins are classes of the batch");
                let path = self.batch.class_path(&mixin.name).unwrap_or_default();
                for interface in &mixin_class.interfaces {
                    if !interfaces.contains(interface) {
                        interfaces.push(interface.clone());
                    }
                }
                for field in &mixin_class.fields {
                    if mixin.is_shadow(&field.name) {
                        continue;
                    }
                    fields.push(field_info(field));
                }
                for (index, member) in mixin_class.methods.iter().enumerate() {
                    // An accessor or invoker becomes what Mixin generates for it: a read or write of the target's
                    // field, or a call of its method, in place of the stub (or abstract method) the mixin declares.
                    if let Some((_, _, spec)) = mixin.accessors.iter().find(|(name, descriptor, _)| *name == member.name && *descriptor == member.descriptor) {
                        let function = format!("accessor_{mixin_index}_{index}");
                        text.push_str(&accessor_function(&function, &class.name, member, spec));
                        match methods.iter_mut().find(|(name, descriptor, ..)| *name == member.name && *descriptor == member.descriptor) {
                            Some(existing) => existing.3 = Some(function),
                            None => methods.push((member.name.clone(), member.descriptor.clone(), member.is_static(), Some(function), None, Some(member))),
                        }
                        continue;
                    }
                    if mixin.is_shadow(&member.name) || member.code.is_none() || member.name == "<init>" || member.name == "<clinit>" {
                        continue;
                    }
                    let code = format!("{path}::m{index}");
                    match methods.iter_mut().find(|(name, descriptor, ..)| *name == member.name && *descriptor == member.descriptor) {
                        Some(existing) if mixin.overwrites.contains(&index) => {
                            existing.3 = Some(code);
                            *applied.entry(format!("{}.{}", mixin.name, member.name)).or_default() += 1;
                        }
                        Some(_) => {}
                        None => methods.push((member.name.clone(), member.descriptor.clone(), member.is_static(), Some(code), None, Some(member))),
                    }
                }
            }
        }
        let annotations: Vec<String> = class.annotations.iter().map(|annotation| rust_string(&annotation.descriptor)).collect();
        let _ = writeln!(
            text,
            "pub static CLASS: ClassInfo = ClassInfo {{\n    name: {},\n    super_name: {},\n    interfaces: &[{}],\n    is_interface: {},\n    methods: &[\n{}\n    ],\n    fields: &[{}],\n    annotations: &[{}],\n    meta: {},\n    record: &[{}],\n}};",
            rust_string(&class.name),
            rust_string(class.super_name.as_deref().unwrap_or("java/lang/Object")),
            interfaces.iter().map(|name| rust_string(name)).collect::<Vec<_>>().join(", "),
            class.is_interface(),
            methods.into_iter().map(|(name, descriptor, is_static, code, subscribes, member)| format!("        {},", method_info(&name, &descriptor, is_static, code, subscribes, member))).collect::<Vec<_>>().join("\n"),
            fields.join(", "),
            annotations.join(", "),
            meta_code(class.access, class.signature.as_deref(), &class.annotations),
            class.record_components.iter().map(|(name, descriptor, signature)| format!("({}, {}, {})", rust_string(name), rust_string(descriptor), signature.as_deref().map_or_else(|| "None".to_owned(), |signature| format!("Some({})", rust_string(signature))))).collect::<Vec<_>>().join(", ")
        );
        let _ = class_index;
        text
    }

    fn mixin_def(&self, mixin: &MixinClass, class: &ClassFile, class_index: usize, stats: &mut Stats) -> String {
        let mut injectors = Vec::new();
        for injector in &mixin.injectors {
            stats.injectors_vanilla += 1;
            let handler = &class.methods[injector.handler];
            let mut bound = false;
            for selector in &injector.methods {
                for target in &mixin.targets {
                    if calcite_modkit::mixin::bound(target, selector, injector.at.point) {
                        bound = true;
                    }
                }
                injectors.push(format!(
                    "Injector {{ kind: {}, method: {}, at: At {{ point: {}, target: {}, ordinal: {}, shift: {} }}, handler: c{class_index}::m{}, handler_name: {}, handler_descriptor: {}, handler_static: {}, cancellable: {}, index: {}, priority: {} }}",
                    kind_code(injector.kind),
                    rust_string(selector),
                    point_code(injector.at.point),
                    rust_string(&injector.at.target),
                    injector.at.ordinal,
                    injector.at.shift,
                    injector.handler,
                    rust_string(&handler.name),
                    rust_string(&handler.descriptor),
                    handler.is_static(),
                    injector.cancellable,
                    injector.index,
                    mixin.priority
                ));
            }
            if bound {
                stats.injectors_bound += 1;
            } else {
                let site = format!("{} {} @{}", mixin.targets.join("|"), injector.methods.join("|"), injector.at.raw);
                *stats.unbound.entry(site).or_default() += 1;
            }
        }
        let accessors: Vec<String> = mixin
            .accessors
            .iter()
            .map(|(name, descriptor, accessor)| {
                let reach = match accessor {
                    AccessorSpec::Get(field) => format!("Accessor::Get({})", rust_string(field)),
                    AccessorSpec::Set(field) => format!("Accessor::Set({})", rust_string(field)),
                    AccessorSpec::Invoke(method) => format!("Accessor::Invoke({})", rust_string(method)),
                };
                format!("({}, {}, {reach})", rust_string(name), rust_string(descriptor))
            })
            .collect();
        format!(
            "MixinDef {{ class: &c{class_index}::CLASS, targets: &[{}], injectors: &[{}], accessors: &[{}], priority: {} }}",
            mixin.targets.iter().map(|target| rust_string(target)).collect::<Vec<_>>().join(", "),
            injectors.join(",\n        "),
            accessors.join(", "),
            mixin.priority
        )
    }
}

/// Above this much generated Rust, the output is split into several crates so that no single compilation needs
/// more memory than a build machine has, and so that the parts compile in parallel.
const SPLIT_ABOVE: usize = 6 << 20;

pub fn write(out: &Path, output: &Output) -> std::io::Result<()> {
    let source = out.join("src");
    if source.exists() {
        std::fs::remove_dir_all(&source)?;
    }
    let parts_dir = out.join("parts");
    if parts_dir.exists() {
        std::fs::remove_dir_all(&parts_dir)?;
    }
    let total: usize = output.files.values().map(String::len).sum();
    let manifest = std::fs::read_to_string(out.join("Cargo.toml")).unwrap_or_default();
    let package = manifest.lines().find_map(|line| line.trim().strip_prefix("name = ").map(|name| name.trim_matches('"').to_owned())).unwrap_or_else(|| "calcite-mods".to_owned());
    let split;
    let (files, resources) = if total > SPLIT_ABOVE {
        split = crate::split::split(output, &package);
        (&split.0, &split.1)
    } else {
        if manifest.starts_with("# Generated by calcite-modport") {
            // An earlier split output: back to a single crate.
            std::fs::write(
                out.join("Cargo.toml"),
                format!("[package]\nname = \"{package}\"\nversion.workspace = true\nedition.workspace = true\npublish = false\n\n[dependencies]\ncalcite-modkit.workspace = true\n\n[lints.rust]\nunsafe_code = \"forbid\"\n"),
            )?;
        }
        (&output.files, &output.resources)
    };
    let files = files.iter().map(|(name, text)| (name, text.as_bytes())).chain(resources.iter().map(|(name, bytes)| (name, bytes.as_slice())));
    for (name, bytes) in files {
        let path = out.join(name);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, bytes)?;
    }
    Ok(())
}

/// `@Environment(EnvType.CLIENT)` or `@OnlyIn(Dist.CLIENT)`: the class does not exist on a dedicated server.
fn client_annotated(class: &ClassFile) -> bool {
    class.annotations.iter().any(|annotation| {
        matches!(annotation.descriptor.as_str(), "Lnet/fabricmc/api/Environment;" | "Lnet/neoforged/api/distmarker/OnlyIn;" | "Lnet/minecraftforge/api/distmarker/OnlyIn;")
            && annotation.get("value").is_some_and(|value| matches!(value, crate::classfile::AnnotationValue::Enum(_, name) if name == "CLIENT"))
    })
}
