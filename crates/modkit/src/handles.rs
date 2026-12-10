//! `java.lang.invoke`: `MethodHandles.Lookup`, `MethodHandle` and `MethodType`, over the same members reflection
//! sees. A handle calls through the runtime, so it reaches converted methods and bridged JDK and game methods alike.

use crate::class::JResult;
use crate::descriptor;
use crate::jdk::{Native, arg_str};
use crate::reflect::{Member, What, class_of_descriptor};
use crate::rt::{Call, Rt};
use crate::value::{Boxed, Kind, Obj, Value};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HandleKind {
    Virtual,
    Static,
    Special,
    Constructor,
    Getter,
    Setter,
    StaticGetter,
    StaticSetter,
}

#[derive(Clone)]
pub struct Handle {
    pub member: Member,
    pub kind: HandleKind,
    /// Arguments bound in front (`bindTo`, `insertArguments` at 0).
    pub bound: Vec<Value>,
    /// `asSpreader(Object[].class, n)`: the last argument is an array spread into `n` arguments.
    pub spread: Option<usize>,
}

fn class_arg(rt: &Rt<'_>, value: &Value) -> JResult<String> {
    let obj = value.r().ok_or_else(|| rt.null_pointer())?;
    match &*obj.borrow() {
        Kind::Class(name) => Ok(name.clone()),
        _ => Err(rt.throwable("java/lang/ClassCastException", Some("not a Class".to_owned()))),
    }
}

fn descriptor_of_class(class: &str) -> String {
    match class {
        "int" => "I".to_owned(),
        "long" => "J".to_owned(),
        "boolean" => "Z".to_owned(),
        "double" => "D".to_owned(),
        "float" => "F".to_owned(),
        "byte" => "B".to_owned(),
        "short" => "S".to_owned(),
        "char" => "C".to_owned(),
        "void" => "V".to_owned(),
        array if array.starts_with('[') => array.to_owned(),
        other => format!("L{other};"),
    }
}

fn method_type(descriptor: String) -> Value {
    Value::of(Obj::new(Kind::MethodType(descriptor)))
}

fn type_of(rt: &Rt<'_>, value: &Value) -> JResult<String> {
    let obj = value.r().ok_or_else(|| rt.null_pointer())?;
    match &*obj.borrow() {
        Kind::MethodType(descriptor) => Ok(descriptor.clone()),
        _ => Err(rt.throwable("java/lang/ClassCastException", Some("not a MethodType".to_owned()))),
    }
}

fn handle_value(handle: Handle) -> Value {
    Value::of(Obj::new(Kind::Handle(Box::new(handle))))
}

fn handle_of(rt: &Rt<'_>, value: &Value) -> JResult<Handle> {
    let obj = value.r().ok_or_else(|| rt.null_pointer())?;
    match &*obj.borrow() {
        Kind::Handle(handle) => Ok((**handle).clone()),
        _ => Err(rt.throwable("java/lang/ClassCastException", Some("not a MethodHandle".to_owned()))),
    }
}

fn member(class: String, name: String, descriptor: String, is_static: bool, what: What) -> Member {
    Member {
        class: crate::mc::leak(class),
        name: crate::mc::leak(name),
        descriptor: crate::mc::leak(descriptor),
        access: 0x0001 | if is_static { 0x0008 } else { 0 },
        signature: None,
        annotations: &[],
        what,
    }
}

/// Checks the member exists when the class is a converted one, as a lookup on the JVM would.
fn check_exists(rt: &Rt<'_>, class: &str, name: &str, descriptor: &str, field: bool) -> JResult<()> {
    let Some(info) = rt.state.class(class) else {
        return Ok(());
    };
    let found = if field {
        let mut current = Some(info);
        let mut found = false;
        while let Some(info) = current {
            if info.fields.iter().any(|candidate| candidate.name == name) {
                found = true;
                break;
            }
            current = rt.state.class(info.super_name);
        }
        found
    } else {
        rt.find_method(class, name, descriptor).is_some()
    };
    if found {
        Ok(())
    } else {
        let kind = if field { "java/lang/NoSuchFieldException" } else { "java/lang/NoSuchMethodException" };
        Err(rt.throwable(kind, Some(format!("no such {}: {}.{name}{descriptor}", if field { "field" } else { "method" }, class.replace('/', ".")))))
    }
}

fn boxed(value: Value, descriptor: &str) -> Value {
    let boxed = match (descriptor, &value) {
        ("Z", Value::I(flag)) => Boxed::Bool(*flag != 0),
        ("B", Value::I(number)) => Boxed::Byte(*number as i8),
        ("S", Value::I(number)) => Boxed::Short(*number as i16),
        ("C", Value::I(unit)) => Boxed::Char(*unit as u16),
        ("I", Value::I(number)) => Boxed::Int(*number),
        ("J", Value::J(number)) => Boxed::Long(*number),
        ("F", Value::F(number)) => Boxed::Float(*number),
        ("D", Value::D(number)) => Boxed::Double(*number),
        _ => return value,
    };
    Value::of(Obj::new(Kind::Boxed(boxed)))
}

/// Converts an argument from what the call site passed to what the target takes (boxing or unboxing as needed).
fn adapt(value: Value, from: &str, to: &str) -> Value {
    let from_primitive = !from.starts_with('L') && !from.starts_with('[');
    let to_primitive = !to.starts_with('L') && !to.starts_with('[');
    match (from_primitive, to_primitive) {
        (true, false) => boxed(value, from),
        (false, true) => value.r().and_then(|obj| obj.unboxed()).unwrap_or(value),
        _ => value,
    }
}

/// Runs a handle with the arguments a call site passed (`site` is the call site's descriptor).
pub fn invoke(rt: &mut Rt<'_>, handle: &Handle, site: &str, given: &[Value]) -> JResult<Value> {
    let site_parameters = descriptor::parameters(site);
    let mut arguments: Vec<(Value, String)> = handle.bound.iter().map(|value| (value.clone(), "Ljava/lang/Object;".to_owned())).collect();
    arguments.extend(given.iter().cloned().zip(site_parameters.iter().map(ToString::to_string)));
    if let Some(count) = handle.spread
        && let Some((last, _)) = arguments.pop()
    {
        let spread = match last.r() {
            Some(obj) => match &*obj.borrow() {
                Kind::Array(array) => array.values(),
                _ => Vec::new(),
            },
            None => Vec::new(),
        };
        if spread.len() != count {
            return Err(rt.throwable("java/lang/IllegalArgumentException", Some(format!("array is not of length {count}"))));
        }
        arguments.extend(spread.into_iter().map(|value| (value, "Ljava/lang/Object;".to_owned())));
    }
    let site_return = site.rsplit(')').next().unwrap_or("V");
    let member = &handle.member;
    let target_return = member.descriptor.rsplit(')').next().unwrap_or("V").to_owned();
    let result = match handle.kind {
        HandleKind::Getter | HandleKind::StaticGetter => {
            let target = if handle.kind == HandleKind::Getter { arguments.first().map(|(value, _)| value.r()).ok_or_else(|| rt.null_pointer())? } else { None };
            let value = if handle.kind == HandleKind::Getter { rt.get_field(member.class, member.name, member.descriptor, &target)? } else { rt.get_static(member.class, member.name, member.descriptor)? };
            return Ok(adapt(value, member.descriptor, site_return));
        }
        HandleKind::Setter | HandleKind::StaticSetter => {
            let (value, from) = arguments.last().cloned().ok_or_else(|| rt.null_pointer())?;
            let value = adapt(value, &from, member.descriptor);
            if handle.kind == HandleKind::Setter {
                let target = arguments.first().and_then(|(value, _)| value.r());
                rt.put_field(member.class, member.name, &target, value)?;
            } else {
                rt.put_static(member.class, member.name, value)?;
            }
            return Ok(Value::Void);
        }
        HandleKind::Constructor => {
            let made = rt.new_object(member.class)?;
            let mut call_args = vec![Value::R(made.clone())];
            for ((value, from), to) in arguments.into_iter().zip(descriptor::parameters(member.descriptor)) {
                call_args.push(adapt(value, &from, to));
            }
            rt.invoke(Call::Special, member.class, "<init>", member.descriptor, &call_args)?;
            return Ok(Value::R(made));
        }
        HandleKind::Virtual | HandleKind::Special | HandleKind::Static => {
            let parameters = descriptor::parameters(member.descriptor);
            let mut call_args = Vec::new();
            let mut rest = arguments.into_iter();
            if handle.kind != HandleKind::Static {
                let (receiver, _) = rest.next().ok_or_else(|| rt.null_pointer())?;
                call_args.push(receiver);
            }
            for ((value, from), to) in rest.zip(parameters) {
                call_args.push(adapt(value, &from, to));
            }
            let call = match handle.kind {
                HandleKind::Static => Call::Static,
                HandleKind::Special => Call::Special,
                _ => Call::Virtual,
            };
            rt.invoke(call, member.class, member.name, member.descriptor, &call_args)?
        }
    };
    if site_return == "V" {
        return Ok(Value::Void);
    }
    Ok(adapt(result, &target_return, site_return))
}

pub fn method(owner: &str, name: &str, _descriptor: &str) -> Option<Native> {
    let native: Native = match (owner, name) {
        ("java/lang/invoke/MethodHandles", "lookup" | "publicLookup" | "privateLookupIn") => |_, _, _| Ok(Value::of(Obj::new(Kind::Opaque("java/lang/invoke/MethodHandles$Lookup".to_owned())))),
        ("java/lang/invoke/MethodHandles$Lookup", "in" | "dropLookupMode") => |_, _, args| Ok(args[0].clone()),
        ("java/lang/invoke/MethodHandles$Lookup", "lookupClass") => |_, _, _| Ok(Value::of(Obj::class("java/lang/Object"))),
        ("java/lang/invoke/MethodHandles$Lookup", "findVirtual") => |rt, _, args| find_method(rt, args, HandleKind::Virtual),
        ("java/lang/invoke/MethodHandles$Lookup", "findStatic") => |rt, _, args| find_method(rt, args, HandleKind::Static),
        ("java/lang/invoke/MethodHandles$Lookup", "findSpecial") => |rt, _, args| find_method(rt, args, HandleKind::Special),
        ("java/lang/invoke/MethodHandles$Lookup", "findConstructor") => |rt, _, args| {
            let class = class_arg(rt, &args[1])?;
            let method_descriptor = type_of(rt, &args[2])?;
            let constructor = format!("{})V", method_descriptor.rsplit_once(')').map_or("(", |(parameters, _)| parameters));
            check_exists(rt, &class, "<init>", &constructor, false)?;
            Ok(handle_value(Handle { member: member(class, "<init>".to_owned(), constructor, false, What::Constructor), kind: HandleKind::Constructor, bound: Vec::new(), spread: None }))
        },
        // A VarHandle on an instance field: the same plain single-threaded reads and writes as an Atomic*FieldUpdater.
        ("java/lang/invoke/MethodHandles$Lookup", "findVarHandle") => |rt, _, args| {
            let class = class_arg(rt, &args[1])?;
            let name = arg_str(args, 2).ok_or_else(|| rt.null_pointer())?;
            let info = rt.state.class(&class).ok_or_else(|| rt.throwable("java/lang/NoSuchFieldException", Some(name.clone())))?;
            let found = info.fields.iter().find(|candidate| candidate.name == name && !candidate.is_static).ok_or_else(|| rt.throwable("java/lang/NoSuchFieldException", Some(name.clone())))?;
            Ok(Value::of(Obj::new(Kind::FieldUpdater(info.name, found.name, found.descriptor))))
        },
        ("java/lang/invoke/VarHandle", "releaseFence" | "acquireFence" | "fullFence" | "loadLoadFence" | "storeStoreFence") => |_, _, _| Ok(Value::Void),
        ("java/lang/invoke/MethodHandles$Lookup", "findGetter") => |rt, _, args| find_field(rt, args, HandleKind::Getter),
        ("java/lang/invoke/MethodHandles$Lookup", "findSetter") => |rt, _, args| find_field(rt, args, HandleKind::Setter),
        ("java/lang/invoke/MethodHandles$Lookup", "findStaticGetter") => |rt, _, args| find_field(rt, args, HandleKind::StaticGetter),
        ("java/lang/invoke/MethodHandles$Lookup", "findStaticSetter") => |rt, _, args| find_field(rt, args, HandleKind::StaticSetter),
        ("java/lang/invoke/MethodHandles$Lookup", "unreflect" | "unreflectSpecial") => |rt, _, args| {
            let target = reflected(rt, &args[1])?;
            let kind = if target.access & 0x0008 != 0 { HandleKind::Static } else { HandleKind::Virtual };
            Ok(handle_value(Handle { member: target, kind, bound: Vec::new(), spread: None }))
        },
        ("java/lang/invoke/MethodHandles$Lookup", "unreflectConstructor") => |rt, _, args| Ok(handle_value(Handle { member: reflected(rt, &args[1])?, kind: HandleKind::Constructor, bound: Vec::new(), spread: None })),
        ("java/lang/invoke/MethodHandles$Lookup", "unreflectGetter") => |rt, _, args| {
            let target = reflected(rt, &args[1])?;
            let kind = if target.access & 0x0008 != 0 { HandleKind::StaticGetter } else { HandleKind::Getter };
            Ok(handle_value(Handle { member: target, kind, bound: Vec::new(), spread: None }))
        },
        ("java/lang/invoke/MethodHandles$Lookup", "unreflectSetter") => |rt, _, args| {
            let target = reflected(rt, &args[1])?;
            let kind = if target.access & 0x0008 != 0 { HandleKind::StaticSetter } else { HandleKind::Setter };
            Ok(handle_value(Handle { member: target, kind, bound: Vec::new(), spread: None }))
        },
        ("java/lang/invoke/MethodType", "methodType") => |rt, _, args| {
            let returned = descriptor_of_class(&class_arg(rt, &args[0])?);
            let mut parameters = String::new();
            for arg in &args[1..] {
                let obj = arg.r().ok_or_else(|| rt.null_pointer())?;
                let classes = match &*obj.borrow() {
                    Kind::Class(name) => vec![name.clone()],
                    Kind::Array(array) => array.values().iter().filter_map(|value| value.r()).filter_map(|item| match &*item.borrow() {
                        Kind::Class(name) => Some(name.clone()),
                        _ => None,
                    }).collect(),
                    Kind::List(items) => items.iter().filter_map(Value::r).filter_map(|item| match &*item.borrow() {
                        Kind::Class(name) => Some(name.clone()),
                        _ => None,
                    }).collect(),
                    Kind::MethodType(descriptor) => descriptor::parameters(descriptor).iter().map(|parameter| class_of_descriptor(parameter)).collect(),
                    _ => Vec::new(),
                };
                for class in classes {
                    parameters.push_str(&descriptor_of_class(&class));
                }
            }
            Ok(method_type(format!("({parameters}){returned}")))
        },
        ("java/lang/invoke/MethodType", "returnType") => |rt, _, args| Ok(Value::of(Obj::class(&class_of_descriptor(type_of(rt, &args[0])?.rsplit(')').next().unwrap_or("V"))))),
        ("java/lang/invoke/MethodType", "parameterCount") => |rt, _, args| Ok(Value::I(descriptor::parameters(&type_of(rt, &args[0])?).len() as i32)),
        ("java/lang/invoke/MethodType", "toMethodDescriptorString" | "toString") => |rt, _, args| Ok(crate::jdk::string(type_of(rt, &args[0])?)),
        ("java/lang/invoke/MethodHandle", "invoke" | "invokeExact") => |rt, descriptor, args| {
            let handle = handle_of(rt, &args[0])?;
            invoke(rt, &handle, descriptor, &args[1..])
        },
        ("java/lang/invoke/MethodHandle", "invokeWithArguments") => |rt, _, args| {
            let handle = handle_of(rt, &args[0])?;
            let given = match args.get(1).and_then(Value::r) {
                Some(obj) => match &*obj.borrow() {
                    Kind::Array(array) => array.values(),
                    Kind::List(items) => items.clone(),
                    _ => Vec::new(),
                },
                None => Vec::new(),
            };
            let site = format!("({})Ljava/lang/Object;", "Ljava/lang/Object;".repeat(given.len()));
            invoke(rt, &handle, &site, &given)
        },
        ("java/lang/invoke/MethodHandle", "bindTo") => |rt, _, args| {
            let mut handle = handle_of(rt, &args[0])?;
            handle.bound.push(args[1].clone());
            Ok(handle_value(handle))
        },
        ("java/lang/invoke/MethodHandle", "asSpreader") => |rt, _, args| {
            let mut handle = handle_of(rt, &args[0])?;
            handle.spread = Some(args.last().map_or(0, Value::i).max(0) as usize);
            Ok(handle_value(handle))
        },
        ("java/lang/invoke/MethodHandle", "asType" | "asFixedArity" | "withVarargs") => |_, _, args| Ok(args[0].clone()),
        ("java/lang/invoke/MethodHandle", "type") => |rt, _, args| {
            let handle = handle_of(rt, &args[0])?;
            let member = &handle.member;
            let descriptor = match handle.kind {
                HandleKind::Virtual | HandleKind::Special => format!("(L{};{}", member.class, &member.descriptor[1..]),
                HandleKind::Constructor => format!("{}L{};", member.descriptor.trim_end_matches('V'), member.class),
                HandleKind::Getter => format!("(L{};){}", member.class, member.descriptor),
                HandleKind::StaticGetter => format!("(){}", member.descriptor),
                HandleKind::Setter => format!("(L{};{})V", member.class, member.descriptor),
                HandleKind::StaticSetter => format!("({})V", member.descriptor),
                HandleKind::Static => member.descriptor.to_owned(),
            };
            Ok(method_type(descriptor))
        },
        _ => return None,
    };
    Some(native)
}

fn find_method(rt: &mut Rt<'_>, args: &[Value], kind: HandleKind) -> JResult<Value> {
    let class = class_arg(rt, &args[1])?;
    let name = arg_str(args, 2).ok_or_else(|| rt.null_pointer())?;
    let method_descriptor = type_of(rt, &args[3])?;
    check_exists(rt, &class, &name, &method_descriptor, false)?;
    Ok(handle_value(Handle { member: member(class, name, method_descriptor, kind == HandleKind::Static, What::Method), kind, bound: Vec::new(), spread: None }))
}

fn find_field(rt: &mut Rt<'_>, args: &[Value], kind: HandleKind) -> JResult<Value> {
    let class = class_arg(rt, &args[1])?;
    let name = arg_str(args, 2).ok_or_else(|| rt.null_pointer())?;
    let field_descriptor = descriptor_of_class(&class_arg(rt, &args[3])?);
    check_exists(rt, &class, &name, &field_descriptor, true)?;
    let is_static = matches!(kind, HandleKind::StaticGetter | HandleKind::StaticSetter);
    Ok(handle_value(Handle { member: member(class, name, field_descriptor, is_static, What::Field), kind, bound: Vec::new(), spread: None }))
}

fn reflected(rt: &Rt<'_>, value: &Value) -> JResult<Member> {
    let obj = value.r().ok_or_else(|| rt.null_pointer())?;
    match &*obj.borrow() {
        Kind::Member(member) => Ok((**member).clone()),
        _ => Err(rt.throwable("java/lang/ClassCastException", Some("not a reflected member".to_owned()))),
    }
}
