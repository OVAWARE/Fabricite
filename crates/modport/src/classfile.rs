//! Java class files: the constant pool, members, code, exception tables, bootstrap methods and annotations.

use std::fmt;

#[derive(Debug)]
pub struct ParseError(pub String);

impl fmt::Display for ParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

type Parsed<T> = Result<T, ParseError>;

#[derive(Clone, Debug)]
pub enum Cp {
    Empty,
    Utf8(String),
    Int(i32),
    Float(f32),
    Long(i64),
    Double(f64),
    Class(u16),
    Str(u16),
    Field(u16, u16),
    Method(u16, u16),
    InterfaceMethod(u16, u16),
    NameType(u16, u16),
    Handle(u8, u16),
    MethodType(u16),
    Dynamic(u16, u16),
    InvokeDynamic(u16, u16),
    Module(u16),
    Package(u16),
}

#[derive(Clone, Debug)]
pub enum Constant {
    Int(i32),
    Float(f32),
    Long(i64),
    Double(f64),
    Str(String),
    Class(String),
    MethodType(String),
    Handle(Handle),
    Dynamic(String),
}

#[derive(Clone, Debug)]
pub struct MemberRef {
    pub owner: String,
    pub name: String,
    pub descriptor: String,
    pub interface: bool,
}

#[derive(Clone, Debug)]
pub struct Handle {
    pub kind: u8,
    pub member: MemberRef,
}

#[derive(Clone, Debug)]
pub struct Bootstrap {
    pub method: Handle,
    pub args: Vec<Constant>,
}

#[derive(Clone, Debug)]
pub enum AnnotationValue {
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    Bool(bool),
    Char(u16),
    Str(String),
    Enum(String, String),
    Class(String),
    Annotation(Annotation),
    Array(Vec<AnnotationValue>),
}

impl AnnotationValue {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            AnnotationValue::Str(text) => Some(text),
            _ => None,
        }
    }

    pub fn as_int(&self) -> Option<i32> {
        match self {
            AnnotationValue::Int(value) => Some(*value),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            AnnotationValue::Bool(value) => Some(*value),
            AnnotationValue::Int(value) => Some(*value != 0),
            _ => None,
        }
    }

    /// The value as a list: arrays stay as they are, a single value becomes a list of one.
    pub fn items(&self) -> Vec<&AnnotationValue> {
        match self {
            AnnotationValue::Array(items) => items.iter().collect(),
            other => vec![other],
        }
    }
}

#[derive(Clone, Debug)]
pub struct Annotation {
    pub descriptor: String,
    pub values: Vec<(String, AnnotationValue)>,
    /// Kept at run time (`RetentionPolicy.RUNTIME`), so reflection sees it.
    pub visible: bool,
}

impl Annotation {
    pub fn get(&self, name: &str) -> Option<&AnnotationValue> {
        self.values.iter().find(|(key, _)| key == name).map(|(_, value)| value)
    }
}

#[derive(Clone, Debug)]
pub struct ExceptionHandler {
    pub start: u32,
    pub end: u32,
    pub handler: u32,
    pub catch: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Code {
    pub max_stack: u16,
    pub max_locals: u16,
    pub bytes: Vec<u8>,
    pub handlers: Vec<ExceptionHandler>,
}

#[derive(Clone, Debug)]
pub struct Member {
    pub access: u16,
    pub name: String,
    pub descriptor: String,
    pub code: Option<Code>,
    pub annotations: Vec<Annotation>,
    pub parameter_annotations: Vec<Vec<Annotation>>,
    pub constant: Option<Constant>,
    /// The generic signature, such as `Ljava/util/List<Ljava/lang/String;>;`.
    pub signature: Option<String>,
    /// For a method of an annotation interface: the element's default value.
    pub annotation_default: Option<AnnotationValue>,
}

pub const ACC_STATIC: u16 = 0x0008;
pub const ACC_INTERFACE: u16 = 0x0200;
pub const ACC_ABSTRACT: u16 = 0x0400;
pub const ACC_NATIVE: u16 = 0x0100;
pub const ACC_SYNTHETIC: u16 = 0x1000;

impl Member {
    pub fn is_static(&self) -> bool {
        self.access & ACC_STATIC != 0
    }

    pub fn annotation(&self, descriptor: &str) -> Option<&Annotation> {
        self.annotations.iter().find(|annotation| annotation.descriptor == descriptor)
    }
}

#[derive(Clone, Debug)]
pub struct ClassFile {
    pub access: u16,
    pub name: String,
    pub super_name: Option<String>,
    pub interfaces: Vec<String>,
    pub fields: Vec<Member>,
    pub methods: Vec<Member>,
    pub bootstraps: Vec<Bootstrap>,
    pub annotations: Vec<Annotation>,
    pub cp: Vec<Cp>,
    pub signature: Option<String>,
    /// A record's components: name, descriptor and generic signature.
    pub record_components: Vec<(String, String, Option<String>)>,
}

impl ClassFile {
    pub fn is_interface(&self) -> bool {
        self.access & ACC_INTERFACE != 0
    }

    pub fn annotation(&self, descriptor: &str) -> Option<&Annotation> {
        self.annotations.iter().find(|annotation| annotation.descriptor == descriptor)
    }

    pub fn method(&self, name: &str, descriptor: &str) -> Option<&Member> {
        self.methods.iter().find(|method| method.name == name && method.descriptor == descriptor)
    }

    pub fn utf8(&self, index: u16) -> Parsed<&str> {
        match self.cp.get(usize::from(index)) {
            Some(Cp::Utf8(text)) => Ok(text),
            _ => Err(ParseError(format!("constant {index} is not text"))),
        }
    }

    pub fn class_name(&self, index: u16) -> Parsed<String> {
        match self.cp.get(usize::from(index)) {
            Some(Cp::Class(name)) => Ok(self.utf8(*name)?.to_owned()),
            _ => Err(ParseError(format!("constant {index} is not a class"))),
        }
    }

    pub fn member(&self, index: u16) -> Parsed<MemberRef> {
        let (class, name_type, interface) = match self.cp.get(usize::from(index)) {
            Some(Cp::Field(class, name_type) | Cp::Method(class, name_type)) => (*class, *name_type, false),
            Some(Cp::InterfaceMethod(class, name_type)) => (*class, *name_type, true),
            _ => return Err(ParseError(format!("constant {index} is not a member"))),
        };
        let (name, descriptor) = self.name_type(name_type)?;
        Ok(MemberRef { owner: self.class_name(class)?, name, descriptor, interface })
    }

    pub fn name_type(&self, index: u16) -> Parsed<(String, String)> {
        match self.cp.get(usize::from(index)) {
            Some(Cp::NameType(name, descriptor)) => Ok((self.utf8(*name)?.to_owned(), self.utf8(*descriptor)?.to_owned())),
            _ => Err(ParseError(format!("constant {index} is not a name and type"))),
        }
    }

    pub fn constant(&self, index: u16) -> Parsed<Constant> {
        Ok(match self.cp.get(usize::from(index)) {
            Some(Cp::Int(value)) => Constant::Int(*value),
            Some(Cp::Float(value)) => Constant::Float(*value),
            Some(Cp::Long(value)) => Constant::Long(*value),
            Some(Cp::Double(value)) => Constant::Double(*value),
            Some(Cp::Str(text)) => Constant::Str(self.utf8(*text)?.to_owned()),
            Some(Cp::Class(_)) => Constant::Class(self.class_name(index)?),
            Some(Cp::MethodType(descriptor)) => Constant::MethodType(self.utf8(*descriptor)?.to_owned()),
            Some(Cp::Handle(kind, reference)) => Constant::Handle(Handle { kind: *kind, member: self.member(*reference)? }),
            Some(Cp::Dynamic(_, name_type)) => Constant::Dynamic(self.name_type(*name_type)?.0),
            _ => return Err(ParseError(format!("constant {index} cannot be loaded"))),
        })
    }

    pub fn invoke_dynamic(&self, index: u16) -> Parsed<(usize, String, String)> {
        match self.cp.get(usize::from(index)) {
            Some(Cp::InvokeDynamic(bootstrap, name_type)) => {
                let (name, descriptor) = self.name_type(*name_type)?;
                Ok((usize::from(*bootstrap), name, descriptor))
            }
            _ => Err(ParseError(format!("constant {index} is not invokedynamic"))),
        }
    }
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn take(&mut self, count: usize) -> Parsed<&[u8]> {
        let end = self.at.checked_add(count).filter(|end| *end <= self.bytes.len()).ok_or_else(|| ParseError("class file ends early".to_owned()))?;
        let slice = &self.bytes[self.at..end];
        self.at = end;
        Ok(slice)
    }

    fn u8(&mut self) -> Parsed<u8> {
        Ok(self.take(1)?[0])
    }

    fn u16(&mut self) -> Parsed<u16> {
        let bytes = self.take(2)?;
        Ok(u16::from_be_bytes([bytes[0], bytes[1]]))
    }

    fn u32(&mut self) -> Parsed<u32> {
        let bytes = self.take(4)?;
        Ok(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }
}

/// Decodes Java's modified UTF-8, where NUL is two bytes and supplementary characters are surrogate pairs.
pub fn modified_utf8(bytes: &[u8]) -> String {
    let mut units: Vec<u16> = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let first = bytes[at];
        if first & 0x80 == 0 {
            units.push(u16::from(first));
            at += 1;
        } else if first & 0xE0 == 0xC0 && at + 1 < bytes.len() {
            units.push((u16::from(first & 0x1F) << 6) | u16::from(bytes[at + 1] & 0x3F));
            at += 2;
        } else if first & 0xF0 == 0xE0 && at + 2 < bytes.len() {
            units.push((u16::from(first & 0x0F) << 12) | (u16::from(bytes[at + 1] & 0x3F) << 6) | u16::from(bytes[at + 2] & 0x3F));
            at += 3;
        } else {
            units.push(0xFFFD);
            at += 1;
        }
    }
    String::from_utf16_lossy(&units)
}

pub fn parse(bytes: &[u8]) -> Parsed<ClassFile> {
    let mut reader = Reader { bytes, at: 0 };
    if reader.u32()? != 0xCAFE_BABE {
        return Err(ParseError("not a class file".to_owned()));
    }
    reader.u16()?;
    reader.u16()?;
    let count = reader.u16()?;
    let mut cp = vec![Cp::Empty];
    let mut index = 1;
    while index < count {
        let tag = reader.u8()?;
        let entry = match tag {
            1 => {
                let length = reader.u16()?;
                Cp::Utf8(modified_utf8(reader.take(usize::from(length))?))
            }
            3 => Cp::Int(reader.u32()? as i32),
            4 => Cp::Float(f32::from_bits(reader.u32()?)),
            5 => Cp::Long((u64::from(reader.u32()?) << 32 | u64::from(reader.u32()?)) as i64),
            6 => Cp::Double(f64::from_bits(u64::from(reader.u32()?) << 32 | u64::from(reader.u32()?))),
            7 => Cp::Class(reader.u16()?),
            8 => Cp::Str(reader.u16()?),
            9 => Cp::Field(reader.u16()?, reader.u16()?),
            10 => Cp::Method(reader.u16()?, reader.u16()?),
            11 => Cp::InterfaceMethod(reader.u16()?, reader.u16()?),
            12 => Cp::NameType(reader.u16()?, reader.u16()?),
            15 => Cp::Handle(reader.u8()?, reader.u16()?),
            16 => Cp::MethodType(reader.u16()?),
            17 => Cp::Dynamic(reader.u16()?, reader.u16()?),
            18 => Cp::InvokeDynamic(reader.u16()?, reader.u16()?),
            19 => Cp::Module(reader.u16()?),
            20 => Cp::Package(reader.u16()?),
            other => return Err(ParseError(format!("unknown constant tag {other}"))),
        };
        let wide = matches!(entry, Cp::Long(_) | Cp::Double(_));
        cp.push(entry);
        index += 1;
        if wide {
            cp.push(Cp::Empty);
            index += 1;
        }
    }
    let mut class = ClassFile { access: 0, name: String::new(), super_name: None, interfaces: Vec::new(), fields: Vec::new(), methods: Vec::new(), bootstraps: Vec::new(), annotations: Vec::new(), cp, signature: None, record_components: Vec::new() };
    class.access = reader.u16()?;
    let this = reader.u16()?;
    class.name = class.class_name(this)?;
    let super_index = reader.u16()?;
    class.super_name = if super_index == 0 { None } else { Some(class.class_name(super_index)?) };
    let interfaces = reader.u16()?;
    for _ in 0..interfaces {
        let index = reader.u16()?;
        let name = class.class_name(index)?;
        class.interfaces.push(name);
    }
    let fields = reader.u16()?;
    for _ in 0..fields {
        let member = member(&mut reader, &class)?;
        class.fields.push(member);
    }
    let methods = reader.u16()?;
    for _ in 0..methods {
        let member = member(&mut reader, &class)?;
        class.methods.push(member);
    }
    let attributes = reader.u16()?;
    for _ in 0..attributes {
        let name = class.utf8(reader.u16()?)?.to_owned();
        let length = reader.u32()? as usize;
        let body = reader.take(length)?;
        let mut inner = Reader { bytes: body, at: 0 };
        match name.as_str() {
            "BootstrapMethods" => {
                let count = inner.u16()?;
                for _ in 0..count {
                    let handle = match class.constant(inner.u16()?)? {
                        Constant::Handle(handle) => handle,
                        _ => return Err(ParseError("bootstrap method is not a handle".to_owned())),
                    };
                    let arg_count = inner.u16()?;
                    let mut args = Vec::new();
                    for _ in 0..arg_count {
                        args.push(class.constant(inner.u16()?)?);
                    }
                    class.bootstraps.push(Bootstrap { method: handle, args });
                }
            }
            "RuntimeVisibleAnnotations" | "RuntimeInvisibleAnnotations" => {
                let mut found = annotations(&mut inner, &class)?;
                for annotation in &mut found {
                    annotation.visible = name == "RuntimeVisibleAnnotations";
                }
                class.annotations.append(&mut found);
            }
            "Signature" => class.signature = Some(class.utf8(inner.u16()?)?.to_owned()),
            "Record" => {
                let count = inner.u16()?;
                for _ in 0..count {
                    let component_name = class.utf8(inner.u16()?)?.to_owned();
                    let component_descriptor = class.utf8(inner.u16()?)?.to_owned();
                    let mut signature = None;
                    let attributes = inner.u16()?;
                    for _ in 0..attributes {
                        let attribute = class.utf8(inner.u16()?)?.to_owned();
                        let length = inner.u32()? as usize;
                        let body = inner.take(length)?;
                        if attribute == "Signature" && body.len() == 2 {
                            signature = Some(class.utf8(u16::from_be_bytes([body[0], body[1]]))?.to_owned());
                        }
                    }
                    class.record_components.push((component_name, component_descriptor, signature));
                }
            }
            _ => {}
        }
    }
    Ok(class)
}

fn member(reader: &mut Reader<'_>, class: &ClassFile) -> Parsed<Member> {
    let access = reader.u16()?;
    let name = class.utf8(reader.u16()?)?.to_owned();
    let descriptor = class.utf8(reader.u16()?)?.to_owned();
    let mut member = Member { access, name, descriptor, code: None, annotations: Vec::new(), parameter_annotations: Vec::new(), constant: None, signature: None, annotation_default: None };
    let attributes = reader.u16()?;
    for _ in 0..attributes {
        let name = class.utf8(reader.u16()?)?.to_owned();
        let length = reader.u32()? as usize;
        let body = reader.take(length)?;
        let mut inner = Reader { bytes: body, at: 0 };
        match name.as_str() {
            "Code" => {
                let max_stack = inner.u16()?;
                let max_locals = inner.u16()?;
                let length = inner.u32()? as usize;
                let bytes = inner.take(length)?.to_vec();
                let count = inner.u16()?;
                let mut handlers = Vec::new();
                for _ in 0..count {
                    let start = u32::from(inner.u16()?);
                    let end = u32::from(inner.u16()?);
                    let handler = u32::from(inner.u16()?);
                    let catch = inner.u16()?;
                    let catch = if catch == 0 { None } else { Some(class.class_name(catch)?) };
                    handlers.push(ExceptionHandler { start, end, handler, catch });
                }
                member.code = Some(Code { max_stack, max_locals, bytes, handlers });
            }
            "ConstantValue" => member.constant = Some(class.constant(inner.u16()?)?),
            "Signature" => member.signature = Some(class.utf8(inner.u16()?)?.to_owned()),
            "AnnotationDefault" => member.annotation_default = Some(element(&mut inner, class)?),
            "RuntimeVisibleAnnotations" | "RuntimeInvisibleAnnotations" => {
                let mut found = annotations(&mut inner, class)?;
                for annotation in &mut found {
                    annotation.visible = name == "RuntimeVisibleAnnotations";
                }
                member.annotations.append(&mut found);
            }
            "RuntimeVisibleParameterAnnotations" | "RuntimeInvisibleParameterAnnotations" => {
                let count = inner.u8()?;
                for index in 0..usize::from(count) {
                    let found = annotations(&mut inner, class)?;
                    if member.parameter_annotations.len() <= index {
                        member.parameter_annotations.resize(index + 1, Vec::new());
                    }
                    member.parameter_annotations[index].extend(found);
                }
            }
            _ => {}
        }
    }
    Ok(member)
}

fn annotations(reader: &mut Reader<'_>, class: &ClassFile) -> Parsed<Vec<Annotation>> {
    let count = reader.u16()?;
    let mut out = Vec::with_capacity(usize::from(count));
    for _ in 0..count {
        out.push(annotation(reader, class)?);
    }
    Ok(out)
}

fn annotation(reader: &mut Reader<'_>, class: &ClassFile) -> Parsed<Annotation> {
    let descriptor = class.utf8(reader.u16()?)?.to_owned();
    let pairs = reader.u16()?;
    let mut values = Vec::with_capacity(usize::from(pairs));
    for _ in 0..pairs {
        let name = class.utf8(reader.u16()?)?.to_owned();
        values.push((name, element(reader, class)?));
    }
    Ok(Annotation { descriptor, values, visible: true })
}

fn element(reader: &mut Reader<'_>, class: &ClassFile) -> Parsed<AnnotationValue> {
    let tag = reader.u8()?;
    let constant = |index: u16| class.cp.get(usize::from(index)).cloned().unwrap_or(Cp::Empty);
    Ok(match tag {
        b'B' | b'I' | b'S' => match constant(reader.u16()?) {
            Cp::Int(value) => AnnotationValue::Int(value),
            _ => AnnotationValue::Int(0),
        },
        b'C' => match constant(reader.u16()?) {
            Cp::Int(value) => AnnotationValue::Char(value as u16),
            _ => AnnotationValue::Char(0),
        },
        b'Z' => match constant(reader.u16()?) {
            Cp::Int(value) => AnnotationValue::Bool(value != 0),
            _ => AnnotationValue::Bool(false),
        },
        b'J' => match constant(reader.u16()?) {
            Cp::Long(value) => AnnotationValue::Long(value),
            _ => AnnotationValue::Long(0),
        },
        b'F' => match constant(reader.u16()?) {
            Cp::Float(value) => AnnotationValue::Float(value),
            _ => AnnotationValue::Float(0.0),
        },
        b'D' => match constant(reader.u16()?) {
            Cp::Double(value) => AnnotationValue::Double(value),
            _ => AnnotationValue::Double(0.0),
        },
        b's' => AnnotationValue::Str(class.utf8(reader.u16()?)?.to_owned()),
        b'e' => {
            let type_name = class.utf8(reader.u16()?)?.to_owned();
            let constant_name = class.utf8(reader.u16()?)?.to_owned();
            AnnotationValue::Enum(type_name, constant_name)
        }
        b'c' => AnnotationValue::Class(class.utf8(reader.u16()?)?.to_owned()),
        b'@' => AnnotationValue::Annotation(annotation(reader, class)?),
        b'[' => {
            let count = reader.u16()?;
            let mut items = Vec::with_capacity(usize::from(count));
            for _ in 0..count {
                items.push(element(reader, class)?);
            }
            AnnotationValue::Array(items)
        }
        other => return Err(ParseError(format!("unknown annotation element tag {}", char::from(other)))),
    })
}
