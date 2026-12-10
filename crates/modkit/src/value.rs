//! The Java object model converted code runs on.
//!
//! Primitives live in typed Rust variables inside converted methods; they only become [`Value`]s when they cross a call.
//! References are [`Ref`]: `None` is Java's `null`, and every object is shared and mutable like a Java object.

use std::cell::{Ref as Borrowed, RefCell, RefMut};
use std::fmt;
use std::rc::Rc;

use crate::class::ClassInfo;
use crate::mc::Mc;

pub type Ref = Option<Obj>;

/// A Java value as it crosses a method call.
#[derive(Clone, Default)]
pub enum Value {
    #[default]
    Void,
    I(i32),
    J(i64),
    F(f32),
    D(f64),
    R(Ref),
}

impl Value {
    pub fn null() -> Value {
        Value::R(None)
    }

    pub fn of(obj: Obj) -> Value {
        Value::R(Some(obj))
    }

    /// An `int`, `boolean`, `char`, `byte` or `short`. A boxed number is unboxed, anything else reads as 0.
    pub fn i(&self) -> i32 {
        match self {
            Value::I(value) => *value,
            Value::J(value) => *value as i32,
            Value::F(value) => *value as i32,
            Value::D(value) => *value as i32,
            Value::R(Some(obj)) => obj.unboxed().map_or(0, |value| value.i()),
            _ => 0,
        }
    }

    pub fn j(&self) -> i64 {
        match self {
            Value::J(value) => *value,
            Value::I(value) => i64::from(*value),
            Value::F(value) => *value as i64,
            Value::D(value) => *value as i64,
            Value::R(Some(obj)) => obj.unboxed().map_or(0, |value| value.j()),
            _ => 0,
        }
    }

    pub fn f(&self) -> f32 {
        match self {
            Value::F(value) => *value,
            Value::I(value) => *value as f32,
            Value::J(value) => *value as f32,
            Value::D(value) => *value as f32,
            Value::R(Some(obj)) => obj.unboxed().map_or(0.0, |value| value.f()),
            _ => 0.0,
        }
    }

    pub fn d(&self) -> f64 {
        match self {
            Value::D(value) => *value,
            Value::I(value) => f64::from(*value),
            Value::J(value) => *value as f64,
            Value::F(value) => f64::from(*value),
            Value::R(Some(obj)) => obj.unboxed().map_or(0.0, |value| value.d()),
            _ => 0.0,
        }
    }

    pub fn r(&self) -> Ref {
        match self {
            Value::R(reference) => reference.clone(),
            Value::I(value) => Some(Obj::new(Kind::Boxed(Boxed::Int(*value)))),
            Value::J(value) => Some(Obj::new(Kind::Boxed(Boxed::Long(*value)))),
            Value::F(value) => Some(Obj::new(Kind::Boxed(Boxed::Float(*value)))),
            Value::D(value) => Some(Obj::new(Kind::Boxed(Boxed::Double(*value)))),
            Value::Void => None,
        }
    }

    pub fn z(&self) -> bool {
        self.i() != 0
    }

    pub fn is_null(&self) -> bool {
        matches!(self, Value::R(None) | Value::Void)
    }
}

impl fmt::Debug for Value {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Void => write!(formatter, "void"),
            Value::I(value) => write!(formatter, "{value}"),
            Value::J(value) => write!(formatter, "{value}L"),
            Value::F(value) => write!(formatter, "{value}f"),
            Value::D(value) => write!(formatter, "{value}d"),
            Value::R(None) => write!(formatter, "null"),
            Value::R(Some(obj)) => write!(formatter, "{:?}", obj.borrow()),
        }
    }
}

/// A Java object: shared, mutable, compared by identity.
#[derive(Clone)]
pub struct Obj(Rc<RefCell<Kind>>);

/// A reference to an object that does not keep it alive.
#[derive(Clone)]
pub struct WeakObj(std::rc::Weak<RefCell<Kind>>);

impl WeakObj {
    pub fn points_to(&self, obj: &Obj) -> bool {
        std::ptr::eq(self.0.as_ptr(), Rc::as_ptr(&obj.0))
    }

    pub fn alive(&self) -> bool {
        self.0.strong_count() > 0
    }
}

impl Obj {
    pub fn downgrade(&self) -> WeakObj {
        WeakObj(Rc::downgrade(&self.0))
    }

    pub fn new(kind: Kind) -> Obj {
        Obj(Rc::new(RefCell::new(kind)))
    }

    /// The `Class` object for a class: one per class, so `==` on classes works as in Java.
    pub fn class(name: &str) -> Obj {
        CLASSES.with(|classes| classes.borrow_mut().entry(name.to_owned()).or_insert_with(|| Obj::new(Kind::Class(name.to_owned()))).clone())
    }

    pub fn string(text: impl Into<String>) -> Obj {
        Obj::new(Kind::Str(text.into()))
    }

    pub fn mc(handle: Mc) -> Obj {
        Obj::new(Kind::Mc(handle))
    }

    pub fn borrow(&self) -> Borrowed<'_, Kind> {
        self.0.borrow()
    }

    pub fn borrow_mut(&self) -> RefMut<'_, Kind> {
        self.0.borrow_mut()
    }

    pub fn same(&self, other: &Obj) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }

    pub fn identity(&self) -> usize {
        Rc::as_ptr(&self.0) as *const u8 as usize
    }

    pub fn replace(&self, kind: Kind) {
        *self.0.borrow_mut() = kind;
    }

    pub fn as_str(&self) -> Option<String> {
        match &*self.borrow() {
            Kind::Str(text) => Some(text.clone()),
            _ => None,
        }
    }

    pub fn as_mc(&self) -> Option<Mc> {
        match &*self.borrow() {
            Kind::Mc(handle) => Some(handle.clone()),
            // The game's own value classes, converted: a BlockPos (or MutableBlockPos) is a position.
            Kind::Instance { class, fields } if matches!(class.name, "net/minecraft/core/BlockPos" | "net/minecraft/core/BlockPos$MutableBlockPos" | "net/minecraft/core/Vec3i") => {
                let coordinate = |name: &str| fields.iter().find(|(field, _)| *field == name).map_or(0, |(_, value)| value.i());
                Some(Mc::BlockPos([coordinate("x"), coordinate("y"), coordinate("z")]))
            }
            _ => None,
        }
    }

    pub fn unboxed(&self) -> Option<Value> {
        match &*self.borrow() {
            Kind::Boxed(boxed) => Some(boxed.value()),
            _ => None,
        }
    }
}

/// A map's entries in insertion order, with an index by Java hash code built when the map grows (so `get` and
/// `put` stop scanning every key). Reading the entries goes through `Deref`; changing them through `DerefMut` drops
/// the index (it is rebuilt on the next lookup), except through the methods below, which keep it.
#[derive(Clone, Default)]
pub struct JMap {
    entries: Vec<(Value, Value)>,
    index: Option<std::rc::Rc<crate::cache::FnvMap<i32, Vec<u32>>>>,
}

impl JMap {
    pub fn new() -> JMap {
        JMap::default()
    }

    /// The index, if one is built.
    pub fn index(&self) -> Option<&crate::cache::FnvMap<i32, Vec<u32>>> {
        self.index.as_deref()
    }

    /// Installs an index built from `hashes`, one per entry in order.
    pub fn set_index(&mut self, hashes: &[i32]) {
        let mut index: crate::cache::FnvMap<i32, Vec<u32>> = crate::cache::FnvMap::default();
        for (at, hash) in hashes.iter().enumerate() {
            index.entry(*hash).or_default().push(at as u32);
        }
        self.index = Some(std::rc::Rc::new(index));
    }

    /// Appends an entry whose key hashes to `hash`, keeping the index.
    pub fn push_hashed(&mut self, hash: Option<i32>, key: Value, value: Value) {
        let at = self.entries.len() as u32;
        self.entries.push((key, value));
        match (hash, &mut self.index) {
            (Some(hash), Some(index)) => std::rc::Rc::make_mut(index).entry(hash).or_default().push(at),
            _ => self.index = None,
        }
    }

    /// Replaces the value at `at`, keeping the index (the key does not change).
    pub fn set_value(&mut self, at: usize, value: Value) -> Option<Value> {
        self.entries.get_mut(at).map(|entry| std::mem::replace(&mut entry.1, value))
    }
}

impl From<Vec<(Value, Value)>> for JMap {
    fn from(entries: Vec<(Value, Value)>) -> JMap {
        JMap { entries, index: None }
    }
}

impl std::ops::Deref for JMap {
    type Target = Vec<(Value, Value)>;
    fn deref(&self) -> &Vec<(Value, Value)> {
        &self.entries
    }
}

impl std::ops::DerefMut for JMap {
    fn deref_mut(&mut self) -> &mut Vec<(Value, Value)> {
        self.index = None;
        &mut self.entries
    }
}

thread_local! {
    static CLASSES: std::cell::RefCell<std::collections::HashMap<String, Obj>> = std::cell::RefCell::new(std::collections::HashMap::new());
}

/// What a Java object is.
pub enum Kind {
    /// An object of one of the mod's own classes.
    Instance { class: &'static ClassInfo, fields: Vec<(&'static str, Value)> },
    Str(String),
    Builder(String),
    Boxed(Boxed),
    Array(Array),
    Lambda(std::rc::Rc<Lambda>),
    Map(JMap),
    List(Vec<Value>),
    Set(Vec<Value>),
    /// An iterator over a snapshot of a collection. `source` is the collection it came from, so `remove` can reach
    /// it; `removed` counts the removals so far, to find the element's index in the source.
    Iter { items: Vec<Value>, at: usize, source: Option<Obj>, removed: usize },
    /// A live view of a map (`keySet`, `values`, `entrySet`): reads see the map as it is, removals reach it.
    MapView(Obj, u8),
    Optional(Ref),
    Atomic(Value),
    Random(u64),
    /// A stream, evaluated eagerly: the values it would produce.
    Stream(Vec<Value>),
    Collector(crate::streams::Collect),
    /// A `CompletableFuture`, done or not.
    Future(Option<Value>),
    /// A file path (also `java.io.File`).
    Path(std::path::PathBuf),
    /// A `WeakReference` or `SoftReference`. Converted mods hold their objects the whole server run, so a reference
    /// keeps its referent until cleared.
    Reference(Value),
    /// A `CompletableFuture` that completed with an exception.
    Failed(Obj),
    /// A `MethodHandle`.
    Handle(Box<crate::handles::Handle>),
    /// A `MethodType`: its descriptor.
    MethodType(String),
    /// An `Atomic*FieldUpdater`: class, field and descriptor.
    FieldUpdater(&'static str, &'static str, &'static str),
    /// A `TimeUnit`: its name and length in nanoseconds.
    TimeUnit(&'static str, i128),
    /// `java.time`: a `Duration` (nanoseconds) or an `Instant` (nanoseconds since the epoch).
    Duration(i128),
    Instant(i128),
    /// `LocalDateTime` (0), `LocalDate` (1) or `LocalTime` (2), as nanoseconds since the epoch in UTC.
    Local8601(i128, u8),
    /// A `DateTimeFormatter`: its pattern.
    Formatter(String),
    /// A reflected field, method, constructor, record component or parameter.
    Member(Box<crate::reflect::Member>),
    /// A generic type that is not a plain class (`List<String>`, `T`, `? extends X`).
    Type(Box<crate::reflect::Type>),
    /// An `AnnotatedType`.
    Annotated(Box<crate::reflect::Type>),
    /// A `java.text.DecimalFormat` or `NumberFormat`.
    NumberFormat(crate::numfmt::Format),
    /// A `ByteBuffer`, `IntBuffer`, `FloatBuffer` or another typed `java.nio` buffer.
    Buffer(Box<crate::buffers::Buffer>),
    /// A `java.nio.CharBuffer`: its characters, position and limit.
    CharBuf { data: Vec<u16>, position: usize, limit: usize },
    /// A `java.math.BigInteger`, within 128 bits.
    BigInt(i128),
    /// A `java.math.BigDecimal`: the unscaled value and the scale.
    Decimal(i128, i32),
    /// A `java.util.HexFormat`: upper case digits, delimiter, prefix and suffix.
    Hex { upper: bool, delimiter: String, prefix: String, suffix: String },
    /// A `Map.Entry`. An entry handed out by a map's `entrySet` keeps the map, so `setValue` reaches it.
    Entry { key: Value, value: Value, map: Option<Obj> },
    /// A boss bar (`BossEvent`, `ServerBossEvent`).
    Boss(crate::boss::Bar),
    /// A `java.util.BitSet`: its words, without trailing zero words.
    BitSet(Vec<u64>),
    /// A `java.lang.Thread`. Converted mods run on the server thread: `start` queues the thread's `run` for the next
    /// tick (`join` runs it at once), and daemon threads, which are background loops, are not run. `outer` is the mod
    /// object when a mod class extends Thread, so its own `run` is the one called.
    Thread { target: Option<Obj>, outer: Option<Obj>, name: String, daemon: bool },
    /// A `java.lang.reflect.Proxy`: its interfaces and the `InvocationHandler` every call goes to.
    Proxy(Vec<String>, Obj),
    /// A run-time annotation read through reflection.
    Annotation(&'static crate::class::Annotation),
    /// `BasicFileAttributes` of a file.
    Attributes(std::path::PathBuf),
    /// A file inside a mod's jar (`ModContainer.findPath`, `Class.getResource`): the mod id and the path in the jar.
    Resource { id: &'static str, path: String },
    /// A reader or input stream over text.
    /// A reader over text: the characters, where reading is, and where `reset` goes back to.
    Reader { text: Vec<u16>, at: usize, mark: usize },
    /// An `InputStream`: its class, bytes and position, or the stream it reads through.
    InBytes { class: String, data: Vec<u8>, at: usize, mark: usize, inner: Option<Obj> },
    /// An `OutputStream`: its class and the bytes collected for its file or for the stream it wraps.
    OutBytes { class: String, data: Vec<u8>, path: Option<std::path::PathBuf>, append: bool, inner: Option<Obj>, codec: crate::bytes::Codec },
    /// A writer or output stream collecting text for a file (or for `toString`).
    Writer { path: Option<std::path::PathBuf>, text: String, append: bool, inner: Option<Obj> },
    /// A function built from others by a functional interface's default method, such as `Predicate.and`.
    Composite(Composite),
    Pattern(std::rc::Rc<crate::regex::Pattern>),
    /// A `Matcher`, or a `MatchResult`.
    Matcher(crate::regex::Matcher),
    /// A `ThreadLocal` or `ScopedValue`: the server runs mods on one thread, so one slot. `initial` supplies the
    /// value on first `get` (`ThreadLocal.withInitial`).
    Local { value: Option<Value>, initial: Option<Obj>, scoped: bool },
    /// A `ScopedValue.Carrier`: the bindings `run` and `call` put in place.
    Carrier(Vec<(Obj, Value)>),
    /// A comparator built with `Comparator.comparing...`, `thenComparing` and `reversed`.
    Comparator(Vec<CompareKey>),
    Uuid(u128),
    Class(String),
    /// A JDK exception or error.
    Throwable { class: String, message: Option<String>, cause: Ref },
    /// A handle on something in the Minecraft world or a mod loader API.
    Mc(Mc),
    /// An object of a class outside the mod whose constructor has not run yet.
    Uninit(String),
    /// An object Calcite has no model of. It can be passed around but not used.
    Opaque(String),
}

impl fmt::Debug for Kind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Kind::Instance { class, .. } => write!(formatter, "{}@instance", class.name),
            Kind::Str(text) => write!(formatter, "{text:?}"),
            Kind::Builder(text) => write!(formatter, "StringBuilder({text:?})"),
            Kind::Boxed(boxed) => write!(formatter, "{:?}", boxed.value()),
            Kind::Array(array) => write!(formatter, "array[{}]", array.len()),
            Kind::Lambda(lambda) => write!(formatter, "lambda {}.{}", lambda.interface, lambda.method),
            Kind::Map(entries) => write!(formatter, "map({})", entries.len()),
            Kind::List(items) => write!(formatter, "list({})", items.len()),
            Kind::Set(items) => write!(formatter, "set({})", items.len()),
            Kind::Iter { .. } => write!(formatter, "iterator"),
            Kind::MapView(_, part) => write!(formatter, "map view {}", *part as char),
            Kind::Optional(inner) => write!(formatter, "optional({})", inner.is_some()),
            Kind::Atomic(value) => write!(formatter, "atomic({value:?})"),
            Kind::Random(_) => write!(formatter, "random"),
            Kind::Comparator(keys) => write!(formatter, "comparator({})", keys.len()),
            Kind::Stream(items) => write!(formatter, "stream({})", items.len()),
            Kind::Path(path) => write!(formatter, "{}", path.display()),
            Kind::Reader { .. } => write!(formatter, "reader"),
            Kind::InBytes { class, data, at, .. } => write!(formatter, "{class}({at}/{})", data.len()),
            Kind::OutBytes { class, data, .. } => write!(formatter, "{class}({})", data.len()),
            Kind::Resource { path, .. } => write!(formatter, "/{path}"),
            Kind::Attributes(path) => write!(formatter, "attributes of {}", path.display()),
            Kind::Member(member) => write!(formatter, "{}.{}", member.class, member.name),
            Kind::Thread { name, .. } => write!(formatter, "Thread[{name}]"),
            Kind::Entry { .. } => write!(formatter, "map entry"),
            Kind::BigInt(value) => write!(formatter, "{value}"),
            Kind::Buffer(buffer) => write!(formatter, "{}[pos={} lim={} cap={}]", crate::buffers::class_name(buffer).replace('/', "."), buffer.position, buffer.limit, buffer.data.len() / usize::from(buffer.element)),
            Kind::NumberFormat(format) => write!(formatter, "{format:?}"),
            Kind::CharBuf { data, position, limit } => write!(formatter, "{}", String::from_utf16_lossy(&data[*position..*limit])),
            Kind::Decimal(unscaled, scale) => write!(formatter, "{}", crate::bignum::decimal_text(*unscaled, *scale)),
            Kind::Hex { upper, delimiter, prefix, suffix } => write!(formatter, "uppercase: {upper}, delimiter: \"{delimiter}\", prefix: \"{prefix}\", suffix: \"{suffix}\""),
            Kind::Boss(bar) => write!(formatter, "boss bar {:032x}", bar.bar.id),
            Kind::BitSet(words) => write!(formatter, "{}", crate::bits::text(words)),
            Kind::Proxy(interfaces, _) => write!(formatter, "proxy of {}", interfaces.join(", ")),
            Kind::Reference(_) => write!(formatter, "reference"),
            Kind::Failed(_) => write!(formatter, "CompletableFuture[Completed exceptionally]"),
            Kind::Handle(handle) => write!(formatter, "MethodHandle{}", handle.member.descriptor),
            Kind::MethodType(descriptor) => write!(formatter, "{descriptor}"),
            Kind::Duration(nanos) => write!(formatter, "{}", crate::time::duration_text(*nanos)),
            Kind::TimeUnit(name, _) => write!(formatter, "{name}"),
            Kind::FieldUpdater(class, field, _) => write!(formatter, "updater {class}.{field}"),
            Kind::Instant(nanos) => write!(formatter, "{}", crate::time::instant_text(*nanos)),
            Kind::Local8601(nanos, kind) => write!(formatter, "{}", crate::time::local_kind_text(*nanos, *kind)),
            Kind::Formatter(pattern) => write!(formatter, "{pattern}"),
            Kind::Type(found) | Kind::Annotated(found) => write!(formatter, "{}", crate::reflect::type_text(found)),
            Kind::Annotation(annotation) => write!(formatter, "@{}", annotation.descriptor),
            Kind::Writer { .. } => write!(formatter, "writer"),
            Kind::Composite(_) => write!(formatter, "function"),
            Kind::Local { .. } => write!(formatter, "local"),
            Kind::Carrier(_) => write!(formatter, "carrier"),
            Kind::Pattern(pattern) => write!(formatter, "{}", pattern.source),
            Kind::Matcher(_) => write!(formatter, "matcher"),
            Kind::Collector(_) => write!(formatter, "collector"),
            Kind::Future(value) => write!(formatter, "future(done: {})", value.is_some()),
            Kind::Uuid(id) => write!(formatter, "uuid {id:032x}"),
            Kind::Class(name) => write!(formatter, "class {name}"),
            Kind::Throwable { class, message, .. } => write!(formatter, "{class}: {message:?}"),
            Kind::Mc(handle) => write!(formatter, "{handle:?}"),
            Kind::Uninit(class) => write!(formatter, "uninitialized {class}"),
            Kind::Opaque(class) => write!(formatter, "opaque {class}"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Boxed {
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    Bool(bool),
    Char(u16),
    Byte(i8),
    Short(i16),
}

impl Boxed {
    pub fn value(self) -> Value {
        match self {
            Boxed::Int(value) => Value::I(value),
            Boxed::Long(value) => Value::J(value),
            Boxed::Float(value) => Value::F(value),
            Boxed::Double(value) => Value::D(value),
            Boxed::Bool(value) => Value::I(i32::from(value)),
            Boxed::Char(value) => Value::I(i32::from(value)),
            Boxed::Byte(value) => Value::I(i32::from(value)),
            Boxed::Short(value) => Value::I(i32::from(value)),
        }
    }

    pub fn class(self) -> &'static str {
        match self {
            Boxed::Int(_) => "java/lang/Integer",
            Boxed::Long(_) => "java/lang/Long",
            Boxed::Float(_) => "java/lang/Float",
            Boxed::Double(_) => "java/lang/Double",
            Boxed::Bool(_) => "java/lang/Boolean",
            Boxed::Char(_) => "java/lang/Character",
            Boxed::Byte(_) => "java/lang/Byte",
            Boxed::Short(_) => "java/lang/Short",
        }
    }

    /// Boxes a value the way `valueOf` does for the descriptor's primitive type.
    pub fn of(descriptor: u8, value: &Value) -> Boxed {
        match descriptor {
            b'J' => Boxed::Long(value.j()),
            b'F' => Boxed::Float(value.f()),
            b'D' => Boxed::Double(value.d()),
            b'Z' => Boxed::Bool(value.z()),
            b'C' => Boxed::Char(value.i() as u16),
            b'B' => Boxed::Byte(value.i() as i8),
            b'S' => Boxed::Short(value.i() as i16),
            _ => Boxed::Int(value.i()),
        }
    }
}

pub enum Array {
    Int(Vec<i32>),
    Long(Vec<i64>),
    Float(Vec<f32>),
    Double(Vec<f64>),
    Byte(Vec<i8>),
    Char(Vec<u16>),
    Short(Vec<i16>),
    Bool(Vec<i8>),
    Ref(String, Vec<Ref>),
}

impl Array {
    /// The element type as a descriptor (`I`, `Ljava/lang/String;`).
    pub fn element_descriptor(&self) -> String {
        match self {
            Array::Int(_) => "I".to_owned(),
            Array::Long(_) => "J".to_owned(),
            Array::Float(_) => "F".to_owned(),
            Array::Double(_) => "D".to_owned(),
            Array::Byte(_) => "B".to_owned(),
            Array::Char(_) => "C".to_owned(),
            Array::Short(_) => "S".to_owned(),
            Array::Bool(_) => "Z".to_owned(),
            Array::Ref(element, _) if element.starts_with('[') => element.clone(),
            Array::Ref(element, _) => format!("L{element};"),
        }
    }

    pub fn len(&self) -> usize {
        match self {
            Array::Int(items) => items.len(),
            Array::Long(items) => items.len(),
            Array::Float(items) => items.len(),
            Array::Double(items) => items.len(),
            Array::Byte(items) => items.len(),
            Array::Char(items) => items.len(),
            Array::Short(items) => items.len(),
            Array::Bool(items) => items.len(),
            Array::Ref(_, items) => items.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn get(&self, index: usize) -> Value {
        match self {
            Array::Int(items) => Value::I(items[index]),
            Array::Long(items) => Value::J(items[index]),
            Array::Float(items) => Value::F(items[index]),
            Array::Double(items) => Value::D(items[index]),
            Array::Byte(items) => Value::I(i32::from(items[index])),
            Array::Char(items) => Value::I(i32::from(items[index])),
            Array::Short(items) => Value::I(i32::from(items[index])),
            Array::Bool(items) => Value::I(i32::from(items[index])),
            Array::Ref(_, items) => Value::R(items[index].clone()),
        }
    }

    pub fn set(&mut self, index: usize, value: &Value) {
        match self {
            Array::Int(items) => items[index] = value.i(),
            Array::Long(items) => items[index] = value.j(),
            Array::Float(items) => items[index] = value.f(),
            Array::Double(items) => items[index] = value.d(),
            Array::Byte(items) => items[index] = value.i() as i8,
            Array::Char(items) => items[index] = value.i() as u16,
            Array::Short(items) => items[index] = value.i() as i16,
            Array::Bool(items) => items[index] = value.i() as i8,
            Array::Ref(_, items) => items[index] = value.r(),
        }
    }

    pub fn of_kind(kind: u8, length: usize) -> Array {
        match kind {
            b'J' => Array::Long(vec![0; length]),
            b'F' => Array::Float(vec![0.0; length]),
            b'D' => Array::Double(vec![0.0; length]),
            b'B' => Array::Byte(vec![0; length]),
            b'C' => Array::Char(vec![0; length]),
            b'S' => Array::Short(vec![0; length]),
            b'Z' => Array::Bool(vec![0; length]),
            _ => Array::Int(vec![0; length]),
        }
    }

    pub fn duplicate(&self) -> Array {
        match self {
            Array::Int(items) => Array::Int(items.clone()),
            Array::Long(items) => Array::Long(items.clone()),
            Array::Float(items) => Array::Float(items.clone()),
            Array::Double(items) => Array::Double(items.clone()),
            Array::Byte(items) => Array::Byte(items.clone()),
            Array::Char(items) => Array::Char(items.clone()),
            Array::Short(items) => Array::Short(items.clone()),
            Array::Bool(items) => Array::Bool(items.clone()),
            Array::Ref(class, items) => Array::Ref(class.clone(), items.clone()),
        }
    }

    pub fn values(&self) -> Vec<Value> {
        (0..self.len()).map(|index| self.get(index)).collect()
    }

    /// Elements `from..to`, padded with zeros or nulls past the end (`Arrays.copyOf` / `copyOfRange`).
    pub fn range(&self, from: usize, to: usize) -> Array {
        fn take<T: Clone + Default>(items: &[T], from: usize, to: usize) -> Vec<T> {
            (from..to).map(|index| items.get(index).cloned().unwrap_or_default()).collect()
        }
        match self {
            Array::Int(items) => Array::Int(take(items, from, to)),
            Array::Long(items) => Array::Long(take(items, from, to)),
            Array::Float(items) => Array::Float(take(items, from, to)),
            Array::Double(items) => Array::Double(take(items, from, to)),
            Array::Byte(items) => Array::Byte(take(items, from, to)),
            Array::Char(items) => Array::Char(take(items, from, to)),
            Array::Short(items) => Array::Short(take(items, from, to)),
            Array::Bool(items) => Array::Bool(take(items, from, to)),
            Array::Ref(class, items) => Array::Ref(class.clone(), take(items, from, to)),
        }
    }
}

/// What a lambda or method reference calls.
#[derive(Clone)]
pub enum Target {
    /// A method of the mod, converted to Rust. Instance methods take the receiver first.
    Mod { code: crate::class::MethodFn, descriptor: &'static str, is_static: bool },
    /// A method outside the mod, called through the bridge.
    Outside { call: crate::rt::Call, owner: &'static str, name: &'static str, descriptor: &'static str },
    /// A constructor reference such as `ArrayList::new`.
    Construct { owner: &'static str, descriptor: &'static str },
}

#[derive(Clone)]
pub struct Lambda {
    pub interface: &'static str,
    pub method: &'static str,
    /// The interface method's erased descriptor, which says how arguments arrive and what to return.
    pub erased: &'static str,
    pub target: Target,
    pub captured: Vec<Value>,
    /// The descriptors above, read once.
    pub shape: LambdaShape,
}

/// What a lambda's call needs from its descriptors, worked out when the lambda is made (`LambdaShape::of`) rather
/// than on every call.
#[derive(Clone, Copy)]
pub struct LambdaShape {
    /// The first byte of each of the target's parameter types (`I`, `L`, `[`, ...), after any receiver.
    pub parameters: &'static [u8],
    /// The first byte of the target's return type; `L` for a constructor.
    pub target_return: u8,
    /// The first byte of the erased interface method's return type.
    pub erased_return: u8,
    /// How many parameters the erased interface method has.
    pub erased_count: u8,
}

impl LambdaShape {
    pub fn of(target: &Target, erased: &str) -> LambdaShape {
        let descriptor = match target {
            Target::Mod { descriptor, .. } | Target::Outside { descriptor, .. } | Target::Construct { descriptor, .. } => *descriptor,
        };
        let parameters: Vec<u8> = crate::descriptor::parameter_kinds(descriptor).collect();
        let target_return = match target {
            Target::Construct { .. } => b'L',
            _ => crate::descriptor::return_type(descriptor).as_bytes()[0],
        };
        LambdaShape {
            parameters: crate::cache::intern_bytes(&parameters),
            target_return,
            erased_return: crate::descriptor::return_type(erased).as_bytes()[0],
            erased_count: crate::descriptor::parameter_count(erased).min(255) as u8,
        }
    }
}

impl Lambda {
    pub fn new(interface: &'static str, method: &'static str, erased: &'static str, target: Target, captured: Vec<Value>) -> Lambda {
        let shape = LambdaShape::of(&target, erased);
        Lambda { interface, method, erased, target, captured, shape }
    }
}

/// One step of a built comparator: extract a key (or take the value itself) and compare, or delegate to a comparator.
#[derive(Clone)]
pub struct CompareKey {
    pub extract: Option<Obj>,
    /// `I`, `J`, `D` for primitive keys, `L` for natural order of objects.
    pub kind: u8,
    pub nested: Option<Obj>,
    pub reversed: bool,
}

/// Functions made by `and`, `or`, `negate`, `andThen`, `compose`, `identity` and `isEqual`.
#[derive(Clone)]
pub enum Composite {
    And(Obj, Obj),
    Or(Obj, Obj),
    Negate(Obj),
    Identity,
    /// Run the first, pass its result to the second (`Function.andThen`, `BiFunction.andThen`).
    Then(Obj, Obj),
    /// Run both with the same arguments (`Consumer.andThen`).
    Both(Obj, Obj),
    IsEqual(Value),
    /// A supplier of a fixed value.
    Constant(Value),
    /// A consumer that adds what it is given to a list (draining a spliterator into a stream).
    Collect(Obj),
    /// `Pattern.asPredicate()` (false) or `asMatchPredicate()` (true).
    Matches(std::rc::Rc<crate::regex::Pattern>, bool),
}
