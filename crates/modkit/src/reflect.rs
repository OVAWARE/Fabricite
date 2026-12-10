//! Reflection: `Class`, `Field`, `Method`, `Constructor`, `RecordComponent`, `Modifier`, `java.lang.reflect.Array`,
//! annotations and generic types. Converted classes carry what reflection needs (access flags, generic signatures,
//! run-time annotations with their values), so config libraries, Gson and the like see the same structure as on the
//! JVM. Classes outside the mods (the JDK and Minecraft) show their name and supertypes but no members.
//!
//! Class objects are `Kind::Class` with the class's internal name; primitives use their Java names (`int`), arrays
//! their descriptors (`[I`).

use crate::class::{Annotation, AnnotationValue, ClassInfo, JResult};
use crate::descriptor;
use crate::jdk::{self, Native, arg_str, boolean, string};
use crate::rt::{Call, Rt};
use crate::value::{Array, Boxed, Kind, Obj, Ref, Value};

const PUBLIC: u16 = 0x0001;
const STATIC: u16 = 0x0008;
const INTERFACE: u16 = 0x0200;
const ABSTRACT: u16 = 0x0400;
const SYNTHETIC: u16 = 0x1000;
const ANNOTATION: u16 = 0x2000;
const ENUM: u16 = 0x4000;
const VARARGS: u16 = 0x0080;

/// A field, method or constructor of a converted class.
#[derive(Clone)]
pub struct Member {
    pub class: &'static str,
    pub name: &'static str,
    pub descriptor: &'static str,
    pub access: u16,
    pub signature: Option<&'static str>,
    pub annotations: &'static [Annotation],
    pub what: What,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum What {
    Field,
    Method,
    Constructor,
    RecordComponent,
    /// A method parameter: its index.
    Parameter(usize),
}

/// A generic type that is not a plain class (a plain class is its `Class` object).
#[derive(Clone, Debug, PartialEq)]
pub enum Type {
    Class(String),
    Parameterized { raw: String, args: Vec<Type>, owner: Option<Box<Type>> },
    /// A type variable and the class that declares it.
    Variable { name: String, bounds: Vec<Type>, owner: String },
    Wildcard { upper: Vec<Type>, lower: Vec<Type> },
    Array(Box<Type>),
}

pub fn class_value(name: &str) -> Value {
    Value::of(Obj::class(name))
}

/// The `Class` for a field or parameter descriptor.
pub fn class_of_descriptor(descriptor: &str) -> String {
    match descriptor.as_bytes().first() {
        Some(b'I') => "int".to_owned(),
        Some(b'J') => "long".to_owned(),
        Some(b'Z') => "boolean".to_owned(),
        Some(b'D') => "double".to_owned(),
        Some(b'F') => "float".to_owned(),
        Some(b'B') => "byte".to_owned(),
        Some(b'S') => "short".to_owned(),
        Some(b'C') => "char".to_owned(),
        Some(b'V') => "void".to_owned(),
        Some(b'L') => descriptor[1..descriptor.len() - 1].to_owned(),
        _ => descriptor.to_owned(),
    }
}

fn is_primitive(class: &str) -> bool {
    matches!(class, "int" | "long" | "boolean" | "double" | "float" | "byte" | "short" | "char" | "void")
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

/// `Class.getName()`: dots for packages, descriptors with dots for arrays.
pub fn java_name(class: &str) -> String {
    class.replace('/', ".")
}

fn type_name(class: &str) -> String {
    match class.strip_prefix('[') {
        Some(element) => format!("{}[]", type_name(&class_of_descriptor(element))),
        None => java_name(class),
    }
}

fn class_name_of(value: &Value) -> Option<String> {
    let obj = value.r()?;
    match &*obj.borrow() {
        Kind::Class(name) => Some(name.clone()),
        _ => None,
    }
}

fn this_class(rt: &Rt<'_>, args: &[Value]) -> JResult<String> {
    class_name_of(&args[0]).ok_or_else(|| rt.null_pointer())
}

fn info(rt: &Rt<'_>, class: &str) -> Option<&'static ClassInfo> {
    rt.state.class(class)
}

fn array_of(element: &str, items: Vec<Value>) -> Value {
    Value::of(Obj::new(Kind::Array(Array::Ref(element.to_owned(), items.iter().map(Value::r).collect()))))
}

fn member_value(member: Member) -> Value {
    Value::of(Obj::new(Kind::Member(Box::new(member))))
}

fn member_of(rt: &Rt<'_>, value: &Value) -> JResult<Member> {
    let obj = value.r().ok_or_else(|| rt.null_pointer())?;
    match &*obj.borrow() {
        Kind::Member(member) => Ok((**member).clone()),
        _ => Err(rt.throwable("java/lang/ClassCastException", Some("not a reflected member".to_owned()))),
    }
}

/// Whether a class exists for `Class.forName`: a converted class, the JDK, or Minecraft's server classes.
fn class_exists(rt: &Rt<'_>, class: &str) -> bool {
    if info(rt, class).is_some() || class.starts_with('[') {
        return true;
    }
    if class.starts_with("net/minecraft/client/") || class.starts_with("com/mojang/blaze3d/") || class.starts_with("org/lwjgl/") {
        return false;
    }
    class.starts_with("java/") || class.starts_with("javax/") || class.starts_with("jdk/") || class.starts_with("sun/") || class.starts_with("net/minecraft/") || class.starts_with("com/mojang/") || class.starts_with("net/fabricmc/loader/") || class.starts_with("net/fabricmc/api/") || class.starts_with("net/fabricmc/fabric/api/")
}

/// All the converted classes of a class's hierarchy, nearest first.
fn hierarchy(rt: &Rt<'_>, class: &str) -> Vec<&'static ClassInfo> {
    let mut out = Vec::new();
    let mut pending = vec![class.to_owned()];
    while let Some(next) = pending.pop() {
        if let Some(found) = info(rt, &next)
            && !out.iter().any(|known: &&ClassInfo| known.name == found.name)
        {
            out.push(found);
            pending.extend(found.interfaces.iter().rev().map(|name| (*name).to_owned()));
            pending.push(found.super_name.to_owned());
        }
    }
    out
}

fn fields(rt: &Rt<'_>, class: &str, declared: bool) -> Vec<Member> {
    let classes = if declared { info(rt, class).into_iter().collect() } else { hierarchy(rt, class) };
    let mut out = Vec::new();
    for found in classes {
        for field in found.fields {
            if !declared && field.meta.access & PUBLIC == 0 {
                continue;
            }
            // Fields mixins add for their own use are not part of the class's Java shape.
            if field.name.starts_with('\0') {
                continue;
            }
            out.push(Member { class: found.name, name: field.name, descriptor: field.descriptor, access: field.meta.access, signature: field.meta.signature, annotations: field.meta.annotations, what: What::Field });
        }
    }
    out
}

fn methods(rt: &Rt<'_>, class: &str, declared: bool, constructors: bool) -> Vec<Member> {
    let classes = if declared || constructors { info(rt, class).into_iter().collect() } else { hierarchy(rt, class) };
    let mut out: Vec<Member> = Vec::new();
    for found in classes {
        for method in found.methods {
            let is_constructor = method.name == "<init>";
            if is_constructor != constructors || method.name == "<clinit>" {
                continue;
            }
            if !declared && method.meta.access & PUBLIC == 0 {
                continue;
            }
            if !declared && out.iter().any(|known| known.name == method.name && known.descriptor == method.descriptor) {
                continue;
            }
            out.push(Member {
                class: found.name,
                name: method.name,
                descriptor: method.descriptor,
                access: method.meta.access,
                signature: method.meta.signature,
                annotations: method.meta.annotations,
                what: if is_constructor { What::Constructor } else { What::Method },
            });
        }
    }
    // JDK classes Calcite knows the public methods of: the class itself when it is one, and the JDK classes a
    // mod class inherits from (Object's methods, for `getMethods` on any class).
    let mut outside: Vec<&str> = if info(rt, class).is_none() { vec![class] } else { Vec::new() };
    if !declared {
        let mut current = info(rt, class).map(|found| found.super_name).filter(|name| !name.is_empty());
        while let Some(parent) = current {
            match info(rt, parent) {
                Some(found) => current = Some(found.super_name).filter(|name| !name.is_empty()),
                None => {
                    outside.push(parent);
                    current = None;
                }
            }
        }
        outside.push("java/lang/Object");
    }
    for owner in outside {
        for &(jdk_class, name, descriptor, access) in crate::jdk_methods::METHODS {
            if jdk_class != owner || ((name == "<init>") != constructors) {
                continue;
            }
            if out.iter().any(|known| known.name == name && known.descriptor == descriptor) {
                continue;
            }
            out.push(Member { class: jdk_class, name, descriptor, access, signature: None, annotations: &[], what: if constructors { What::Constructor } else { What::Method } });
        }
    }
    out
}

/// JDK interfaces mods commonly reflect on.
fn jdk_interface(class: &str) -> bool {
    class.starts_with("java/util/function/")
        || matches!(
            class,
            "java/util/List" | "java/util/Map" | "java/util/Set" | "java/util/Collection" | "java/lang/Iterable" | "java/util/Iterator" | "java/util/Map$Entry" | "java/util/Queue" | "java/util/Deque" | "java/util/SortedMap" | "java/util/SortedSet" | "java/util/NavigableMap" | "java/util/NavigableSet" | "java/lang/Comparable" | "java/lang/CharSequence" | "java/lang/Runnable" | "java/util/Comparator" | "java/lang/AutoCloseable" | "java/io/Closeable" | "java/io/Serializable" | "java/lang/reflect/Type" | "java/lang/reflect/ParameterizedType" | "java/lang/annotation/Annotation" | "java/util/concurrent/Callable" | "java/util/stream/Stream" | "java/lang/Cloneable" | "java/util/RandomAccess" | "java/util/concurrent/ConcurrentMap"
        )
}

fn class_access(rt: &Rt<'_>, class: &str) -> u16 {
    match info(rt, class) {
        Some(found) => found.meta.access | if found.is_interface { INTERFACE } else { 0 },
        None if is_primitive(class) => PUBLIC | 0x0010 | ABSTRACT,
        None => match crate::jdk_classes::find(class) {
            Some(known) => known.access,
            None if jdk_interface(class) => PUBLIC | INTERFACE | ABSTRACT,
            None => PUBLIC,
        },
    }
}

/// `Class.toString()`: `class a.B`, `interface a.C`, or a primitive's name.
pub fn class_text(rt: &Rt<'_>, class: &str) -> String {
    if is_primitive(class) {
        return class.to_owned();
    }
    let interface = class_access(rt, class) & INTERFACE != 0;
    format!("{} {}", if interface { "interface" } else { "class" }, java_name(class))
}

// ---- annotations ----

fn annotation_value(annotation: &'static Annotation) -> Value {
    Value::of(Obj::new(Kind::Annotation(annotation)))
}

fn find_annotation(annotations: &'static [Annotation], class: &str) -> Option<&'static Annotation> {
    let wanted = format!("L{class};");
    annotations.iter().find(|annotation| annotation.descriptor == wanted)
}

fn annotations_array(annotations: &'static [Annotation]) -> Value {
    array_of("java/lang/annotation/Annotation", annotations.iter().map(annotation_value).collect())
}

/// The value of one annotation element as Java sees it, converted to the element method's return type.
pub fn element_value(rt: &mut Rt<'_>, value: &'static AnnotationValue, return_descriptor: &str) -> JResult<Value> {
    Ok(match value {
        AnnotationValue::Int(number) => match return_descriptor {
            "J" => Value::J(i64::from(*number)),
            _ => Value::I(*number),
        },
        AnnotationValue::Long(number) => Value::J(*number),
        AnnotationValue::Float(number) => Value::F(*number),
        AnnotationValue::Double(number) => Value::D(*number),
        AnnotationValue::Bool(flag) => Value::I(i32::from(*flag)),
        AnnotationValue::Char(unit) => Value::I(i32::from(*unit)),
        AnnotationValue::Str(text) => string(*text),
        AnnotationValue::Enum(class, name) => {
            let class = class_of_descriptor(class);
            rt.get_static(crate::mc::leak(class.clone()), name, &format!("L{class};"))?
        }
        AnnotationValue::Class(descriptor) => class_value(&class_of_descriptor(descriptor)),
        AnnotationValue::Annotation(annotation) => annotation_value(annotation),
        AnnotationValue::Array(items) => {
            let element = return_descriptor.strip_prefix('[').unwrap_or("Ljava/lang/Object;");
            let mut values = Vec::new();
            for item in *items {
                values.push(element_value(rt, item, element)?);
            }
            match element {
                "I" | "S" | "B" | "C" | "Z" => Value::of(Obj::new(Kind::Array(Array::Int(values.iter().map(Value::i).collect())))),
                "J" => Value::of(Obj::new(Kind::Array(Array::Long(values.iter().map(Value::j).collect())))),
                "D" => Value::of(Obj::new(Kind::Array(Array::Double(values.iter().map(Value::d).collect())))),
                "F" => Value::of(Obj::new(Kind::Array(Array::Float(values.iter().map(Value::f).collect())))),
                other => array_of(&class_of_descriptor(other), values),
            }
        }
    })
}

/// Calling an element method (`value()`) on an annotation: the written value, else the interface's default.
pub fn annotation_call(rt: &mut Rt<'_>, annotation: &'static Annotation, name: &str, descriptor: &str) -> JResult<Value> {
    let class = class_of_descriptor(annotation.descriptor);
    match name {
        "annotationType" => return Ok(class_value(&class)),
        "toString" => return Ok(string(format!("@{}()", java_name(&class)))),
        "hashCode" => return Ok(Value::I(jdk::string_hash(annotation.descriptor))),
        "equals" => return Ok(boolean(false)),
        _ => {}
    }
    let return_descriptor = descriptor.rsplit(')').next().unwrap_or("Ljava/lang/Object;");
    if let Some((_, value)) = annotation.values.iter().find(|(element, _)| *element == name) {
        return element_value(rt, value, return_descriptor);
    }
    let default = info(rt, &class).and_then(|found| found.methods.iter().find(|method| method.name == name)).and_then(|method| method.default.as_ref());
    match default {
        Some(value) => element_value(rt, value, return_descriptor),
        None => Err(rt.throwable("java/lang/annotation/IncompleteAnnotationException", Some(format!("{} missing element {name}", java_name(&class))))),
    }
}

// ---- generic signatures ----

struct SignatureReader<'a> {
    text: &'a [u8],
    at: usize,
    /// The class whose signature this is (or that declares the member): it declares the type variables.
    owner: &'a str,
}

impl SignatureReader<'_> {
    fn peek(&self) -> u8 {
        self.text.get(self.at).copied().unwrap_or(b')')
    }

    fn next(&mut self) -> u8 {
        let byte = self.peek();
        self.at += 1;
        byte
    }

    fn until(&mut self, stops: &[u8]) -> String {
        let start = self.at;
        while self.at < self.text.len() && !stops.contains(&self.text[self.at]) {
            self.at += 1;
        }
        String::from_utf8_lossy(&self.text[start..self.at]).into_owned()
    }

    fn type_arguments(&mut self) -> Vec<Type> {
        let mut args = Vec::new();
        if self.peek() != b'<' {
            return args;
        }
        self.next();
        while self.peek() != b'>' && self.at < self.text.len() {
            args.push(match self.peek() {
                b'*' => {
                    self.next();
                    Type::Wildcard { upper: vec![Type::Class("java/lang/Object".to_owned())], lower: Vec::new() }
                }
                b'+' => {
                    self.next();
                    Type::Wildcard { upper: vec![self.field_type()], lower: Vec::new() }
                }
                b'-' => {
                    self.next();
                    Type::Wildcard { upper: vec![Type::Class("java/lang/Object".to_owned())], lower: vec![self.field_type()] }
                }
                _ => self.field_type(),
            });
        }
        self.next();
        args
    }

    fn field_type(&mut self) -> Type {
        match self.next() {
            b'L' => {
                let mut name = self.until(b"<;.");
                let mut args = self.type_arguments();
                let mut current: Option<Type> = None;
                while self.peek() == b'.' {
                    self.next();
                    let owner = if args.is_empty() && current.is_none() { Type::Class(name.clone()) } else { Type::Parameterized { raw: name.clone(), args, owner: current.map(Box::new) } };
                    let inner = self.until(b"<;.");
                    name = format!("{name}${inner}");
                    args = self.type_arguments();
                    current = Some(owner);
                }
                self.next(); // ';'
                if args.is_empty() && current.is_none() { Type::Class(name) } else { Type::Parameterized { raw: name, args, owner: current.map(Box::new) } }
            }
            b'T' => {
                let name = self.until(b";");
                self.next();
                Type::Variable { name, bounds: vec![Type::Class("java/lang/Object".to_owned())], owner: self.owner.to_owned() }
            }
            b'[' => match self.field_type() {
                Type::Class(element) => Type::Class(format!("[{}", descriptor_of_class(&element))),
                other => Type::Array(Box::new(other)),
            },
            primitive => Type::Class(class_of_descriptor(&(primitive as char).to_string())),
        }
    }

    /// `<T:Ljava/lang/Object;U::Ljava/lang/Comparable<TU;>;>`
    fn type_parameters(&mut self) -> Vec<Type> {
        let mut out = Vec::new();
        if self.peek() != b'<' {
            return out;
        }
        self.next();
        while self.peek() != b'>' && self.at < self.text.len() {
            let name = self.until(b":");
            let mut bounds = Vec::new();
            while self.peek() == b':' {
                self.next();
                if self.peek() != b':' && self.peek() != b'>' && !(self.peek() as char).is_alphabetic() || matches!(self.peek(), b'L' | b'T' | b'[') {
                    bounds.push(self.field_type());
                }
            }
            if bounds.is_empty() {
                bounds.push(Type::Class("java/lang/Object".to_owned()));
            }
            out.push(Type::Variable { name, bounds, owner: self.owner.to_owned() });
        }
        self.next();
        out
    }
}

/// A class signature: type parameters, superclass, interfaces.
fn class_signature(signature: &str, owner: &str) -> (Vec<Type>, Type, Vec<Type>) {
    let mut reader = SignatureReader { text: signature.as_bytes(), at: 0, owner };
    let parameters = reader.type_parameters();
    let super_type = reader.field_type();
    let mut interfaces = Vec::new();
    while reader.at < reader.text.len() {
        interfaces.push(reader.field_type());
    }
    (parameters, super_type, interfaces)
}

/// A method signature: type parameters, parameter types, return type.
fn method_signature(signature: &str, owner: &str) -> (Vec<Type>, Vec<Type>, Type) {
    let mut reader = SignatureReader { text: signature.as_bytes(), at: 0, owner };
    let parameters = reader.type_parameters();
    let mut arguments = Vec::new();
    reader.next(); // '('
    while reader.peek() != b')' && reader.at < reader.text.len() {
        arguments.push(reader.field_type());
    }
    reader.next();
    let returned = if reader.peek() == b'V' { Type::Class("void".to_owned()) } else { reader.field_type() };
    (parameters, arguments, returned)
}

fn field_signature(signature: &str, owner: &str) -> Type {
    SignatureReader { text: signature.as_bytes(), at: 0, owner }.field_type()
}

/// An `AnnotatedType` for a type. Type-use annotations are not kept by the converter, so it carries none.
pub fn annotated_value(found: Type) -> Value {
    Value::of(Obj::new(Kind::Annotated(Box::new(found))))
}

fn annotated_of(rt: &Rt<'_>, value: &Value) -> JResult<Type> {
    let obj = value.r().ok_or_else(|| rt.null_pointer())?;
    match &*obj.borrow() {
        Kind::Annotated(found) => Ok((**found).clone()),
        _ => Err(rt.throwable("java/lang/ClassCastException", Some("not an AnnotatedType".to_owned()))),
    }
}

pub fn annotated_class(found: &Type) -> &'static str {
    match found {
        Type::Parameterized { .. } => "sun/reflect/annotation/AnnotatedTypeFactory$AnnotatedParameterizedTypeImpl",
        Type::Variable { .. } => "sun/reflect/annotation/AnnotatedTypeFactory$AnnotatedTypeVariableImpl",
        Type::Wildcard { .. } => "sun/reflect/annotation/AnnotatedTypeFactory$AnnotatedWildcardTypeImpl",
        Type::Array(_) => "sun/reflect/annotation/AnnotatedTypeFactory$AnnotatedArrayTypeImpl",
        Type::Class(name) if name.starts_with('[') => "sun/reflect/annotation/AnnotatedTypeFactory$AnnotatedArrayTypeImpl",
        Type::Class(_) => "sun/reflect/annotation/AnnotatedTypeFactory$AnnotatedTypeBaseImpl",
    }
}

fn annotated_array(types: Vec<Type>) -> Value {
    array_of("java/lang/reflect/AnnotatedType", types.into_iter().map(annotated_value).collect())
}

fn annotated_method(name: &str) -> Option<Native> {
    let native: Native = match name {
        "getType" => |rt, _, args| Ok(type_value(annotated_of(rt, &args[0])?)),
        "getAnnotations" | "getDeclaredAnnotations" => |_, _, _| Ok(annotations_array(&[])),
        "getAnnotation" | "getDeclaredAnnotation" => |_, _, _| Ok(Value::null()),
        "isAnnotationPresent" => |_, _, _| Ok(boolean(false)),
        "getAnnotationsByType" | "getDeclaredAnnotationsByType" => |_, _, _| Ok(annotations_array(&[])),
        "getAnnotatedOwnerType" => |rt, _, args| match annotated_of(rt, &args[0])? {
            Type::Parameterized { owner: Some(owner), .. } => Ok(annotated_value(*owner)),
            _ => Ok(Value::null()),
        },
        "getAnnotatedActualTypeArguments" => |rt, _, args| match annotated_of(rt, &args[0])? {
            Type::Parameterized { args, .. } => Ok(annotated_array(args)),
            _ => Ok(annotated_array(Vec::new())),
        },
        "getAnnotatedGenericComponentType" => |rt, _, args| match annotated_of(rt, &args[0])? {
            Type::Array(element) => Ok(annotated_value(*element)),
            Type::Class(name) if name.starts_with('[') => Ok(annotated_value(Type::Class(class_of_descriptor(&name[1..])))),
            _ => Ok(Value::null()),
        },
        "getAnnotatedUpperBounds" => |rt, _, args| match annotated_of(rt, &args[0])? {
            Type::Wildcard { upper, .. } => Ok(annotated_array(upper)),
            _ => Ok(annotated_array(Vec::new())),
        },
        "getAnnotatedLowerBounds" => |rt, _, args| match annotated_of(rt, &args[0])? {
            Type::Wildcard { lower, .. } => Ok(annotated_array(lower)),
            _ => Ok(annotated_array(Vec::new())),
        },
        "getAnnotatedBounds" => |rt, _, args| match annotated_of(rt, &args[0])? {
            Type::Variable { bounds, .. } => Ok(annotated_array(bounds)),
            _ => Ok(annotated_array(Vec::new())),
        },
        "toString" => |rt, _, args| Ok(string(type_text(&annotated_of(rt, &args[0])?))),
        "equals" => |rt, _, args| {
            let this = annotated_of(rt, &args[0])?;
            Ok(boolean(annotated_of(rt, &args[1]).is_ok_and(|other| other == this)))
        },
        "hashCode" => |rt, _, args| Ok(Value::I(jdk::string_hash(&type_text(&annotated_of(rt, &args[0])?)))),
        _ => return None,
    };
    Some(native)
}

pub fn type_value(found: Type) -> Value {
    match found {
        Type::Class(name) => class_value(&name),
        other => Value::of(Obj::new(Kind::Type(Box::new(other)))),
    }
}

fn types_array(types: Vec<Type>) -> Value {
    array_of("java/lang/reflect/Type", types.into_iter().map(type_value).collect())
}

fn type_of(rt: &Rt<'_>, value: &Value) -> JResult<Type> {
    let obj = value.r().ok_or_else(|| rt.null_pointer())?;
    match &*obj.borrow() {
        Kind::Type(found) => Ok((**found).clone()),
        Kind::Class(name) => Ok(Type::Class(name.clone())),
        _ => Err(rt.throwable("java/lang/ClassCastException", Some("not a type".to_owned()))),
    }
}

pub fn type_class(found: &Type) -> &'static str {
    match found {
        Type::Class(_) => "java/lang/Class",
        Type::Parameterized { .. } => "sun/reflect/generics/reflectiveObjects/ParameterizedTypeImpl",
        Type::Variable { .. } => "sun/reflect/generics/reflectiveObjects/TypeVariableImpl",
        Type::Wildcard { .. } => "sun/reflect/generics/reflectiveObjects/WildcardTypeImpl",
        Type::Array(_) => "sun/reflect/generics/reflectiveObjects/GenericArrayTypeImpl",
    }
}

pub fn supertypes(class: &str) -> Option<&'static [&'static str]> {
    Some(match class {
        "sun/reflect/generics/reflectiveObjects/ParameterizedTypeImpl" => &["java/lang/reflect/ParameterizedType"],
        "sun/reflect/generics/reflectiveObjects/TypeVariableImpl" => &["java/lang/reflect/TypeVariable"],
        "sun/reflect/generics/reflectiveObjects/WildcardTypeImpl" => &["java/lang/reflect/WildcardType"],
        "sun/reflect/generics/reflectiveObjects/GenericArrayTypeImpl" => &["java/lang/reflect/GenericArrayType"],
        "sun/reflect/annotation/AnnotatedTypeFactory$AnnotatedTypeBaseImpl" => &["java/lang/reflect/AnnotatedType"],
        "sun/reflect/annotation/AnnotatedTypeFactory$AnnotatedParameterizedTypeImpl" => &["java/lang/reflect/AnnotatedParameterizedType"],
        "sun/reflect/annotation/AnnotatedTypeFactory$AnnotatedTypeVariableImpl" => &["java/lang/reflect/AnnotatedTypeVariable"],
        "sun/reflect/annotation/AnnotatedTypeFactory$AnnotatedWildcardTypeImpl" => &["java/lang/reflect/AnnotatedWildcardType"],
        "sun/reflect/annotation/AnnotatedTypeFactory$AnnotatedArrayTypeImpl" => &["java/lang/reflect/AnnotatedArrayType"],
        "java/lang/reflect/AnnotatedParameterizedType" | "java/lang/reflect/AnnotatedTypeVariable" | "java/lang/reflect/AnnotatedWildcardType" | "java/lang/reflect/AnnotatedArrayType" => &["java/lang/reflect/AnnotatedType"],
        "java/lang/reflect/AnnotatedType" => &["java/lang/reflect/AnnotatedElement"],
        "java/lang/reflect/ParameterizedType" | "java/lang/reflect/TypeVariable" | "java/lang/reflect/WildcardType" | "java/lang/reflect/GenericArrayType" | "java/lang/Class" => &["java/lang/reflect/Type"],
        "java/lang/reflect/Field" | "java/lang/reflect/Method" | "java/lang/reflect/Constructor" => &["java/lang/reflect/AccessibleObject", "java/lang/reflect/Member"],
        "java/lang/reflect/AccessibleObject" => &["java/lang/reflect/AnnotatedElement"],
        _ => return None,
    })
}

pub fn type_text(found: &Type) -> String {
    match found {
        Type::Class(name) => type_name(name),
        Type::Parameterized { raw, args, owner } => {
            let base = match owner {
                Some(owner) => format!("{}${}", type_text(owner), raw.rsplit('$').next().unwrap_or(raw)),
                None => type_name(raw),
            };
            format!("{base}<{}>", args.iter().map(type_text).collect::<Vec<_>>().join(", "))
        }
        Type::Variable { name, .. } => name.clone(),
        Type::Wildcard { upper, lower } => match (lower.first(), upper.first()) {
            (Some(lower), _) => format!("? super {}", type_text(lower)),
            (None, Some(Type::Class(object))) if object == "java/lang/Object" => "?".to_owned(),
            (None, Some(upper)) => format!("? extends {}", type_text(upper)),
            _ => "?".to_owned(),
        },
        Type::Array(element) => format!("{}[]", type_text(element)),
    }
}

// ---- reading and writing through reflection ----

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

fn unboxed(rt: &Rt<'_>, value: &Value, descriptor: &str) -> JResult<Value> {
    if descriptor.starts_with('L') || descriptor.starts_with('[') {
        return Ok(value.clone());
    }
    let inner = value.r().and_then(|obj| obj.unboxed()).ok_or_else(|| rt.throwable("java/lang/IllegalArgumentException", Some("argument type mismatch".to_owned())))?;
    // Widening, as reflection allows (an Integer into a long field).
    Ok(match (descriptor, inner) {
        ("J", Value::I(number)) => Value::J(i64::from(number)),
        ("F", Value::I(number)) => Value::F(number as f32),
        ("D", Value::I(number)) => Value::D(f64::from(number)),
        ("D", Value::J(number)) => Value::D(number as f64),
        ("D", Value::F(number)) => Value::D(f64::from(number)),
        ("F", Value::J(number)) => Value::F(number as f32),
        (_, other) => other,
    })
}

fn field_get(rt: &mut Rt<'_>, field: &Member, target: &Value) -> JResult<Value> {
    if field.access & STATIC != 0 {
        rt.get_static(field.class, field.name, field.descriptor)
    } else {
        let target: Ref = target.r();
        if target.is_none() {
            return Err(rt.null_pointer());
        }
        rt.get_field(field.class, field.name, field.descriptor, &target)
    }
}

fn field_set(rt: &mut Rt<'_>, field: &Member, target: &Value, value: Value) -> JResult<()> {
    if field.access & STATIC != 0 {
        rt.put_static(field.class, field.name, value)
    } else {
        let target: Ref = target.r();
        if target.is_none() {
            return Err(rt.null_pointer());
        }
        rt.put_field(field.class, field.name, &target, value)
    }
}

fn method_invoke(rt: &mut Rt<'_>, method: &Member, target: &Value, arguments: &Value) -> JResult<Value> {
    let parameters = descriptor::parameters(method.descriptor);
    let given = match arguments.r() {
        Some(obj) => match &*obj.borrow() {
            Kind::Array(array) => array.values(),
            _ => Vec::new(),
        },
        None => Vec::new(),
    };
    if given.len() != parameters.len() {
        return Err(rt.throwable("java/lang/IllegalArgumentException", Some(format!("wrong number of arguments: {} expected: {}", given.len(), parameters.len()))));
    }
    let mut call_args = Vec::new();
    let is_static = method.access & STATIC != 0;
    if !is_static {
        if target.r().is_none() {
            return Err(rt.null_pointer());
        }
        call_args.push(target.clone());
    }
    for (value, parameter) in given.iter().zip(&parameters) {
        call_args.push(unboxed(rt, value, parameter)?);
    }
    let call = if is_static { Call::Static } else { Call::Virtual };
    let result = rt.invoke(call, method.class, method.name, method.descriptor, &call_args).map_err(|thrown| wrap_invocation(rt, thrown))?;
    let returned = method.descriptor.rsplit(')').next().unwrap_or("V");
    Ok(if returned == "V" { Value::null() } else { boxed(result, returned) })
}

/// Exceptions from reflectively called code arrive wrapped, as on the JVM.
fn wrap_invocation(rt: &mut Rt<'_>, thrown: crate::rt::Thrown) -> crate::rt::Thrown {
    let inner = thrown.0.clone();
    let message = format!("{:?}", inner.borrow());
    let _ = rt;
    crate::rt::Thrown(Obj::new(Kind::Throwable { class: "java/lang/reflect/InvocationTargetException".to_owned(), message: Some(message), cause: Some(inner) }))
}

fn construct(rt: &mut Rt<'_>, class: &'static str, descriptor: &'static str, arguments: &[Value]) -> JResult<Value> {
    if info(rt, class).is_some_and(|found| found.meta.access & (ABSTRACT | INTERFACE) != 0) {
        return Err(rt.throwable("java/lang/InstantiationException", Some(java_name(class))));
    }
    let made = rt.new_object(class)?;
    let mut call_args = vec![Value::R(made.clone())];
    for (value, parameter) in arguments.iter().zip(descriptor::parameters(descriptor)) {
        call_args.push(unboxed(rt, value, &parameter)?);
    }
    rt.invoke(Call::Special, class, "<init>", descriptor, &call_args).map_err(|thrown| wrap_invocation(rt, thrown))?;
    Ok(Value::R(made))
}

fn parameter_classes(descriptor: &str) -> Value {
    array_of("java/lang/Class", descriptor::parameters(descriptor).iter().map(|parameter| class_value(&class_of_descriptor(parameter))).collect())
}

/// The parameter descriptors a `getMethod(name, Class...)` call asks for.
fn wanted_parameters(value: Option<&Value>) -> Option<String> {
    let obj = value?.r()?;
    let items = match &*obj.borrow() {
        Kind::Array(array) => array.values(),
        _ => return None,
    };
    let mut out = String::from("(");
    for item in items {
        out.push_str(&descriptor_of_class(&class_name_of(&item)?));
    }
    out.push(')');
    Some(out)
}

fn no_such(rt: &Rt<'_>, class: &str, kind: &str, name: &str) -> crate::rt::Thrown {
    // The JVM names a missing field alone, and a missing method with its class.
    if kind.ends_with("NoSuchFieldException") {
        return rt.throwable(kind, Some(name.to_owned()));
    }
    rt.throwable(kind, Some(format!("{}.{name}", java_name(class))))
}

fn modifiers(access: u16, what: What) -> i32 {
    let mask: u16 = match what {
        What::Field => 0x00DF,
        What::Method => 0x0D3F,
        What::Constructor => 0x0007,
        _ => 0x0FFF,
    };
    i32::from(access & mask)
}

fn member_class(member: &Member) -> &'static str {
    match member.what {
        What::Field => "java/lang/reflect/Field",
        What::Method => "java/lang/reflect/Method",
        What::Constructor => "java/lang/reflect/Constructor",
        What::RecordComponent => "java/lang/reflect/RecordComponent",
        What::Parameter(_) => "java/lang/reflect/Parameter",
    }
}

pub fn class_name_of_member(member: &Member) -> &'static str {
    member_class(member)
}

fn member_text(member: &Member) -> String {
    let modifiers = modifier_text(modifiers(member.access, member.what));
    let prefix = if modifiers.is_empty() { String::new() } else { format!("{modifiers} ") };
    match member.what {
        What::Field => format!("{prefix}{} {}.{}", type_name(&class_of_descriptor(member.descriptor)), java_name(member.class), member.name),
        What::Method | What::Constructor => {
            let parameters: Vec<String> = descriptor::parameters(member.descriptor).iter().map(|parameter| type_name(&class_of_descriptor(parameter))).collect();
            if member.what == What::Constructor {
                format!("{prefix}{}({})", java_name(member.class), parameters.join(","))
            } else {
                let returned = type_name(&class_of_descriptor(member.descriptor.rsplit(')').next().unwrap_or("V")));
                format!("{prefix}{returned} {}.{}({})", java_name(member.class), member.name, parameters.join(","))
            }
        }
        What::RecordComponent => format!("{} {}", type_name(&class_of_descriptor(member.descriptor)), member.name),
        What::Parameter(index) => format!("{} arg{index}", type_name(&class_of_descriptor(member.descriptor))),
    }
}

fn modifier_text(modifiers: i32) -> String {
    let names = [(0x0001, "public"), (0x0004, "protected"), (0x0002, "private"), (0x0400, "abstract"), (0x0008, "static"), (0x0010, "final"), (0x0080, "transient"), (0x0040, "volatile"), (0x0020, "synchronized"), (0x0100, "native"), (0x0800, "strictfp"), (0x0200, "interface")];
    names.iter().filter(|(bit, _)| modifiers & bit != 0).map(|(_, name)| *name).collect::<Vec<_>>().join(" ")
}

// ---- the natives ----

pub fn method(owner: &str, name: &str, descriptor: &str) -> Option<Native> {
    match (owner, name) {
        ("java/lang/Class", _) => class_method(name, descriptor),
        ("java/lang/reflect/Field" | "java/lang/reflect/Method" | "java/lang/reflect/Constructor" | "java/lang/reflect/AccessibleObject" | "java/lang/reflect/Executable" | "java/lang/reflect/Member" | "java/lang/reflect/RecordComponent" | "java/lang/reflect/Parameter" | "java/lang/reflect/AnnotatedElement", _) => member_method(name, descriptor),
        ("java/lang/reflect/Modifier", _) => modifier_method(name),
        (owner, _) if owner.starts_with("java/lang/reflect/Annotated") && owner != "java/lang/reflect/AnnotatedElement" || owner.starts_with("sun/reflect/annotation/AnnotatedTypeFactory") => annotated_method(name),
        ("java/lang/reflect/Array", _) => array_method(name),
        ("java/lang/reflect/Proxy", _) => proxy_method(name),
        ("java/lang/reflect/Type" | "java/lang/reflect/ParameterizedType" | "java/lang/reflect/TypeVariable" | "java/lang/reflect/WildcardType" | "java/lang/reflect/GenericArrayType" | "sun/reflect/generics/reflectiveObjects/ParameterizedTypeImpl" | "sun/reflect/generics/reflectiveObjects/TypeVariableImpl" | "sun/reflect/generics/reflectiveObjects/WildcardTypeImpl" | "sun/reflect/generics/reflectiveObjects/GenericArrayTypeImpl", _) => type_method(name),
        _ => None,
    }
}

#[allow(clippy::too_many_lines)]
fn class_method(name: &str, descriptor: &str) -> Option<Native> {
    let native: Native = match name {
        "forName" => |rt, _, args| {
            let name = arg_str(args, 0).ok_or_else(|| rt.null_pointer())?;
            let class = name.replace('.', "/");
            if !class_exists(rt, &class) {
                return Err(rt.throwable("java/lang/ClassNotFoundException", Some(name)));
            }
            if info(rt, &class).is_some() && args.get(1).is_none_or(Value::z) {
                rt.init(crate::mc::leak(class.clone()))?;
            }
            Ok(class_value(&class))
        },
        "getName" => |rt, _, args| {
            let class = this_class(rt, args)?;
            Ok(string(java_name(&class)))
        },
        "getTypeName" | "getCanonicalName" => |rt, _, args| {
            let class = this_class(rt, args)?;
            Ok(string(type_name(&class).replace('$', ".")))
        },
        "getSimpleName" => |rt, _, args| {
            let class = this_class(rt, args)?;
            let name = type_name(&class);
            let simple = name.rsplit('.').next().unwrap_or(&name);
            let simple = simple.rsplit('$').next().unwrap_or(simple);
            // Anonymous classes (`Outer$1`) have an empty simple name.
            Ok(string(if simple.chars().all(|c| c.is_ascii_digit()) && !simple.is_empty() { "" } else { simple }))
        },
        "getPackageName" => |rt, _, args| {
            let class = this_class(rt, args)?;
            Ok(string(class.rsplit_once('/').map_or(String::new(), |(package, _)| java_name(package))))
        },
        "getPackage" => |rt, _, args| {
            let class = this_class(rt, args)?;
            Ok(Value::of(Obj::new(Kind::Str(class.rsplit_once('/').map_or(String::new(), |(package, _)| java_name(package))))))
        },
        "toString" => |rt, _, args| {
            let class = this_class(rt, args)?;
            Ok(string(class_text(rt, &class)))
        },
        "hashCode" => |rt, _, args| Ok(Value::I(jdk::string_hash(&this_class(rt, args)?))),
        "equals" => |_, _, args| Ok(boolean(class_name_of(&args[0]) == class_name_of(&args[1]))),
        "getModifiers" => |rt, _, args| {
            let class = this_class(rt, args)?;
            Ok(Value::I(i32::from(class_access(rt, &class) & 0x0E1F)))
        },
        "getSuperclass" => |rt, _, args| {
            let class = this_class(rt, args)?;
            if class == "java/lang/Object" || is_primitive(&class) || class_access(rt, &class) & INTERFACE != 0 {
                return Ok(Value::null());
            }
            if class.starts_with('[') {
                return Ok(class_value("java/lang/Object"));
            }
            Ok(match info(rt, &class) {
                Some(found) => class_value(found.super_name),
                None => match crate::jdk_classes::find(&class) {
                    Some(known) => class_value(known.super_name),
                    None => class_value(jdk::supertypes(&class).first().copied().unwrap_or("java/lang/Object")),
                },
            })
        },
        "getInterfaces" => |rt, _, args| {
            let class = this_class(rt, args)?;
            let interfaces: Vec<Value> = match info(rt, &class) {
                Some(found) => found.interfaces.iter().map(|name| class_value(name)).collect(),
                None => crate::jdk_classes::find(&class).map(|known| known.interfaces.iter().map(|name| class_value(name)).collect()).unwrap_or_default(),
            };
            Ok(array_of("java/lang/Class", interfaces))
        },
        "getGenericSuperclass" => |rt, _, args| {
            let class = this_class(rt, args)?;
            let Some(found) = info(rt, &class) else {
                if let Some(known) = crate::jdk_classes::find(&class) {
                    if known.access & INTERFACE != 0 {
                        return Ok(Value::null());
                    }
                    return Ok(match known.signature {
                        Some(signature) => type_value(class_signature(signature, &class).1),
                        None => class_value(known.super_name),
                    });
                }
                return Ok(if class == "java/lang/Object" { Value::null() } else { class_value("java/lang/Object") });
            };
            if found.is_interface {
                return Ok(Value::null());
            }
            Ok(match found.meta.signature {
                Some(signature) => type_value(class_signature(signature, &class).1),
                None => class_value(found.super_name),
            })
        },
        "getGenericInterfaces" => |rt, _, args| {
            let class = this_class(rt, args)?;
            let Some(found) = info(rt, &class) else {
                return Ok(match crate::jdk_classes::find(&class) {
                    Some(known) => match known.signature {
                        Some(signature) => types_array(class_signature(signature, &class).2),
                        None => types_array(known.interfaces.iter().map(|name| Type::Class((*name).to_owned())).collect()),
                    },
                    None => types_array(Vec::new()),
                });
            };
            Ok(match found.meta.signature {
                Some(signature) => types_array(class_signature(signature, &class).2),
                None => types_array(found.interfaces.iter().map(|name| Type::Class((*name).to_owned())).collect()),
            })
        },
        "getAnnotatedSuperclass" => |rt, _, args| {
            let class = this_class(rt, args)?;
            let superclass = match info(rt, &class) {
                Some(found) if found.is_interface => return Ok(Value::null()),
                Some(found) => match found.meta.signature {
                    Some(signature) => class_signature(signature, &class).1,
                    None => Type::Class(found.super_name.to_owned()),
                },
                None if class == "java/lang/Object" || is_primitive(&class) => return Ok(Value::null()),
                None => match crate::jdk_classes::find(&class) {
                    Some(known) if known.access & INTERFACE != 0 => return Ok(Value::null()),
                    Some(known) => known.signature.map_or_else(|| Type::Class(known.super_name.to_owned()), |signature| class_signature(signature, &class).1),
                    None => Type::Class("java/lang/Object".to_owned()),
                },
            };
            Ok(annotated_value(superclass))
        },
        "getAnnotatedInterfaces" => |rt, _, args| {
            let class = this_class(rt, args)?;
            let interfaces = match info(rt, &class) {
                Some(found) => match found.meta.signature {
                    Some(signature) => class_signature(signature, &class).2,
                    None => found.interfaces.iter().map(|name| Type::Class((*name).to_owned())).collect(),
                },
                None => match crate::jdk_classes::find(&class) {
                    Some(known) => known.signature.map_or_else(|| known.interfaces.iter().map(|name| Type::Class((*name).to_owned())).collect(), |signature| class_signature(signature, &class).2),
                    None => Vec::new(),
                },
            };
            Ok(annotated_array(interfaces))
        },
        "getTypeParameters" => |rt, _, args| {
            let class = this_class(rt, args)?;
            let signature = match info(rt, &class) {
                Some(found) => found.meta.signature,
                None => crate::jdk_classes::find(&class).and_then(|known| known.signature),
            };
            let parameters = signature.map(|signature| class_signature(signature, &class).0).unwrap_or_default();
            Ok(array_of("java/lang/reflect/TypeVariable", parameters.into_iter().map(type_value).collect()))
        },
        "isInterface" => |rt, _, args| {
            let class = this_class(rt, args)?;
            Ok(boolean(class_access(rt, &class) & INTERFACE != 0))
        },
        "isAnnotation" => |rt, _, args| {
            let class = this_class(rt, args)?;
            Ok(boolean(class_access(rt, &class) & ANNOTATION != 0))
        },
        "isEnum" => |rt, _, args| {
            let class = this_class(rt, args)?;
            Ok(boolean(info(rt, &class).is_some_and(|found| found.meta.access & ENUM != 0 && found.super_name == "java/lang/Enum")))
        },
        "isRecord" => |rt, _, args| {
            let class = this_class(rt, args)?;
            Ok(boolean(info(rt, &class).is_some_and(|found| found.super_name == "java/lang/Record")))
        },
        "isSynthetic" => |rt, _, args| {
            let class = this_class(rt, args)?;
            Ok(boolean(class_access(rt, &class) & SYNTHETIC != 0))
        },
        "isAnonymousClass" => |rt, _, args| {
            let class = this_class(rt, args)?;
            Ok(boolean(class.rsplit('$').next().is_some_and(|tail| class.contains('$') && tail.chars().all(|c| c.is_ascii_digit()))))
        },
        "isMemberClass" => |rt, _, args| {
            let class = this_class(rt, args)?;
            Ok(boolean(class.rsplit('$').next().is_some_and(|tail| class.contains('$') && !tail.chars().all(|c| c.is_ascii_digit()))))
        },
        "isLocalClass" | "isHidden" | "isSealed" => |_, _, _| Ok(boolean(false)),
        "isArray" => |rt, _, args| Ok(boolean(this_class(rt, args)?.starts_with('['))),
        "isPrimitive" => |rt, _, args| Ok(boolean(is_primitive(&this_class(rt, args)?))),
        "getComponentType" | "componentType" => |rt, _, args| {
            let class = this_class(rt, args)?;
            Ok(class.strip_prefix('[').map_or_else(Value::null, |element| class_value(&class_of_descriptor(element))))
        },
        "arrayType" => |rt, _, args| Ok(class_value(&format!("[{}", descriptor_of_class(&this_class(rt, args)?)))),
        "descriptorString" => |rt, _, args| Ok(string(descriptor_of_class(&this_class(rt, args)?))),
        "getEnclosingClass" | "getDeclaringClass" | "getNestHost" => |rt, _, args| {
            let class = this_class(rt, args)?;
            Ok(class.rsplit_once('$').map_or_else(Value::null, |(outer, _)| class_value(outer)))
        },
        "isInstance" => |rt, _, args| {
            let class = this_class(rt, args)?;
            Ok(boolean(instance_of_class(rt, &args[1], &class)))
        },
        "asSubclass" => |rt, _, args| {
            let class = this_class(rt, args)?;
            let wanted = class_name_of(&args[1]).ok_or_else(|| rt.null_pointer())?;
            if !rt.is_subclass(&class, &wanted) {
                return Err(rt.throwable("java/lang/ClassCastException", Some(format!("class {} cannot be cast to {}", java_name(&class), java_name(&wanted)))));
            }
            Ok(args[0].clone())
        },
        "cast" => |rt, _, args| {
            let class = this_class(rt, args)?;
            if args[1].r().is_some() && !instance_of_class(rt, &args[1], &class) {
                let actual = args[1].r().map(|obj| rt.class_name(&obj)).unwrap_or_default();
                return Err(rt.throwable("java/lang/ClassCastException", Some(format!("Cannot cast {} to {}", java_name(&actual), java_name(&class)))));
            }
            Ok(args[1].clone())
        },
        "isAssignableFrom" => |rt, _, args| {
            let target = this_class(rt, args)?;
            let source = class_name_of(&args[1]).ok_or_else(|| rt.null_pointer())?;
            if is_primitive(&target) || is_primitive(&source) {
                return Ok(boolean(target == source));
            }
            Ok(boolean(rt.is_subclass(&source, &target)))
        },
        "getDeclaredFields" => |rt, _, args| list_fields(rt, args, true),
        "getFields" => |rt, _, args| list_fields(rt, args, false),
        "getDeclaredField" => |rt, _, args| find_field(rt, args, true),
        "getField" => |rt, _, args| find_field(rt, args, false),
        "getDeclaredMethods" => |rt, _, args| list_methods(rt, args, true),
        "getMethods" => |rt, _, args| list_methods(rt, args, false),
        "getDeclaredMethod" => |rt, _, args| find_method(rt, args, true),
        "getMethod" => |rt, _, args| find_method(rt, args, false),
        "getDeclaredConstructors" => |rt, _, args| list_constructors(rt, args, true),
        "getConstructors" => |rt, _, args| list_constructors(rt, args, false),
        "getDeclaredConstructor" | "getConstructor" => |rt, _, args| {
            let class = this_class(rt, args)?;
            let parameters = wanted_parameters(args.get(1)).unwrap_or_else(|| "()".to_owned());
            let found = methods(rt, &class, true, true).into_iter().find(|constructor| constructor.descriptor == format!("{parameters}V"));
            match found {
                Some(constructor) => Ok(member_value(constructor)),
                // Classes outside the mods: a stand-in that constructs through the bridge.
                None if info(rt, &class).is_none() && !is_primitive(&class) => Ok(member_value(Member { class: crate::mc::leak(class), name: "<init>", descriptor: crate::mc::leak(format!("{parameters}V")), access: PUBLIC, signature: None, annotations: &[], what: What::Constructor })),
                None => Err(no_such(rt, &class, "java/lang/NoSuchMethodException", &format!("<init>{parameters}"))),
            }
        },
        "newInstance" => |rt, _, args| {
            let class = this_class(rt, args)?;
            construct(rt, crate::mc::leak(class), "()V", &[])
        },
        "getEnumConstants" => |rt, _, args| {
            let class = this_class(rt, args)?;
            let Some(found) = info(rt, &class) else {
                return Ok(Value::null());
            };
            if found.super_name != "java/lang/Enum" {
                return Ok(Value::null());
            }
            let mut constants = Vec::new();
            for field in found.fields {
                if field.meta.access & ENUM != 0 {
                    constants.push(rt.get_static(found.name, field.name, field.descriptor)?);
                }
            }
            Ok(array_of(found.name, constants))
        },
        "getRecordComponents" => |rt, _, args| {
            let class = this_class(rt, args)?;
            let Some(found) = info(rt, &class).filter(|found| found.super_name == "java/lang/Record") else {
                return Ok(Value::null());
            };
            let components: Vec<Value> = found
                .record
                .iter()
                .map(|(name, descriptor, signature)| {
                    let annotations = found.fields.iter().find(|field| field.name == *name).map_or(&[][..], |field| field.meta.annotations);
                    member_value(Member { class: found.name, name, descriptor, access: PUBLIC, signature: *signature, annotations, what: What::RecordComponent })
                })
                .collect();
            Ok(array_of("java/lang/reflect/RecordComponent", components))
        },
        "getAnnotation" | "getDeclaredAnnotation" => |rt, _, args| {
            let class = this_class(rt, args)?;
            let wanted = class_name_of(&args[1]).ok_or_else(|| rt.null_pointer())?;
            let annotations = info(rt, &class).map_or(&[][..], |found| found.meta.annotations);
            Ok(find_annotation(annotations, &wanted).map_or_else(Value::null, annotation_value))
        },
        "isAnnotationPresent" => |rt, _, args| {
            let class = this_class(rt, args)?;
            let wanted = class_name_of(&args[1]).ok_or_else(|| rt.null_pointer())?;
            let annotations = info(rt, &class).map_or(&[][..], |found| found.meta.annotations);
            Ok(boolean(find_annotation(annotations, &wanted).is_some()))
        },
        "getAnnotations" | "getDeclaredAnnotations" => |rt, _, args| {
            let class = this_class(rt, args)?;
            Ok(annotations_array(info(rt, &class).map_or(&[][..], |found| found.meta.annotations)))
        },
        "getAnnotationsByType" | "getDeclaredAnnotationsByType" => |rt, _, args| {
            let class = this_class(rt, args)?;
            let wanted = class_name_of(&args[1]).ok_or_else(|| rt.null_pointer())?;
            let annotations = info(rt, &class).map_or(&[][..], |found| found.meta.annotations);
            let wanted = format!("L{wanted};");
            Ok(array_of("java/lang/annotation/Annotation", annotations.iter().filter(|annotation| annotation.descriptor == wanted).map(annotation_value).collect()))
        },
        "desiredAssertionStatus" => |_, _, _| Ok(boolean(false)),
        "getClassLoader" => |_, _, _| Ok(Value::of(Obj::new(Kind::Opaque("java/lang/ClassLoader".to_owned())))),
        "getProtectionDomain" | "getModule" => |_, _, _| Ok(Value::of(Obj::new(Kind::Opaque("java/lang/Module".to_owned())))),
        _ => return None,
    };
    let _ = descriptor;
    Some(native)
}

fn list_fields(rt: &mut Rt<'_>, args: &[Value], declared: bool) -> JResult<Value> {
    let class = this_class(rt, args)?;
    Ok(array_of("java/lang/reflect/Field", fields(rt, &class, declared).into_iter().map(member_value).collect()))
}

fn find_field(rt: &mut Rt<'_>, args: &[Value], declared: bool) -> JResult<Value> {
    let class = this_class(rt, args)?;
    let wanted = arg_str(args, 1).ok_or_else(|| rt.null_pointer())?;
    fields(rt, &class, declared).into_iter().find(|field| field.name == wanted).map(member_value).ok_or_else(|| no_such(rt, &class, "java/lang/NoSuchFieldException", &wanted))
}

fn list_methods(rt: &mut Rt<'_>, args: &[Value], declared: bool) -> JResult<Value> {
    let class = this_class(rt, args)?;
    Ok(array_of("java/lang/reflect/Method", methods(rt, &class, declared, false).into_iter().filter(|method| declared || method.access & SYNTHETIC == 0).map(member_value).collect()))
}

fn find_method(rt: &mut Rt<'_>, args: &[Value], declared: bool) -> JResult<Value> {
    let class = this_class(rt, args)?;
    let wanted = arg_str(args, 1).ok_or_else(|| rt.null_pointer())?;
    let parameters = wanted_parameters(args.get(2)).unwrap_or_else(|| "()".to_owned());
    methods(rt, &class, declared, false)
        .into_iter()
        .find(|method| method.name == wanted && method.descriptor.starts_with(&parameters))
        .map(member_value)
        .ok_or_else(|| no_such(rt, &class, "java/lang/NoSuchMethodException", &format!("{wanted}{parameters}")))
}

fn list_constructors(rt: &mut Rt<'_>, args: &[Value], declared: bool) -> JResult<Value> {
    let class = this_class(rt, args)?;
    Ok(array_of("java/lang/reflect/Constructor", methods(rt, &class, true, true).into_iter().filter(|constructor| declared || constructor.access & PUBLIC != 0).map(member_value).collect()))
}

fn instance_of_class(rt: &Rt<'_>, value: &Value, class: &str) -> bool {
    if is_primitive(class) {
        return false;
    }
    rt.instance_of(&value.r(), class)
}

#[allow(clippy::too_many_lines)]
fn member_method(name: &str, descriptor: &str) -> Option<Native> {
    let native: Native = match name {
        "getName" => |rt, _, args| {
            let member = member_of(rt, &args[0])?;
            Ok(string(match member.what {
                What::Constructor => java_name(member.class),
                What::Parameter(index) => format!("arg{index}"),
                _ => member.name.to_owned(),
            }))
        },
        "getType" | "getReturnType" => |rt, _, args| {
            let member = member_of(rt, &args[0])?;
            let descriptor = match member.what {
                What::Method | What::Constructor => member.descriptor.rsplit(')').next().unwrap_or("V"),
                _ => member.descriptor,
            };
            Ok(class_value(&class_of_descriptor(descriptor)))
        },
        "getGenericType" | "getGenericReturnType" | "getParameterizedType" => |rt, _, args| {
            let member = member_of(rt, &args[0])?;
            Ok(match (member.what, member.signature) {
                (What::Method, Some(signature)) => type_value(method_signature(signature, member.class).2),
                (What::Field | What::RecordComponent, Some(signature)) => type_value(field_signature(signature, member.class)),
                (What::Method | What::Constructor, None) => class_value(&class_of_descriptor(member.descriptor.rsplit(')').next().unwrap_or("V"))),
                _ => class_value(&class_of_descriptor(member.descriptor)),
            })
        },
        "getAnnotatedType" | "getAnnotatedReturnType" => |rt, _, args| {
            let member = member_of(rt, &args[0])?;
            Ok(annotated_value(match (member.what, member.signature) {
                (What::Method, Some(signature)) => method_signature(signature, member.class).2,
                (What::Field | What::RecordComponent, Some(signature)) => field_signature(signature, member.class),
                (What::Method | What::Constructor, None) => Type::Class(class_of_descriptor(member.descriptor.rsplit(')').next().unwrap_or("V"))),
                _ => Type::Class(class_of_descriptor(member.descriptor)),
            }))
        },
        "getAnnotatedParameterTypes" => |rt, _, args| {
            let member = member_of(rt, &args[0])?;
            Ok(annotated_array(match member.signature {
                Some(signature) => method_signature(signature, member.class).1,
                None => descriptor::parameters(member.descriptor).iter().map(|parameter| Type::Class(class_of_descriptor(parameter))).collect(),
            }))
        },
        "getAnnotatedReceiverType" => |rt, _, args| Ok(annotated_value(Type::Class(member_of(rt, &args[0])?.class.to_owned()))),
        "getAnnotatedExceptionTypes" => |_, _, _| Ok(annotated_array(Vec::new())),
        "getParameterTypes" => |rt, _, args| Ok(parameter_classes(member_of(rt, &args[0])?.descriptor)),
        "getParameterCount" => |rt, _, args| Ok(Value::I(descriptor::parameters(member_of(rt, &args[0])?.descriptor).len() as i32)),
        "getGenericParameterTypes" => |rt, _, args| {
            let member = member_of(rt, &args[0])?;
            Ok(match member.signature {
                Some(signature) => types_array(method_signature(signature, member.class).1),
                None => types_array(descriptor::parameters(member.descriptor).iter().map(|parameter| Type::Class(class_of_descriptor(parameter))).collect()),
            })
        },
        "getParameters" => |rt, _, args| {
            let member = member_of(rt, &args[0])?;
            let parameters: Vec<Value> = descriptor::parameters(member.descriptor)
                .iter()
                .enumerate()
                .map(|(index, parameter)| member_value(Member { descriptor: crate::mc::leak(parameter.to_string()), annotations: &[], signature: None, what: What::Parameter(index), ..member.clone() }))
                .collect();
            Ok(array_of("java/lang/reflect/Parameter", parameters))
        },
        "getExceptionTypes" | "getGenericExceptionTypes" => |_, _, _| Ok(array_of("java/lang/Class", Vec::new())),
        "getModifiers" => |rt, _, args| {
            let member = member_of(rt, &args[0])?;
            Ok(Value::I(modifiers(member.access, member.what)))
        },
        "getDeclaringClass" | "getDeclaringRecord" => |rt, _, args| Ok(class_value(member_of(rt, &args[0])?.class)),
        "getAccessor" => |rt, _, args| {
            let member = member_of(rt, &args[0])?;
            let found = methods(rt, member.class, true, false).into_iter().find(|method| method.name == member.name && method.descriptor == format!("(){}", member.descriptor));
            Ok(found.map_or_else(Value::null, member_value))
        },
        "isSynthetic" => |rt, _, args| Ok(boolean(member_of(rt, &args[0])?.access & SYNTHETIC != 0)),
        "isEnumConstant" => |rt, _, args| Ok(boolean(member_of(rt, &args[0])?.access & ENUM != 0)),
        "isVarArgs" => |rt, _, args| Ok(boolean(member_of(rt, &args[0])?.access & VARARGS != 0)),
        "isDefault" => |rt, _, args| {
            let member = member_of(rt, &args[0])?;
            Ok(boolean(member.access & (ABSTRACT | STATIC) == 0 && info(rt, member.class).is_some_and(|found| found.is_interface)))
        },
        "isBridge" => |_, _, _| Ok(boolean(false)),
        "isNamePresent" => |_, _, _| Ok(boolean(false)),
        "setAccessible" => |_, _, _| Ok(Value::Void),
        "trySetAccessible" | "canAccess" | "isAccessible" => |_, _, _| Ok(boolean(true)),
        "get" => |rt, _, args| {
            let field = member_of(rt, &args[0])?;
            let value = field_get(rt, &field, &args[1])?;
            Ok(boxed(value, field.descriptor))
        },
        "getInt" | "getLong" | "getBoolean" | "getDouble" | "getFloat" | "getShort" | "getByte" | "getChar" => |rt, _, args| {
            let field = member_of(rt, &args[0])?;
            field_get(rt, &field, &args[1])
        },
        "set" => |rt, _, args| {
            let field = member_of(rt, &args[0])?;
            let value = unboxed(rt, &args[2], field.descriptor)?;
            field_set(rt, &field, &args[1], value)?;
            Ok(Value::Void)
        },
        "setInt" | "setLong" | "setBoolean" | "setDouble" | "setFloat" | "setShort" | "setByte" | "setChar" => |rt, _, args| {
            let field = member_of(rt, &args[0])?;
            field_set(rt, &field, &args[1], args[2].clone())?;
            Ok(Value::Void)
        },
        "invoke" => |rt, _, args| {
            let method = member_of(rt, &args[0])?;
            method_invoke(rt, &method, &args[1], args.get(2).unwrap_or(&Value::null()))
        },
        "newInstance" => |rt, _, args| {
            let constructor = member_of(rt, &args[0])?;
            let given = match args.get(1).and_then(Value::r) {
                Some(obj) => match &*obj.borrow() {
                    Kind::Array(array) => array.values(),
                    _ => Vec::new(),
                },
                None => Vec::new(),
            };
            construct(rt, constructor.class, constructor.descriptor, &given)
        },
        "getAnnotation" | "getDeclaredAnnotation" => |rt, _, args| {
            let member = member_of(rt, &args[0])?;
            let wanted = class_name_of(&args[1]).ok_or_else(|| rt.null_pointer())?;
            Ok(find_annotation(member.annotations, &wanted).map_or_else(Value::null, annotation_value))
        },
        "isAnnotationPresent" => |rt, _, args| {
            let member = member_of(rt, &args[0])?;
            let wanted = class_name_of(&args[1]).ok_or_else(|| rt.null_pointer())?;
            Ok(boolean(find_annotation(member.annotations, &wanted).is_some()))
        },
        "getAnnotations" | "getDeclaredAnnotations" => |rt, _, args| Ok(annotations_array(member_of(rt, &args[0])?.annotations)),
        "getAnnotationsByType" | "getDeclaredAnnotationsByType" => |rt, _, args| {
            let member = member_of(rt, &args[0])?;
            let wanted = format!("L{};", class_name_of(&args[1]).ok_or_else(|| rt.null_pointer())?);
            Ok(array_of("java/lang/annotation/Annotation", member.annotations.iter().filter(|annotation| annotation.descriptor == wanted).map(annotation_value).collect()))
        },
        "getParameterAnnotations" => |rt, _, args| {
            let member = member_of(rt, &args[0])?;
            let count = descriptor::parameters(member.descriptor).len();
            Ok(array_of("[Ljava/lang/annotation/Annotation;", (0..count).map(|_| annotations_array(&[])).collect()))
        },
        "toString" | "toGenericString" => |rt, _, args| Ok(string(member_text(&member_of(rt, &args[0])?))),
        "equals" => |rt, _, args| {
            let member = member_of(rt, &args[0])?;
            let other = member_of(rt, &args[1]).ok();
            Ok(boolean(other.is_some_and(|other| other.class == member.class && other.name == member.name && other.descriptor == member.descriptor && other.what == member.what)))
        },
        "hashCode" => |rt, _, args| {
            let member = member_of(rt, &args[0])?;
            Ok(Value::I(jdk::string_hash(member.class) ^ jdk::string_hash(member.name)))
        },
        _ => return None,
    };
    let _ = descriptor;
    Some(native)
}

fn modifier_method(name: &str) -> Option<Native> {
    let native: Native = match name {
        "isPublic" => |_, _, args| Ok(boolean(args[0].i() & 0x0001 != 0)),
        "isPrivate" => |_, _, args| Ok(boolean(args[0].i() & 0x0002 != 0)),
        "isProtected" => |_, _, args| Ok(boolean(args[0].i() & 0x0004 != 0)),
        "isStatic" => |_, _, args| Ok(boolean(args[0].i() & 0x0008 != 0)),
        "isFinal" => |_, _, args| Ok(boolean(args[0].i() & 0x0010 != 0)),
        "isSynchronized" => |_, _, args| Ok(boolean(args[0].i() & 0x0020 != 0)),
        "isVolatile" => |_, _, args| Ok(boolean(args[0].i() & 0x0040 != 0)),
        "isTransient" => |_, _, args| Ok(boolean(args[0].i() & 0x0080 != 0)),
        "isNative" => |_, _, args| Ok(boolean(args[0].i() & 0x0100 != 0)),
        "isInterface" => |_, _, args| Ok(boolean(args[0].i() & 0x0200 != 0)),
        "isAbstract" => |_, _, args| Ok(boolean(args[0].i() & 0x0400 != 0)),
        "isStrict" => |_, _, args| Ok(boolean(args[0].i() & 0x0800 != 0)),
        "toString" => |_, _, args| Ok(string(modifier_text(args[0].i()))),
        _ => return None,
    };
    Some(native)
}

fn array_method(name: &str) -> Option<Native> {
    let native: Native = match name {
        "newInstance" => |rt, _, args| {
            let element = class_name_of(&args[0]).ok_or_else(|| rt.null_pointer())?;
            let length = args[1].i();
            let made = match element.as_str() {
                "int" | "short" | "byte" | "char" | "boolean" | "long" | "float" | "double" => rt.new_array(descriptor_of_class(&element).as_bytes()[0], length)?,
                _ => rt.new_ref_array(&element, length)?,
            };
            Ok(Value::R(made))
        },
        "getLength" => |rt, _, args| {
            let obj = args[0].r().ok_or_else(|| rt.null_pointer())?;
            let length = match &*obj.borrow() {
                Kind::Array(array) => array.len(),
                _ => return Err(rt.throwable("java/lang/IllegalArgumentException", Some("Argument is not an array".to_owned()))),
            };
            Ok(Value::I(length as i32))
        },
        "get" => |rt, _, args| {
            let obj = args[0].r().ok_or_else(|| rt.null_pointer())?;
            let index = args[1].i();
            let values = match &*obj.borrow() {
                Kind::Array(array) => (array.values(), array.element_descriptor()),
                _ => return Err(rt.throwable("java/lang/IllegalArgumentException", Some("Argument is not an array".to_owned()))),
            };
            let value = usize::try_from(index).ok().and_then(|index| values.0.get(index).cloned()).ok_or_else(|| rt.throwable("java/lang/ArrayIndexOutOfBoundsException", Some(index.to_string())))?;
            Ok(boxed(value, &values.1))
        },
        "set" => |rt, _, args| {
            let obj = args[0].r().ok_or_else(|| rt.null_pointer())?;
            let element = match &*obj.borrow() {
                Kind::Array(array) => array.element_descriptor(),
                _ => return Err(rt.throwable("java/lang/IllegalArgumentException", Some("Argument is not an array".to_owned()))),
            };
            let value = unboxed(rt, &args[2], &element)?;
            rt.array_store(&args[0].r(), args[1].i(), value)?;
            Ok(Value::Void)
        },
        _ => return None,
    };
    Some(native)
}

fn type_method(name: &str) -> Option<Native> {
    let native: Native = match name {
        "getRawType" => |rt, _, args| match type_of(rt, &args[0])? {
            Type::Parameterized { raw, .. } => Ok(class_value(&raw)),
            other => Ok(type_value(other)),
        },
        "getActualTypeArguments" => |rt, _, args| match type_of(rt, &args[0])? {
            Type::Parameterized { args, .. } => Ok(types_array(args)),
            _ => Ok(types_array(Vec::new())),
        },
        "getOwnerType" => |rt, _, args| match type_of(rt, &args[0])? {
            Type::Parameterized { owner: Some(owner), .. } => Ok(type_value(*owner)),
            Type::Parameterized { raw, .. } => Ok(raw.rsplit_once('$').map_or_else(Value::null, |(outer, _)| class_value(outer))),
            _ => Ok(Value::null()),
        },
        "getName" => |rt, _, args| match type_of(rt, &args[0])? {
            Type::Variable { name, .. } => Ok(string(name)),
            other => Ok(string(type_text(&other))),
        },
        "getBounds" => |rt, _, args| match type_of(rt, &args[0])? {
            Type::Variable { bounds, .. } => Ok(types_array(bounds)),
            _ => Ok(types_array(Vec::new())),
        },
        "getAnnotations" | "getDeclaredAnnotations" | "getAnnotationsByType" | "getDeclaredAnnotationsByType" => |_, _, _| Ok(annotations_array(&[])),
        "getAnnotation" | "getDeclaredAnnotation" => |_, _, _| Ok(Value::null()),
        "isAnnotationPresent" => |_, _, _| Ok(boolean(false)),
        "getAnnotatedBounds" => |rt, _, args| match type_of(rt, &args[0])? {
            Type::Variable { bounds, .. } => Ok(annotated_array(bounds)),
            _ => Ok(annotated_array(Vec::new())),
        },
        "getGenericDeclaration" => |rt, _, args| match type_of(rt, &args[0])? {
            Type::Variable { owner, .. } => Ok(class_value(&owner)),
            _ => Ok(Value::null()),
        },
        "getUpperBounds" => |rt, _, args| match type_of(rt, &args[0])? {
            Type::Wildcard { upper, .. } => Ok(types_array(upper)),
            _ => Ok(types_array(Vec::new())),
        },
        "getLowerBounds" => |rt, _, args| match type_of(rt, &args[0])? {
            Type::Wildcard { lower, .. } => Ok(types_array(lower)),
            _ => Ok(types_array(Vec::new())),
        },
        "getGenericComponentType" => |rt, _, args| match type_of(rt, &args[0])? {
            Type::Array(element) => Ok(type_value(*element)),
            _ => Ok(Value::null()),
        },
        "getTypeName" | "toString" => |rt, _, args| Ok(string(type_text(&type_of(rt, &args[0])?))),
        "equals" => |rt, _, args| {
            let this = type_of(rt, &args[0])?;
            Ok(boolean(type_of(rt, &args[1]).is_ok_and(|other| other == this)))
        },
        "hashCode" => |rt, _, args| Ok(Value::I(jdk::string_hash(&type_text(&type_of(rt, &args[0])?)))),
        _ => return None,
    };
    Some(native)
}

// ---- java.lang.reflect.Proxy ----

fn proxy_method(name: &str) -> Option<Native> {
    let native: Native = match name {
        "newProxyInstance" => |rt, _, args| {
            let handler = args.get(2).and_then(Value::r).ok_or_else(|| rt.null_pointer())?;
            let interfaces = match args.get(1).and_then(Value::r) {
                Some(obj) => match &*obj.borrow() {
                    Kind::Array(array) => array.values().iter().filter_map(class_name_of).collect(),
                    _ => Vec::new(),
                },
                None => return Err(rt.null_pointer()),
            };
            Ok(Value::of(Obj::new(Kind::Proxy(interfaces, handler))))
        },
        "getInvocationHandler" => |rt, _, args| {
            let obj = args.first().and_then(Value::r).ok_or_else(|| rt.null_pointer())?;
            match &*obj.borrow() {
                Kind::Proxy(_, handler) => Ok(Value::of(handler.clone())),
                _ => Err(rt.throwable("java/lang/IllegalArgumentException", Some("not a proxy instance".to_owned()))),
            }
        },
        "isProxyClass" => |_, _, args| Ok(boolean(class_name_of(&args[0]).is_some_and(|name| name.starts_with("jdk/proxy/$Proxy")))),
        _ => return None,
    };
    Some(native)
}

/// A call on a proxy: the handler's `invoke(proxy, method, arguments)` answers it, with primitive arguments boxed
/// and the result unboxed to what the method returns.
pub fn proxy_call(rt: &mut Rt<'_>, interfaces: &[String], handler: &Obj, owner: &'static str, name: &'static str, descriptor: &'static str, args: &[Value]) -> JResult<Value> {
    // The method as declared by one of the proxy's interfaces (or by Object, for equals, hashCode and toString).
    let declared = interfaces
        .iter()
        .find_map(|interface| rt.find_method(interface, name, descriptor))
        .or_else(|| interfaces.iter().find_map(|interface| interface_method_named(rt, interface, name, descriptor)));
    let class = declared
        .and_then(|method| interfaces.iter().find(|interface| rt.state.class(interface).is_some_and(|info| info.methods.iter().any(|candidate| std::ptr::eq(candidate, method)))))
        .map_or(owner, |interface| crate::mc::leak(interface.clone()));
    let object_method = matches!((name, descriptor), ("toString", "()Ljava/lang/String;") | ("hashCode", "()I") | ("equals", "(Ljava/lang/Object;)Z"));
    let class = if object_method { "java/lang/Object" } else { class };
    let declared = if object_method { None } else { declared };
    let member = match declared {
        Some(method) => Member { class, name: method.name, descriptor: method.descriptor, access: method.meta.access, signature: method.meta.signature, annotations: method.meta.annotations, what: What::Method },
        None => Member { class, name, descriptor, access: 0x0001, signature: None, annotations: &[], what: What::Method },
    };
    let parameters = descriptor::parameters(member.descriptor);
    let arguments: Vec<Value> = args[1..].iter().zip(parameters.iter().copied().chain(std::iter::repeat("Ljava/lang/Object;"))).map(|(value, parameter)| boxed(value.clone(), parameter)).collect();
    let arguments = if arguments.is_empty() { Value::null() } else { array_of("java/lang/Object", arguments) };
    let proxy = args[0].clone();
    let result = rt.invoke(
        crate::rt::Call::Interface,
        "java/lang/reflect/InvocationHandler",
        "invoke",
        "(Ljava/lang/Object;Ljava/lang/reflect/Method;[Ljava/lang/Object;)Ljava/lang/Object;",
        &[Value::of(handler.clone()), proxy, member_value(member), arguments],
    )?;
    let returned = descriptor::return_type(descriptor);
    match returned.as_bytes()[0] {
        b'V' => Ok(Value::Void),
        b'L' | b'[' => Ok(result),
        _ if result.r().is_none() => Err(rt.null_pointer()),
        _ => unboxed(rt, &result, returned),
    }
}

/// An interface method with the given name, when the caller's descriptor is erased (a call through a lambda-style
/// callback) and does not match the declaration exactly.
fn interface_method_named(rt: &Rt<'_>, interface: &str, name: &str, descriptor: &str) -> Option<&'static crate::class::MethodInfo> {
    let count = descriptor::parameters(descriptor).len();
    let info = rt.state.class(interface)?;
    info.methods.iter().find(|method| method.name == name && !method.is_static && descriptor::parameters(method.descriptor).len() == count)
}
