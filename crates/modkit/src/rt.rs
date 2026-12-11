//! Running converted code: class initialization, calls between the mod's classes, calls out to the bridge, exceptions,
//! fields, arrays and the operations bytecode needs help with.

use std::collections::{HashMap, HashSet};

use crate::class::{ClassInfo, Constant, Entrypoint, JResult, Loader, MethodInfo, ModDef};
use crate::host::Host;
use crate::mc::{CommandNode, Mc};
use crate::value::{Array, Boxed, Kind, Lambda, Obj, Ref, Target, Value};
use crate::{jdk, mc};

/// Java's default stack holds roughly this many ordinary frames; deeper recursion throws StackOverflowError.
const MAX_DEPTH: u32 = 6000;
/// Stack kept free below each converted method; when less remains, the stack grows by `STACK_SEGMENT`.
const RED_ZONE: usize = 256 * 1024;
const STACK_SEGMENT: usize = 16 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Call {
    Static,
    Special,
    Virtual,
    Interface,
}

/// A Java exception on its way up the Rust stack.
#[derive(Clone)]
pub struct Thrown(pub Obj);

impl Thrown {
    pub fn into_ref(self) -> Ref {
        Some(self.0)
    }
}

impl std::fmt::Debug for Thrown {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{:?}", self.0.borrow())
    }
}

/// An event listener a mod registered.
pub struct Listener {
    pub mod_index: usize,
    pub handler: Handler,
}

pub enum Handler {
    /// A lambda or object implementing the event's callback interface.
    Callback(Obj),
    /// A `@SubscribeEvent` method: static, or bound to an instance.
    Method { code: crate::class::MethodFn, receiver: Option<Obj> },
}

/// Everything converted mods keep between calls.
#[derive(Default)]
pub struct ModState {
    pub mods: Vec<&'static ModDef>,
    classes: crate::cache::FnvMap<&'static str, (&'static ClassInfo, usize)>,
    /// Where each static field of a converted class is in `static_values`.
    statics: crate::cache::FnvMap<(&'static str, &'static str), usize>,
    static_values: Vec<Value>,
    /// What each converted call or field site last found (see `Site`), by the site's number.
    sites: Vec<Site>,
    initialized: std::collections::HashSet<&'static str, std::hash::BuildHasherDefault<crate::cache::Fnv>>,
    interned: HashMap<&'static str, Obj>,
    pub listeners: HashMap<String, Vec<Listener>>,
    pub commands: Vec<(usize, CommandNode)>,
    pub instances: Vec<Obj>,
    /// Fields mixins added to game objects, by the object's attachment key and the field name.
    pub attachments: HashMap<(String, String), Value>,
    /// (game class, field) pairs mixins declared with `@Unique`, which read as their default until written.
    pub mixin_fields: HashSet<(&'static str, String)>,
    outside_statics: crate::cache::FnvMap<(&'static str, &'static str), Value>,
    /// Warnings already given, so each is logged once.
    pub warned: HashSet<String>,
    /// Reload listeners mods registered with Fabric's resource loader.
    pub reload_listeners: Vec<crate::reload::Listener>,
    /// Resource condition types mods registered with Fabric API (`crate::conditions`).
    pub resource_conditions: Vec<crate::conditions::ConditionType>,
    /// Work mods handed to executors, run as ticks pass.
    pub tasks: Vec<crate::executor::Task>,
    /// Java iteration order of the hash and tree collections mods built.
    pub orders: crate::order::Orders,
    /// Ticks seen, for scheduling those tasks.
    pub ticks: u64,
    /// The methods running, when `CALCITE_TRACE` is set (for finding where an exception came from).
    pub trace: Option<Vec<crate::class::MethodFn>>,
    /// Events mods made with Fabric's `EventFactory`: the invoker factory each one was built with.
    pub event_factories: HashMap<String, Obj>,
    /// The mod whose code is running, for attributing listeners and errors.
    pub current: usize,
    /// Whether the built-in registries have been frozen (`Rt::freeze_registries`).
    pub registries_frozen: bool,
    /// For a converted class (by where its name is), where its inherited `toString` and `hashCode` come from: `AbstractMap`, `AbstractCollection` or `Object` (`mc::call`).
    pub object_methods_from: crate::cache::FnvMap<usize, &'static str>,
    /// Lambda shapes by where their target and erased descriptors are (`Rt::make_lambda`).
    pub lambda_shapes: crate::cache::FnvMap<(usize, usize, usize, usize, bool), crate::value::LambdaShape>,
    /// Constants of vanilla classes the bridge answers, as the converter evaluated them (`mc::native_constant`),
    /// read from the vanilla library on first use.
    pub native_constants: Option<HashMap<(&'static str, &'static str), crate::mc::NativeConstant>>,
    pub random: u64,
    /// Which converted method a call reaches, by class, name and descriptor.
    pub(crate) methods_found: crate::cache::SigCache<Option<&'static MethodInfo>>,
    /// The same, for the `'static` names of call sites.
    pub(crate) methods_at: crate::cache::StaticCache<Option<&'static MethodInfo>>,
    /// Which bridge native answers a call, for the `'static` names of call sites.
    pub(crate) natives_at: crate::cache::StaticCache<Option<crate::jdk::Native>>,
    /// Which bridge native answers a call, by owner, name and descriptor.
    pub(crate) natives_found: crate::cache::SigCache<Option<crate::jdk::Native>>,
    /// Whether a class is, extends or implements another.
    pub(crate) subclasses: crate::cache::SigCache<bool>,
    /// Calls counted by owner and name, when `CALCITE_PROFILE` is set (for finding what converted code spends its
    /// time on).
    pub profile: Option<crate::cache::FnvMap<(&'static str, &'static str), u64>>,
    /// Inclusive time per converted method (by its code pointer), when profiling.
    pub profile_time: crate::cache::FnvMap<usize, (u64, std::time::Duration)>,
}

impl ModState {
    /// The most called methods, when `CALCITE_PROFILE` is set.
    pub fn profile_report(&self, top: usize) -> Vec<String> {
        let Some(profile) = &self.profile else { return Vec::new() };
        let mut counts: Vec<(&(&str, &str), &u64)> = profile.iter().collect();
        counts.sort_by(|left, right| right.1.cmp(left.1));
        let mut lines: Vec<String> = counts.into_iter().take(top).map(|((owner, name), count)| format!("{count:>12} {owner}.{name}")).collect();
        // Inclusive times: a method's callees count toward it (recursion counts more than once).
        let mut names = std::collections::HashMap::new();
        for (class, _) in self.classes.values() {
            for method in class.methods {
                if let Some(code) = method.code {
                    names.insert(code as usize, format!("{}.{}{}", class.name, method.name, method.descriptor));
                }
            }
        }
        let mut times: Vec<_> = self.profile_time.iter().collect();
        times.sort_by(|left, right| right.1.1.cmp(&left.1.1));
        for (code, (count, time)) in times.into_iter().take(top) {
            let name = names.get(code).cloned().unwrap_or_else(|| format!("{code:#x}"));
            lines.push(format!("{:>10.3}s {count:>10} {name}", time.as_secs_f64()));
        }
        lines
    }

    pub fn new(mods: Vec<&'static ModDef>) -> ModState {
        let mut state = ModState { random: 0x5DEE_CE66_D ^ 0x1234_5678, trace: std::env::var_os("CALCITE_TRACE").map(|_| Vec::new()), profile: std::env::var_os("CALCITE_PROFILE").map(|_| crate::cache::FnvMap::default()), ..ModState::default() };
        for (index, def) in mods.iter().enumerate() {
            for class in def.classes {
                state.classes.insert(class.name, (class, index));
            }
        }
        for def in &mods {
            for mixin in def.mixins {
                for field in mixin.class.fields.iter().filter(|field| !field.is_static) {
                    for target in mixin.targets {
                        state.mixin_fields.insert((mc::family_class(target), field.name.to_owned()));
                    }
                }
            }
        }
        state.mods = mods;
        state
    }

    pub fn class(&self, name: &str) -> Option<&'static ClassInfo> {
        self.classes.get(name).map(|(class, _)| *class)
    }

    pub fn mod_of(&self, class: &str) -> Option<usize> {
        self.classes.get(class).map(|(_, index)| *index)
    }
}

/// The mods' state together with the server they act on, for the length of one call into mod code.
/// What a converted call or field site found last (see `Rt::invoke_at` and the other `*_at` methods): the
/// receiver's class (by address) and the code that ran for it, or a slot (a static field's, plus one, or where a
/// field was among an object's fields).
#[derive(Clone, Copy, Default)]
pub struct Site {
    key: usize,
    slot: usize,
    code: Option<crate::class::MethodFn>,
    /// For a call on a JDK object (a list, map, string, ...): the bridge native it reached.
    native: Option<crate::jdk::Native>,
}

/// The class of a JDK object whose calls the bridge answers the same way for every object of its kind (see
/// `Rt::invoke_at`), without working it out from the object's contents.
fn jdk_receiver_class(obj: &Obj) -> Option<&'static str> {
    Some(match &*obj.borrow() {
        Kind::Str(_) => "java/lang/String",
        Kind::Builder(_) => "java/lang/StringBuilder",
        Kind::Map(_) => "java/util/HashMap",
        Kind::List(_) => "java/util/ArrayList",
        Kind::Set(_) => "java/util/HashSet",
        Kind::Iter { .. } => "java/util/Iterator",
        Kind::Optional(_) => "java/util/Optional",
        Kind::Uuid(_) => "java/util/UUID",
        _ => return None,
    })
}

/// The hidden field marking a block state whose caches have been built (see `Rt::state_field`).
const STATE_CACHE_MARK: &str = "$calcite$stateCache";

pub struct Rt<'a> {
    pub state: &'a mut ModState,
    pub host: &'a mut dyn Host,
    depth: u32,
}

impl<'a> Rt<'a> {
    pub fn new(state: &'a mut ModState, host: &'a mut dyn Host) -> Rt<'a> {
        Rt { state, host, depth: 0 }
    }

    // ---- exceptions ----

    pub fn throwable(&self, class: &str, message: Option<String>) -> Thrown {
        if self.state.trace.is_some() {
            self.print_trace(class, message.as_deref());
        }
        Thrown(Obj::new(Kind::Throwable { class: class.to_owned(), message, cause: None }))
    }

    /// With `CALCITE_TRACE` set, every exception the runtime raises prints the converted methods it was raised in.
    fn print_trace(&self, class: &str, message: Option<&str>) {
        let Some(stack) = &self.state.trace else {
            return;
        };
        eprintln!("[trace] {class}: {}", message.unwrap_or(""));
        for code in stack.iter().rev().take(25) {
            let address = *code as usize;
            let name = self.state.mods.iter().flat_map(|def| def.classes.iter()).flat_map(|class| class.methods.iter().map(move |method| (class, method))).find(|(_, method)| method.code.is_some_and(|found| found as usize == address)).map_or_else(|| "?".to_owned(), |(class, method)| format!("{}.{}{}", class.name, method.name, method.descriptor));
            eprintln!("[trace]   at {name}");
        }
    }

    pub fn unsupported(&self, what: &str) -> Thrown {
        self.throwable("java/lang/UnsupportedOperationException", Some(format!("Calcite has no Rust version of {what} yet")))
    }

    #[track_caller]
    pub fn null_pointer(&self) -> Thrown {
        if self.state.trace.is_some() {
            eprintln!("[trace]   (null pointer raised at {})", std::panic::Location::caller());
        }
        self.throwable("java/lang/NullPointerException", None)
    }

    pub fn throw_ref(&self, exception: Ref) -> Thrown {
        match exception {
            Some(exception) => {
                // A converted `throw`: traced as well, so an exception a mod or vanilla constructs itself shows where.
                if self.state.trace.is_some() {
                    let class = self.class_name(&exception);
                    let message = self.message_of(&exception);
                    self.print_trace(&class, message.as_deref());
                }
                Thrown(exception)
            }
            None => self.null_pointer(),
        }
    }

    /// The text of an exception as Java would print it, with its class and message.
    pub fn describe(&mut self, thrown: &Thrown) -> String {
        let class = self.class_name(&thrown.0);
        let message = self.message_of(&thrown.0);
        let text = match message {
            Some(message) => format!("{}: {message}", class.replace('/', ".")),
            None => class.replace('/', "."),
        };
        // The cause, as a stack trace's "Caused by" would show it (an ExceptionInInitializerError says little alone).
        let cause = match &*thrown.0.borrow() {
            Kind::Throwable { cause, .. } => cause.clone(),
            _ => None,
        };
        match cause {
            Some(cause) if !cause.same(&thrown.0) => format!("{text}, caused by {}", self.describe(&Thrown(cause))),
            _ => text,
        }
    }

    pub fn message_of(&self, obj: &Obj) -> Option<String> {
        match &*obj.borrow() {
            Kind::Throwable { message, .. } => message.clone(),
            Kind::Instance { fields, .. } => fields
                .iter()
                .find(|(name, _)| *name == jdk::MESSAGE_FIELD)
                .and_then(|(_, value)| value.r())
                .and_then(|text| text.as_str()),
            _ => None,
        }
    }

    // ---- classes ----

    /// The class name as a `'static` name, without allocating for the common kinds.
    pub fn class_name_static(&self, obj: &Obj) -> &'static str {
        let common = match &*obj.borrow() {
            Kind::Instance { class, .. } => Some(class.name),
            Kind::Str(_) => Some("java/lang/String"),
            Kind::Builder(_) => Some("java/lang/StringBuilder"),
            Kind::Boxed(boxed) => Some(boxed.class()),
            Kind::Lambda(lambda) => Some(lambda.interface),
            Kind::Map(_) => Some("java/util/HashMap"),
            Kind::List(_) => Some("java/util/ArrayList"),
            Kind::Set(_) => Some("java/util/HashSet"),
            Kind::Iter { .. } => Some("java/util/Iterator"),
            Kind::Optional(_) => Some("java/util/Optional"),
            Kind::Stream(_) => Some("java/util/stream/Stream"),
            Kind::Uuid(_) => Some("java/util/UUID"),
            Kind::Class(_) => Some("java/lang/Class"),
            Kind::Entry { .. } => Some("java/util/AbstractMap$SimpleEntry"),
            _ => None,
        };
        match common {
            Some(name) => name,
            None => crate::cache::intern(&self.class_name(obj)),
        }
    }

    pub fn class_name(&self, obj: &Obj) -> String {
        match &*obj.borrow() {
            Kind::Instance { class, .. } => class.name.to_owned(),
            Kind::Str(_) => "java/lang/String".to_owned(),
            Kind::Builder(_) => "java/lang/StringBuilder".to_owned(),
            Kind::Boxed(boxed) => boxed.class().to_owned(),
            Kind::Array(Array::Ref(element, _)) => format!("[L{element};"),
            Kind::Array(_) => "[I".to_owned(),
            Kind::Lambda(lambda) => lambda.interface.to_owned(),
            Kind::Map(_) => "java/util/HashMap".to_owned(),
            Kind::List(_) => "java/util/ArrayList".to_owned(),
            Kind::Set(_) => "java/util/HashSet".to_owned(),
            Kind::Iter { .. } => "java/util/Iterator".to_owned(),
            Kind::MapView(_, part) => if *part == b'V' { "java/util/ArrayList" } else { "java/util/HashSet" }.to_owned(),
            Kind::Optional(_) => "java/util/Optional".to_owned(),
            Kind::Atomic(_) => "java/util/concurrent/atomic/AtomicInteger".to_owned(),
            Kind::Random(_) => "java/util/Random".to_owned(),
            Kind::Comparator(_) => "java/util/Comparator".to_owned(),
            Kind::Stream(_) => "java/util/stream/Stream".to_owned(),
            Kind::Path(_) => "java/nio/file/Path".to_owned(),
            Kind::Reader { .. } => "java/io/BufferedReader".to_owned(),
            Kind::InBytes { class, .. } | Kind::OutBytes { class, .. } => class.clone(),
            Kind::Resource { .. } => "java/nio/file/Path".to_owned(),
            Kind::Attributes(_) => "java/nio/file/attribute/BasicFileAttributes".to_owned(),
            Kind::Member(member) => crate::reflect::class_name_of_member(member).to_owned(),
            Kind::Handle(_) => "java/lang/invoke/MethodHandle".to_owned(),
            Kind::Reference(_) => "java/lang/ref/WeakReference".to_owned(),
            Kind::Failed(_) => "java/util/concurrent/CompletableFuture$Failed".to_owned(),
            Kind::MethodType(_) => "java/lang/invoke/MethodType".to_owned(),
            Kind::Duration(_) => "java/time/Duration".to_owned(),
            Kind::TimeUnit(..) => "java/util/concurrent/TimeUnit".to_owned(),
            Kind::FieldUpdater(..) => "java/util/concurrent/atomic/AtomicReferenceFieldUpdater".to_owned(),
            Kind::Instant(_) => "java/time/Instant".to_owned(),
            Kind::Local8601(_, 1) => "java/time/LocalDate".to_owned(),
            Kind::Local8601(_, 2) => "java/time/LocalTime".to_owned(),
            Kind::Local8601(..) => "java/time/LocalDateTime".to_owned(),
            Kind::Formatter(_) => "java/time/format/DateTimeFormatter".to_owned(),
            Kind::Type(found) => crate::reflect::type_class(found).to_owned(),
            Kind::Annotated(found) => crate::reflect::annotated_class(found).to_owned(),
            Kind::Annotation(annotation) => crate::reflect::class_of_descriptor(annotation.descriptor),
            Kind::NumberFormat(_) => "java/text/DecimalFormat".to_owned(),
            Kind::Buffer(buffer) => crate::buffers::class_name(buffer).to_owned(),
            Kind::CharBuf { .. } => "java/nio/CharBuffer".to_owned(),
            Kind::BigInt(_) => "java/math/BigInteger".to_owned(),
            Kind::Decimal(..) => "java/math/BigDecimal".to_owned(),
            Kind::Hex { .. } => "java/util/HexFormat".to_owned(),
            Kind::Entry { .. } => "java/util/AbstractMap$SimpleEntry".to_owned(),
            Kind::Boss(bar) => if bar.server { "net/minecraft/server/level/ServerBossEvent" } else { "net/minecraft/world/BossEvent" }.to_owned(),
            Kind::BitSet(_) => "java/util/BitSet".to_owned(),
            Kind::Thread { .. } => "java/lang/Thread".to_owned(),
            Kind::Proxy(..) => "jdk/proxy/$Proxy0".to_owned(),
            Kind::Writer { path: None, inner: None, .. } => "java/io/StringWriter".to_owned(),
            Kind::Writer { .. } => "java/io/BufferedWriter".to_owned(),
            Kind::Composite(_) => "java/util/function/Function".to_owned(),
            Kind::Local { scoped: true, .. } => "java/lang/ScopedValue".to_owned(),
            Kind::Local { .. } => "java/lang/ThreadLocal".to_owned(),
            Kind::Carrier(_) => "java/lang/ScopedValue$Carrier".to_owned(),
            Kind::Pattern(_) => "java/util/regex/Pattern".to_owned(),
            Kind::Matcher(_) => "java/util/regex/Matcher".to_owned(),
            Kind::Collector(_) => "java/util/stream/Collector".to_owned(),
            Kind::Future(_) => "java/util/concurrent/CompletableFuture".to_owned(),
            Kind::Uuid(_) => "java/util/UUID".to_owned(),
            Kind::Class(_) => "java/lang/Class".to_owned(),
            Kind::Throwable { class, .. } | Kind::Uninit(class) | Kind::Opaque(class) => class.clone(),
            Kind::Mc(handle) => handle.class().to_owned(),
        }
    }

    /// The superclass and interfaces of a class, from the mod's own classes or the JDK and Minecraft classes Calcite knows.
    fn supertypes(&self, class: &str) -> Vec<String> {
        if let Some(info) = self.state.class(class) {
            let mut supers = vec![info.super_name.to_owned()];
            supers.extend(info.interfaces.iter().map(|name| (*name).to_owned()));
            return supers;
        }
        if let Some(known) = crate::jdk_classes::find(class) {
            let mut supers = vec![known.super_name.to_owned()];
            supers.extend(known.interfaces.iter().map(|name| (*name).to_owned()));
            supers.extend(jdk::supertypes(class).iter().map(|name| (*name).to_owned()));
            return supers;
        }
        jdk::supertypes(class).iter().chain(mc::supertypes(class)).chain(crate::reflect::supertypes(class).unwrap_or_default()).map(|name| (*name).to_owned()).collect()
    }

    /// The first superclass of a mod class that is not one of the mod's own (the game or JDK class it extends).
    pub fn outside_ancestor(&self, class: &str) -> String {
        self.outside_ancestor_static(class).to_owned()
    }

    /// `outside_ancestor` without copying: the superclass names of converted classes are `'static`.
    pub fn outside_ancestor_static<'n>(&self, class: &'n str) -> &'n str
    where
        'static: 'n,
    {
        let mut current: &'n str = class;
        while let Some(info) = self.state.class(current) {
            current = info.super_name;
        }
        current
    }

    pub fn is_subclass(&self, class: &str, of: &str) -> bool {
        if class == of || of == "java/lang/Object" {
            return true;
        }
        if let Some(known) = self.state.subclasses.get(&[class, of]) {
            return known;
        }
        let found = self.search_subclass(class, of);
        self.state.subclasses.insert(&[class, of], found);
        found
    }

    fn search_subclass(&self, class: &str, of: &str) -> bool {
        let mut pending = vec![class.to_owned()];
        let mut seen = HashSet::new();
        while let Some(next) = pending.pop() {
            if next == of {
                return true;
            }
            if seen.insert(next.clone()) {
                pending.extend(self.supertypes(&next));
            }
        }
        false
    }

    pub fn instance_of(&self, value: &Ref, class: &str) -> bool {
        let Some(obj) = value else {
            return false;
        };
        let own = self.class_name(obj);
        if self.is_subclass(&own, class) {
            return true;
        }
        // Lambdas implement the interface they were made for, and Calcite's handles stand in for several
        // Minecraft types at once (a player is also a living entity, an entity and a command source).
        match &*obj.borrow() {
            Kind::Lambda(lambda) => self.is_subclass(lambda.interface, class),
            Kind::Mc(handle) => handle.is_a(class) || crate::mixin::adds_interface(self, handle.class(), class),
            Kind::Opaque(_) => !self.state.classes.contains_key(class),
            Kind::Annotation(_) => class == "java/lang/annotation/Annotation",
            Kind::Proxy(interfaces, _) => class == "java/lang/reflect/Proxy" || interfaces.iter().any(|interface| self.is_subclass(interface, class)),
            _ => false,
        }
    }

    pub fn check_cast(&self, value: Ref, class: &str) -> JResult<Ref> {
        let Some(obj) = &value else {
            return Ok(value);
        };
        // Only casts the runtime can be sure about fail. A cast to a type outside the mod that Calcite models loosely
        // passes, as the bytecode was checked by javac against the real classes.
        let own_class = self.state.classes.contains_key(class);
        let mod_object = matches!(&*obj.borrow(), Kind::Instance { .. });
        // Casts to these JDK value classes are checked too: Calcite knows exactly what can be one.
        let value_class = matches!(
            class,
            "java/lang/String" | "java/lang/Integer" | "java/lang/Long" | "java/lang/Double" | "java/lang/Float" | "java/lang/Boolean" | "java/lang/Character" | "java/lang/Short" | "java/lang/Byte" | "java/lang/Number" | "java/lang/StringBuilder"
        ) && !matches!(&*obj.borrow(), Kind::Opaque(_) | Kind::Mc(_));
        if (own_class || mod_object || value_class) && !self.instance_of(&value, class) {
            let message = format!("class {} cannot be cast to class {}", self.class_name(obj).replace('/', "."), class.replace('/', "."));
            return Err(self.throwable("java/lang/ClassCastException", Some(message)));
        }
        Ok(value)
    }

    /// Runs a class's static initializer the first time the class is used, as the JVM does.
    pub fn init(&mut self, class: &'static str) -> JResult<()> {
        if self.state.initialized.contains(class) {
            return Ok(());
        }
        self.state.initialized.insert(class);
        let Some(info) = self.state.class(class) else {
            return Ok(());
        };
        if self.state.classes.contains_key(info.super_name) {
            self.init(info.super_name)?;
        }
        for field in info.fields.iter().filter(|field| field.is_static) {
            let value = match &field.constant {
                Some(Constant::Int(value)) => Value::I(*value),
                Some(Constant::Long(value)) => Value::J(*value),
                Some(Constant::Float(value)) => Value::F(*value),
                Some(Constant::Double(value)) => Value::D(*value),
                Some(Constant::Str(text)) => Value::R(Some(self.intern(text))),
                None => default_of(field.descriptor),
            };
            self.set_static(info.name, field.name, value);
        }
        if let Some(code) = info.method("<clinit>", "()V").and_then(|method| method.code)
            && let Err(thrown) = self.enter(code, &[])
        {
            // As the JVM does: an exception (not an Error) escaping a static initializer becomes an
            // ExceptionInInitializerError, which is a LinkageError that callers such as Guava catch.
            let class_name = self.class_name(&thrown.0);
            if self.is_subclass(&class_name, "java/lang/Error") {
                return Err(thrown);
            }
            return Err(Thrown(Obj::new(Kind::Throwable { class: "java/lang/ExceptionInInitializerError".to_owned(), message: None, cause: Some(thrown.0) })));
        }
        // Vanilla classes converted without their static set-up (which belongs to a JVM) get Calcite's.
        crate::mc::replaced_init(self, info.name)
    }

    pub fn get_static(&mut self, class: &'static str, field: &'static str, descriptor: &str) -> JResult<Value> {
        if self.state.classes.contains_key(class) {
            self.init(class)?;
            return Ok(match self.state.statics.get(&(class, field)) {
                Some(slot) => self.state.static_values[*slot].clone(),
                None => default_of(descriptor),
            });
        }
        if let Some(found) = self.state.outside_statics.get(&(class, field)) {
            return Ok(found.clone());
        }
        // Constants outside the mod keep their identity, as `==` on enum constants such as EnvType.SERVER needs.
        let found = mc::get_static(self, class, field, descriptor)?;
        self.state.outside_statics.insert((class, field), found.clone());
        Ok(found)
    }

    pub fn put_static(&mut self, class: &'static str, field: &'static str, value: Value) -> JResult<()> {
        if self.state.classes.contains_key(class) {
            self.init(class)?;
            self.set_static(class, field, value);
            return Ok(());
        }
        // A public static field of a class outside the mods (a library's switch, say): kept, and read back.
        self.state.outside_statics.insert((class, field), value);
        Ok(())
    }

    fn set_static(&mut self, class: &'static str, field: &'static str, value: Value) {
        let slot = self.static_slot(class, field, None);
        self.state.static_values[slot] = value;
    }

    /// The slot of a converted class's static field, made (holding its type's default) the first time.
    fn static_slot(&mut self, class: &'static str, field: &'static str, descriptor: Option<&str>) -> usize {
        if let Some(slot) = self.state.statics.get(&(class, field)) {
            return *slot;
        }
        let slot = self.state.static_values.len();
        self.state.static_values.push(descriptor.map_or(Value::Void, default_of));
        self.state.statics.insert((class, field), slot);
        slot
    }

    // ---- call and field sites ----
    //
    // A converted call or field access carries a number of its own (given out by calcite-modport), under which the
    // runtime keeps what the site found last: the receiver's class and the code it ran, the slot of a static field,
    // or where a field is among an object's fields. The next time, a check of that answer replaces the search.

    fn site(&mut self, id: usize) -> &mut Site {
        if id >= self.state.sites.len() {
            self.state.sites.resize(id + 1, Site::default());
        }
        &mut self.state.sites[id]
    }

    /// `invoke` for a virtual or interface call at site `id`.
    pub fn invoke_at(&mut self, id: usize, call: Call, owner: &'static str, name: &'static str, descriptor: &'static str, args: &[Value]) -> JResult<Value> {
        if self.state.profile.is_none()
            && let Some(Value::R(Some(obj))) = args.first()
        {
            let class = match &*obj.borrow() {
                Kind::Instance { class, .. } => Some(*class),
                _ => None,
            };
            if let Some(class) = class {
                let key = std::ptr::from_ref(class) as usize;
                if let Some(site) = self.state.sites.get(id)
                    && site.key == key
                    && let Some(code) = site.code
                {
                    return self.enter(code, args);
                }
                if let Some(code) = self.find_method_at(class.name, name, descriptor).and_then(|method| method.code) {
                    let site = self.site(id);
                    site.key = key;
                    site.code = Some(code);
                    return self.enter(code, args);
                }
            } else if let Some(class) = jdk_receiver_class(obj)
                && !self.state.classes.contains_key(owner)
            {
                // A JDK object the bridge models (no converted class can answer): the native it reaches is kept,
                // as `invoke` would find it through the bridge every time.
                let key = class.as_ptr() as usize;
                if let Some(site) = self.state.sites.get(id)
                    && site.key == key
                    && let Some(native) = site.native
                {
                    return self.run_bridge_native(native, descriptor, args);
                }
                if let Some(native) = mc::native_for_receiver(self, class, owner, name, descriptor) {
                    let site = self.site(id);
                    site.key = key;
                    site.code = None;
                    site.native = Some(native);
                    return self.run_bridge_native(native, descriptor, args);
                }
            }
        }
        self.invoke(call, owner, name, descriptor, args)
    }

    /// A native found for a call site, run as `bridge` runs one.
    fn run_bridge_native(&mut self, native: crate::jdk::Native, descriptor: &'static str, args: &[Value]) -> JResult<Value> {
        if self.depth >= MAX_DEPTH {
            return Err(self.throwable("java/lang/StackOverflowError", None));
        }
        self.depth += 1;
        let result = stacker::maybe_grow(RED_ZONE, STACK_SEGMENT, || mc::run_cached_native(native, self, descriptor, args));
        self.depth -= 1;
        result
    }

    /// `init` before a direct static call at site `id`: done once per site.
    pub fn init_at(&mut self, id: usize, class: &'static str) -> JResult<()> {
        if self.state.sites.get(id).is_some_and(|site| site.key == 1) {
            return Ok(());
        }
        self.init(class)?;
        self.site(id).key = 1;
        Ok(())
    }

    /// `get_static` at site `id`.
    pub fn get_static_at(&mut self, id: usize, class: &'static str, field: &'static str, descriptor: &str) -> JResult<Value> {
        if let Some(site) = self.state.sites.get(id)
            && site.slot != 0
        {
            return Ok(self.state.static_values[site.slot - 1].clone());
        }
        if !self.state.classes.contains_key(class) {
            return self.get_static(class, field, descriptor);
        }
        self.init(class)?;
        let slot = self.static_slot(class, field, Some(descriptor));
        if matches!(self.state.static_values[slot], Value::Void) {
            self.state.static_values[slot] = default_of(descriptor);
        }
        self.site(id).slot = slot + 1;
        Ok(self.state.static_values[slot].clone())
    }

    /// `put_static` at site `id`.
    pub fn put_static_at(&mut self, id: usize, class: &'static str, field: &'static str, value: Value) -> JResult<()> {
        if let Some(site) = self.state.sites.get(id)
            && site.slot != 0
        {
            self.state.static_values[site.slot - 1] = value;
            return Ok(());
        }
        if !self.state.classes.contains_key(class) {
            return self.put_static(class, field, value);
        }
        self.init(class)?;
        let slot = self.static_slot(class, field, None);
        self.state.static_values[slot] = value;
        self.site(id).slot = slot + 1;
        Ok(())
    }

    /// `get_field` at site `id`: the field is looked for first where it was last time.
    pub fn get_field_at(&mut self, id: usize, owner: &'static str, name: &'static str, descriptor: &str, target: &Ref) -> JResult<Value> {
        if let Some(obj) = target
            && let Kind::Instance { fields, .. } = &*obj.borrow()
        {
            let hint = self.state.sites.get(id).map_or(0, |site| site.slot);
            if let Some((field, value)) = fields.get(hint)
                && *field == name
            {
                return Ok(value.clone());
            }
            return Ok(match fields.iter().position(|(field, _)| *field == name) {
                Some(at) => {
                    let value = fields[at].1.clone();
                    self.site(id).slot = at;
                    value
                }
                None => default_of(descriptor),
            });
        }
        self.get_field(owner, name, descriptor, target)
    }

    /// `put_field` at site `id`.
    pub fn put_field_at(&mut self, id: usize, owner: &'static str, name: &'static str, target: &Ref, value: Value) -> JResult<()> {
        if let Some(obj) = target
            && let Kind::Instance { fields, .. } = &mut *obj.borrow_mut()
        {
            let hint = self.state.sites.get(id).map_or(0, |site| site.slot);
            if let Some(slot) = fields.get_mut(hint)
                && slot.0 == name
            {
                slot.1 = value;
                return Ok(());
            }
            match fields.iter().position(|(field, _)| *field == name) {
                Some(at) => {
                    fields[at].1 = value;
                    self.site(id).slot = at;
                }
                None => {
                    self.site(id).slot = fields.len();
                    fields.push((name, value));
                }
            }
            return Ok(());
        }
        self.put_field(owner, name, target, value)
    }

    // ---- objects ----

    pub fn intern(&mut self, text: &'static str) -> Obj {
        self.state.interned.entry(text).or_insert_with(|| Obj::string(text)).clone()
    }

    pub fn new_object(&mut self, class: &'static str) -> JResult<Ref> {
        if mc::is_client_class(class) {
            return Err(mc::client_class_error(self, class));
        }
        if let Some(info) = self.state.class(class) {
            self.init(class)?;
            return Ok(Some(Obj::new(Kind::Instance { class: info, fields: Vec::new() })));
        }
        Ok(Some(Obj::new(Kind::Uninit(class.to_owned()))))
    }

    pub fn get_field(&mut self, owner: &'static str, name: &'static str, descriptor: &str, target: &Ref) -> JResult<Value> {
        let Some(obj) = target else {
            if self.state.trace.is_some() {
                eprintln!("[trace]   (reading {owner}.{name} of null)");
            }
            return Err(self.null_pointer());
        };
        if let Kind::Instance { fields, .. } = &*obj.borrow() {
            return Ok(fields.iter().find(|(field, _)| *field == name).map_or_else(|| default_of(descriptor), |(_, value)| value.clone()));
        }
        mc::get_field(self, owner, name, descriptor, obj)
    }

    /// `BlockState.initCache()` from converted code: deferred. Building the shape caches of every vanilla state is
    /// most of the game's block bootstrap, and Calcite's own world code never reads them, so a state builds its
    /// caches the first time converted code reads one of them (`state_field`).
    pub fn defer_state_cache(&mut self, args: &[Value]) -> JResult<Value> {
        let Some(obj) = args.first().and_then(Value::r) else {
            return Err(self.null_pointer());
        };
        if let Kind::Instance { fields, .. } = &mut *obj.borrow_mut() {
            fields.retain(|(name, _)| *name != STATE_CACHE_MARK);
        }
        Ok(Value::Void)
    }

    /// A read of one of the fields `initCache` fills, which first builds the state's caches if nothing has yet.
    pub fn state_field(&mut self, owner: &'static str, name: &'static str, descriptor: &str, target: &Ref) -> JResult<Value> {
        if let Some(obj) = target {
            let pending = match &mut *obj.borrow_mut() {
                Kind::Instance { fields, .. } if !fields.iter().any(|(field, _)| *field == STATE_CACHE_MARK) => {
                    fields.push((STATE_CACHE_MARK, Value::I(1)));
                    true
                }
                _ => false,
            };
            if pending
                && let Err(thrown) = self.invoke(Call::Virtual, "net/minecraft/world/level/block/state/BlockBehaviour$BlockStateBase", "initCache", "()V", &[Value::R(target.clone())])
            {
                // Not built after all: the next read tries again rather than finding half-filled caches.
                if let Kind::Instance { fields, .. } = &mut *obj.borrow_mut() {
                    fields.retain(|(name, _)| *name != STATE_CACHE_MARK);
                }
                if self.state.trace.is_some() {
                    let state = self.to_string(obj).unwrap_or_default();
                    eprintln!("[trace]   (building the caches of block state {state} failed)");
                }
                return Err(thrown);
            }
        }
        self.get_field(owner, name, descriptor, target)
    }

    pub fn put_field(&mut self, owner: &'static str, name: &'static str, target: &Ref, value: Value) -> JResult<()> {
        let Some(obj) = target else {
            return Err(self.null_pointer());
        };
        if let Kind::Instance { fields, .. } = &mut *obj.borrow_mut() {
            match fields.iter_mut().find(|(field, _)| *field == name) {
                Some(slot) => slot.1 = value,
                None => fields.push((name, value)),
            }
            return Ok(());
        }
        mc::put_field(self, owner, name, obj, value)
    }

    // ---- arrays ----

    pub fn new_array(&mut self, kind: u8, length: i32) -> JResult<Ref> {
        let length = self.array_length_checked(length)?;
        Ok(Some(Obj::new(Kind::Array(Array::of_kind(kind, length)))))
    }

    pub fn new_ref_array(&mut self, element: &str, length: i32) -> JResult<Ref> {
        let length = self.array_length_checked(length)?;
        Ok(Some(Obj::new(Kind::Array(Array::Ref(element.to_owned(), vec![None; length])))))
    }

    pub fn new_multi_array(&mut self, descriptor: &str, lengths: &[i32]) -> JResult<Ref> {
        let element = &descriptor[1..];
        let length = self.array_length_checked(lengths[0])?;
        if lengths.len() == 1 {
            return match element.as_bytes()[0] {
                b'L' | b'[' => self.new_ref_array(element.trim_start_matches('L').trim_end_matches(';'), lengths[0]),
                kind => self.new_array(kind, lengths[0]),
            };
        }
        let mut items = Vec::with_capacity(length);
        for _ in 0..length {
            items.push(self.new_multi_array(element, &lengths[1..])?);
        }
        Ok(Some(Obj::new(Kind::Array(Array::Ref(element.to_owned(), items)))))
    }

    fn array_length_checked(&self, length: i32) -> JResult<usize> {
        usize::try_from(length).map_err(|_| self.throwable("java/lang/NegativeArraySizeException", Some(length.to_string())))
    }

    pub fn array_length(&self, array: &Ref) -> JResult<i32> {
        let Some(obj) = array else {
            return Err(self.null_pointer());
        };
        match &*obj.borrow() {
            Kind::Array(items) => Ok(items.len() as i32),
            _ => Err(self.throwable("java/lang/ClassCastException", Some("not an array".to_owned()))),
        }
    }

    pub fn array_load(&self, array: &Ref, index: i32) -> JResult<Value> {
        let Some(obj) = array else {
            return Err(self.null_pointer());
        };
        match &*obj.borrow() {
            Kind::Array(items) => match usize::try_from(index).ok().filter(|index| *index < items.len()) {
                Some(index) => Ok(items.get(index)),
                None => Err(self.out_of_bounds(index, items.len())),
            },
            _ => Err(self.throwable("java/lang/ClassCastException", Some("not an array".to_owned()))),
        }
    }

    pub fn array_store(&self, array: &Ref, index: i32, value: Value) -> JResult<()> {
        let Some(obj) = array else {
            return Err(self.null_pointer());
        };
        match &mut *obj.borrow_mut() {
            Kind::Array(items) => match usize::try_from(index).ok().filter(|index| *index < items.len()) {
                Some(index) => {
                    items.set(index, &value);
                    Ok(())
                }
                None => Err(self.out_of_bounds(index, items.len())),
            },
            _ => Err(self.throwable("java/lang/ClassCastException", Some("not an array".to_owned()))),
        }
    }

    fn out_of_bounds(&self, index: i32, length: usize) -> Thrown {
        self.throwable("java/lang/ArrayIndexOutOfBoundsException", Some(format!("Index {index} out of bounds for length {length}")))
    }

    // ---- arithmetic that can throw ----

    pub fn idiv(&self, left: i32, right: i32) -> JResult<i32> {
        if right == 0 {
            return Err(self.throwable("java/lang/ArithmeticException", Some("/ by zero".to_owned())));
        }
        Ok(left.wrapping_div(right))
    }

    pub fn irem(&self, left: i32, right: i32) -> JResult<i32> {
        if right == 0 {
            return Err(self.throwable("java/lang/ArithmeticException", Some("/ by zero".to_owned())));
        }
        Ok(left.wrapping_rem(right))
    }

    pub fn ldiv(&self, left: i64, right: i64) -> JResult<i64> {
        if right == 0 {
            return Err(self.throwable("java/lang/ArithmeticException", Some("/ by zero".to_owned())));
        }
        Ok(left.wrapping_div(right))
    }

    pub fn lrem(&self, left: i64, right: i64) -> JResult<i64> {
        if right == 0 {
            return Err(self.throwable("java/lang/ArithmeticException", Some("/ by zero".to_owned())));
        }
        Ok(left.wrapping_rem(right))
    }

    // ---- calls ----

    /// Calls a converted method, guarding against runaway recursion the way the JVM's stack limit does.
    pub fn enter(&mut self, code: crate::class::MethodFn, args: &[Value]) -> JResult<Value> {
        if self.depth >= MAX_DEPTH {
            return Err(self.throwable("java/lang/StackOverflowError", None));
        }
        self.depth += 1;
        if let Some(stack) = &mut self.state.trace {
            stack.push(code);
        }
        // Converted methods can recurse as deeply as Java code does; the native stack grows in segments as needed.
        let started = self.state.profile.is_some().then(std::time::Instant::now);
        let result = stacker::maybe_grow(RED_ZONE, STACK_SEGMENT, || code(self, args));
        if let Some(started) = started {
            let entry = self.state.profile_time.entry(code as usize).or_default();
            entry.0 += 1;
            entry.1 += started.elapsed();
        }
        if let Some(stack) = &mut self.state.trace {
            stack.pop();
        }
        self.depth -= 1;
        result
    }

    /// Finds a method in a mod class or its mod superclasses and interfaces.
    pub fn find_method(&self, class: &str, name: &str, descriptor: &str) -> Option<&'static MethodInfo> {
        if let Some(found) = self.state.methods_found.get(&[class, name, descriptor]) {
            return found;
        }
        let found = self.search_method(class, name, descriptor);
        self.state.methods_found.insert(&[class, name, descriptor], found);
        found
    }

    /// `find_method` for the `'static` names a call site passes.
    pub fn find_method_at(&self, class: &'static str, name: &'static str, descriptor: &'static str) -> Option<&'static MethodInfo> {
        if let Some(found) = self.state.methods_at.get([class, name, descriptor]) {
            return found;
        }
        let found = self.find_method(class, name, descriptor);
        self.state.methods_at.insert([class, name, descriptor], found);
        found
    }

    fn search_method(&self, class: &str, name: &str, descriptor: &str) -> Option<&'static MethodInfo> {
        let mut pending = vec![class.to_owned()];
        let mut seen = HashSet::new();
        let mut abstract_match = None;
        while let Some(next) = pending.pop() {
            if !seen.insert(next.clone()) {
                continue;
            }
            let Some(info) = self.state.class(&next) else {
                continue;
            };
            if let Some(method) = info.method(name, descriptor) {
                if method.code.is_some() {
                    return Some(method);
                }
                abstract_match.get_or_insert(method);
            }
            // Superclass first, then interfaces, so a class's own chain wins over default methods.
            pending.extend(info.interfaces.iter().rev().map(|name| (*name).to_owned()));
            pending.push(info.super_name.to_owned());
        }
        abstract_match
    }

    pub fn invoke(&mut self, call: Call, owner: &'static str, name: &'static str, descriptor: &'static str, args: &[Value]) -> JResult<Value> {
        if let Some(profile) = &mut self.state.profile {
            *profile.entry((owner, name)).or_default() += 1;
        }
        match call {
            Call::Static => {
                if self.state.classes.contains_key(owner) {
                    self.init(owner)?;
                    if let Some(code) = self.find_method_at(owner, name, descriptor).and_then(|method| method.code) {
                        return self.enter(code, args);
                    }
                }
                self.bridge(call, owner, name, descriptor, args)
            }
            Call::Special => {
                if self.state.classes.contains_key(owner)
                    && let Some(code) = self.find_method_at(owner, name, descriptor).and_then(|method| method.code)
                {
                    return self.enter(code, args);
                }
                self.bridge(call, owner, name, descriptor, args)
            }
            Call::Virtual | Call::Interface => {
                let receiver = args.first().and_then(Value::r);
                let Some(obj) = receiver else {
                    if self.state.trace.is_some() {
                        eprintln!("[trace]   (null receiver calling {owner}.{name}{descriptor})");
                    }
                    return Err(self.null_pointer());
                };
                let instance_class = match &*obj.borrow() {
                    Kind::Instance { class, .. } => Some(class.name),
                    _ => None,
                };
                if let Some(class) = instance_class
                    && let Some(code) = self.find_method_at(class, name, descriptor).and_then(|method| method.code)
                {
                    return self.enter(code, args);
                }
                let proxy = match &*obj.borrow() {
                    Kind::Proxy(interfaces, handler) => Some((interfaces.clone(), handler.clone())),
                    _ => None,
                };
                // Object's final methods (getClass, wait, notify) are not proxied.
                if let Some((interfaces, handler)) = proxy
                    && !matches!(name, "getClass" | "wait" | "notify" | "notifyAll")
                {
                    return crate::reflect::proxy_call(self, &interfaces, &handler, owner, name, descriptor, args);
                }
                let lambda = match &*obj.borrow() {
                    Kind::Lambda(lambda) => Some(lambda.clone()),
                    _ => None,
                };
                if let Some(lambda) = lambda {
                    // The lambda's own method, unless this is a default method of its interface with the same name
                    // and other parameters (an overload that calls the abstract one).
                    let same_shape = crate::descriptor::parameter_count(descriptor) == usize::from(lambda.shape.erased_count);
                    if lambda.method == name && same_shape {
                        return self.call_lambda(&lambda, &args[1..]);
                    }
                    if let Some(code) = self.find_method(lambda.interface, name, descriptor).and_then(|method| method.code) {
                        return self.enter(code, args);
                    }
                    if lambda.method == name {
                        return self.call_lambda(&lambda, &args[1..]);
                    }
                }
                // A default method of a converted interface, called on an object Calcite models natively (a
                // DataFixerUpper Codec default such as fieldOf on a game codec): the interface's own code runs.
                if instance_class.is_none()
                    && self.state.classes.contains_key(owner)
                    && let Some(code) = self.find_method_at(owner, name, descriptor).and_then(|method| method.code)
                {
                    let native = self.bridge_native(owner, name, descriptor, &obj);
                    if !native {
                        return self.enter(code, args);
                    }
                }
                self.bridge(call, owner, name, descriptor, args)
            }
        }
    }

    /// Whether the bridge has its own version of a method for this receiver (which then wins over an interface's
    /// default method).
    fn bridge_native(&self, owner: &str, name: &str, descriptor: &str, receiver: &Obj) -> bool {
        let class = self.class_name(receiver);
        mc::lookup(&class, name, descriptor).is_some() || (mc::lookup(owner, name, descriptor).is_some() && !self.state.classes.contains_key(owner))
    }

    /// A call into the JDK, the game or a loader through the bridge. Natives can call back into mod code, so they
    /// count towards the stack depth too.
    fn bridge(&mut self, call: Call, owner: &'static str, name: &'static str, descriptor: &'static str, args: &[Value]) -> JResult<Value> {
        if self.depth >= MAX_DEPTH {
            return Err(self.throwable("java/lang/StackOverflowError", None));
        }
        self.depth += 1;
        let result = stacker::maybe_grow(RED_ZONE, STACK_SEGMENT, || mc::call(self, call, owner, name, descriptor, args));
        self.depth -= 1;
        // With tracing on, say which call into the JDK or game raised a null pointer (Java's own helpful message).
        if self.state.trace.is_some()
            && let Err(thrown) = &result
            && self.class_name(&thrown.0) == "java/lang/NullPointerException"
            && self.message_of(&thrown.0).is_none_or(|message| message.is_empty())
        {
            let receiver_null = args.first().is_some_and(|first| first.r().is_none()) && call != Call::Static;
            eprintln!("[trace]   (null pointer in {owner}.{name}{descriptor}{})", if receiver_null { ": the receiver is null" } else { "" });
        }
        result
    }

    /// Calls whatever single-method object a mod handed over: a lambda, or an instance of one of its classes that
    /// implements the callback interface.
    pub fn call_functional(&mut self, callback: &Obj, method: &'static str, descriptor: &'static str, args: &[Value]) -> JResult<Value> {
        let keys = match &*callback.borrow() {
            Kind::Comparator(keys) => Some(keys.clone()),
            _ => None,
        };
        if let Some(keys) = keys {
            return jdk::compare_with(self, &keys, &args[0], &args[1]).map(Value::I);
        }
        let composite = match &*callback.borrow() {
            Kind::Composite(composite) => Some(composite.clone()),
            _ => None,
        };
        if let Some(composite) = composite {
            return self.call_composite(&composite, args);
        }
        let lambda = match &*callback.borrow() {
            Kind::Lambda(lambda) => Some(lambda.clone()),
            _ => None,
        };
        if let Some(lambda) = lambda {
            return self.call_lambda(&lambda, args);
        }
        let mut full = vec![Value::of(callback.clone())];
        full.extend_from_slice(args);
        self.invoke(Call::Interface, "java/lang/Object", method, descriptor, &full)
    }

    fn call_composite(&mut self, composite: &crate::value::Composite, args: &[Value]) -> JResult<Value> {
        use crate::value::Composite;
        let any = "(Ljava/lang/Object;)Ljava/lang/Object;";
        Ok(match composite {
            Composite::And(left, right) => {
                let passed = self.call_functional(left, "test", any, args)?.z() && self.call_functional(right, "test", any, args)?.z();
                Value::I(i32::from(passed))
            }
            Composite::Or(left, right) => {
                let passed = self.call_functional(left, "test", any, args)?.z() || self.call_functional(right, "test", any, args)?.z();
                Value::I(i32::from(passed))
            }
            Composite::Negate(inner) => Value::I(i32::from(!self.call_functional(inner, "test", any, args)?.z())),
            Composite::Constant(value) => value.clone(),
            Composite::Identity => args.first().cloned().unwrap_or_default(),
            Composite::Then(first, second) => {
                let middle = self.call_functional(first, "apply", any, args)?;
                self.call_functional(second, "apply", any, &[middle])?
            }
            Composite::Both(first, second) => {
                self.call_functional(first, "accept", any, args)?;
                self.call_functional(second, "accept", any, args)?;
                Value::Void
            }
            Composite::Collect(list) => {
                if let Kind::List(items) = &mut *list.borrow_mut() {
                    items.push(args.first().cloned().unwrap_or_default());
                }
                Value::Void
            }
            Composite::Matches(pattern, whole) => Value::I(i32::from(crate::regex::test(self, pattern, *whole, args.first().unwrap_or(&Value::Void))?)),
            Composite::IsEqual(target) => Value::I(i32::from(jdk::equals(self, target, args.first().unwrap_or(&Value::Void))?)),
        })
    }

    pub fn call_lambda(&mut self, lambda: &Lambda, args: &[Value]) -> JResult<Value> {
        let shape = lambda.shape;
        let mut full = Vec::with_capacity(lambda.captured.len() + args.len() + 1);
        let result = match &lambda.target {
            Target::Mod { code, is_static, .. } => {
                full.extend_from_slice(&lambda.captured);
                full.extend_from_slice(args);
                adapt_to(shape.parameters, !is_static, &mut full);
                let result = self.enter(*code, &full)?;
                adapt_return_kind(shape.target_return, result)
            }
            Target::Outside { call, owner, name, descriptor } => {
                full.extend_from_slice(&lambda.captured);
                full.extend_from_slice(args);
                adapt_to(shape.parameters, *call != Call::Static, &mut full);
                let result = self.invoke(*call, owner, name, descriptor, &full)?;
                adapt_return_kind(shape.target_return, result)
            }
            Target::Construct { owner, descriptor } => {
                let object = self.new_object(owner)?;
                full.push(Value::R(object.clone()));
                full.extend_from_slice(&lambda.captured);
                full.extend_from_slice(args);
                adapt_to(shape.parameters, true, &mut full);
                self.invoke(Call::Special, owner, "<init>", descriptor, &full)?;
                Value::R(object)
            }
        };
        // A primitive the target returns is boxed as its own type (`Boolean` for `boolean`), as the JVM's adapter does.
        if matches!(shape.erased_return, b'L' | b'[') && !matches!(shape.target_return, b'L' | b'[' | b'V') {
            return Ok(box_as(shape.target_return, &result));
        }
        Ok(adapt_return_kind(shape.erased_return, result))
    }

    pub fn make_lambda(&mut self, interface: &'static str, method: &'static str, erased: &'static str, target: Target, captured: Vec<Value>) -> Ref {
        let descriptor = match &target {
            Target::Mod { descriptor, .. } | Target::Outside { descriptor, .. } | Target::Construct { descriptor, .. } => *descriptor,
        };
        let key = (descriptor.as_ptr() as usize, descriptor.len(), erased.as_ptr() as usize, erased.len(), matches!(target, Target::Construct { .. }));
        let shape = *self.state.lambda_shapes.entry(key).or_insert_with(|| crate::value::LambdaShape::of(&target, erased));
        Some(Obj::new(Kind::Lambda(std::rc::Rc::new(Lambda { interface, method, erased, target, captured, shape }))))
    }

    // ---- strings ----

    /// `String.valueOf` for a value of the given descriptor type, calling `toString` on objects.
    pub fn stringify(&mut self, descriptor: u8, value: &Value) -> JResult<String> {
        Ok(match descriptor {
            b'Z' => if value.z() { "true" } else { "false" }.to_owned(),
            b'C' => char::from_u32(value.i() as u32 & 0xFFFF).map_or_else(|| "\u{FFFD}".to_owned(), String::from),
            b'J' => value.j().to_string(),
            b'F' => calcite_java::float_to_string(value.f()),
            b'D' => calcite_java::double_to_string(value.d()),
            b'L' | b'[' => match value.r() {
                None => "null".to_owned(),
                Some(obj) => self.to_string(&obj)?,
            },
            _ => value.i().to_string(),
        })
    }

    pub fn to_string(&mut self, obj: &Obj) -> JResult<String> {
        let is_instance = matches!(&*obj.borrow(), Kind::Instance { .. });
        if is_instance {
            let result = self.invoke(Call::Virtual, "java/lang/Object", "toString", "()Ljava/lang/String;", &[Value::of(obj.clone())])?;
            return Ok(result.r().and_then(|text| text.as_str()).unwrap_or_else(|| "null".to_owned()));
        }
        Ok(jdk::text_of(self, obj))
    }

    /// The result of `makeConcatWithConstants`: `recipe` has `\u{1}` where each argument goes.
    pub fn concat(&mut self, recipe: &str, constants: &[&str], parts: &[(u8, Value)]) -> JResult<Ref> {
        let mut out = String::with_capacity(recipe.len() + parts.len() * 8);
        let mut arguments = parts.iter();
        let mut constants = constants.iter();
        for c in recipe.chars() {
            match c {
                '\u{1}' => {
                    if let Some((descriptor, value)) = arguments.next() {
                        out.push_str(&self.stringify(*descriptor, value)?);
                    }
                }
                '\u{2}' => {
                    if let Some(constant) = constants.next() {
                        out.push_str(constant);
                    }
                }
                c => out.push(c),
            }
        }
        Ok(Some(Obj::string(out)))
    }

    pub fn strings_equal(left: &Ref, right: &Ref) -> bool {
        match (left, right) {
            (Some(left), Some(right)) => left.same(right) || Self::cached_box_equal(left, right),
            (None, None) => true,
            _ => false,
        }
    }

    /// Boxes Java hands out from its caches (`Integer.valueOf` from -128 to 127, both `Boolean`s, ...) are the same
    /// object whenever their values are equal, and vanilla relies on it (`state.getValue(AGE) == defaultAge` in
    /// `Block.getShapeForEachState`). The runtime boxes afresh each time, so `==` compares those by value.
    fn cached_box_equal(left: &Obj, right: &Obj) -> bool {
        use crate::value::Boxed;
        let cached = |boxed: &Boxed| match *boxed {
            Boxed::Int(value) => (-128..=127).contains(&value),
            Boxed::Long(value) => (-128..=127).contains(&value),
            Boxed::Short(value) => (-128..=127).contains(&value),
            Boxed::Char(value) => value <= 127,
            Boxed::Byte(_) | Boxed::Bool(_) => true,
            Boxed::Float(_) | Boxed::Double(_) => false,
        };
        match (&*left.borrow(), &*right.borrow()) {
            (Kind::Boxed(a), Kind::Boxed(b)) => a == b && cached(a),
            _ => false,
        }
    }

    pub fn next_random(&mut self) -> f64 {
        // SplitMix64 is plenty for Math.random: mods only use it for dice and chances.
        self.state.random = self.state.random.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state.random;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z >> 11) as f64 / (1u64 << 53) as f64
    }

    // ---- events ----

    pub fn listen(&mut self, event: &str, handler: Handler) {
        let mod_index = self.state.current;
        self.state.listeners.entry(event.to_owned()).or_default().push(Listener { mod_index, handler });
    }

    pub fn loader(&self) -> Loader {
        self.state.mods.get(self.state.current).map_or(Loader::Fabric, |def| def.loader)
    }

    /// Registers an object's `@SubscribeEvent` methods, as NeoForge's `EVENT_BUS.register(object)` does.
    pub fn register_subscriber(&mut self, target: &Obj) {
        let (class, receiver) = match &*target.borrow() {
            Kind::Instance { class, .. } => (Some(class.name.to_owned()), Some(target.clone())),
            Kind::Class(name) => (Some(name.clone()), None),
            _ => (None, None),
        };
        let Some(class) = class.and_then(|name| self.state.class(&name)) else {
            return;
        };
        for method in class.methods {
            if let (Some(event), Some(code)) = (method.subscribes, method.code)
                && method.is_static == receiver.is_none()
            {
                self.listen(&mc::neoforge_event_key(event), Handler::Method { code, receiver: receiver.clone() });
            }
        }
    }

    /// Starts every mod: runs Fabric initializers and constructs NeoForge `@Mod` classes.
    /// Runs vanilla's own registration of its content, when the game's definition classes were converted with the
    /// mods (blocks, items, fluids...): as the game's bootstrap does, before any mod registers its own, so the game's
    /// entries keep their ids and the mods' come after them.
    pub fn bootstrap_vanilla(&mut self) -> Vec<String> {
        const CONTENT: &[&str] = &[
            "net/minecraft/sounds/SoundEvents",
            "net/minecraft/world/level/material/Fluids",
            "net/minecraft/world/level/block/Blocks",
            "net/minecraft/world/entity/EntityTypes",
            "net/minecraft/world/item/Items",
            "net/minecraft/world/level/block/entity/BlockEntityType",
            "net/minecraft/world/inventory/MenuType",
            "net/minecraft/world/item/crafting/RecipeType",
            "net/minecraft/world/item/crafting/RecipeSerializer",
            "net/minecraft/core/component/DataComponents",
        ];
        let mut errors = Vec::new();
        // The game version, as the server's main sets it first.
        if self.state.classes.contains_key("net/minecraft/SharedConstants")
            && let Err(thrown) = self.invoke(Call::Static, "net/minecraft/SharedConstants", "tryDetectVersion", "()V", &[])
        {
            errors.push(format!("the game version could not be read: {}", self.describe(&thrown)));
        }
        for class in CONTENT {
            if !self.state.classes.contains_key(class) {
                continue;
            }
            let started = std::time::Instant::now();
            if let Err(thrown) = self.init(class) {
                errors.push(format!("vanilla {class} failed to load: {}", self.describe(&thrown)));
            }
            if self.state.trace.is_some() {
                eprintln!("[trace] vanilla {class} loaded in {:?}", started.elapsed());
            }
        }
        errors.extend(self.load_vanilla_registries());
        errors
    }

    /// The rest of vanilla's registry contents (game events, attribute types, worldgen types...): every loader
    /// `BuiltInRegistries` queued, as its `createContents` runs them. Without this those classes load whenever
    /// first used, after the registries froze, and fail to register.
    fn load_vanilla_registries(&mut self) -> Vec<String> {
        const REGISTRIES: &str = "net/minecraft/core/registries/BuiltInRegistries";
        if !self.state.classes.contains_key(REGISTRIES) {
            return Vec::new();
        }
        let started = std::time::Instant::now();
        let loaders = match self.get_static(REGISTRIES, "LOADERS", "Ljava/util/Map;") {
            Ok(Value::R(Some(map))) => match crate::order::map_entries_of(self, &map) {
                Ok(entries) => entries,
                Err(thrown) => return vec![format!("vanilla's registry loaders could not be read: {}", self.describe(&thrown))],
            },
            Ok(_) => return Vec::new(),
            Err(thrown) => return vec![format!("vanilla's registries failed to load: {}", self.describe(&thrown))],
        };
        let mut errors = Vec::new();
        // Registries whose contents live in vanilla code Calcite answers itself (worldgen, dialogs, game tests...):
        // they stay empty, as without this pass, so they are listed once rather than reported one by one.
        let mut unconverted = Vec::new();
        for (key, loader) in loaders {
            if let Err(thrown) = self.invoke(Call::Interface, "java/util/function/Supplier", "get", "()Ljava/lang/Object;", &[loader]) {
                let name = match key.r() {
                    Some(key) => self.to_string(&key).unwrap_or_default(),
                    None => String::new(),
                };
                let error = self.describe(&thrown);
                if error.starts_with("java.lang.UnsupportedOperationException: Calcite has no Rust version") {
                    unconverted.push(name);
                } else {
                    errors.push(format!("vanilla registry {name} failed to load: {error}"));
                }
            }
        }
        if self.state.trace.is_some() {
            eprintln!("[trace] vanilla registry loaders ran in {:?}", started.elapsed());
            if !unconverted.is_empty() {
                eprintln!("[trace] {} vanilla registries stay empty (their contents are not converted): {}", unconverted.len(), unconverted.join(", "));
            }
        }
        errors
    }

    /// Runs a converted program's `static main(String[])` (a `Main` entrypoint, such as one of Calcite's data
    /// extractors) with the given arguments. The error is the Java exception the program ended with.
    pub fn run_main(&mut self, class: &str, args: &[String]) -> Result<(), String> {
        let Some(info) = self.state.class(class) else {
            return Err(format!("{class} is not among the converted classes"));
        };
        let Some(code) = self.find_method(info.name, "main", "([Ljava/lang/String;)V").and_then(|method| method.code) else {
            return Err(format!("{class} has no main(String[])"));
        };
        let array = Obj::new(Kind::Array(Array::Ref("java/lang/String".to_owned(), args.iter().map(|arg| Some(Obj::string(arg.clone()))).collect())));
        let ran = self.init(info.name).and_then(|()| self.enter(code, &[Value::of(array)]));
        ran.map(|_| ()).map_err(|thrown| self.describe(&thrown))
    }

    pub fn start_mods(&mut self, mut report: impl FnMut(&ModDef, &str)) {
        if let Some(first) = self.state.mods.first().copied() {
            for error in self.bootstrap_vanilla() {
                report(first, &error);
            }
        }
        // Libraries converted with the mods have nothing to start.
        for index in 0..self.state.mods.len() {
            let def = self.state.mods[index];
            self.state.current = index;
            for entrypoint in def.entrypoints {
                let started = match entrypoint {
                    Entrypoint::Initializer(class) => self.construct(class, "()V", &[]).and_then(|object| {
                        let call = |rt: &mut Rt<'_>, descriptor| {
                            rt.invoke(Call::Interface, "net/fabricmc/api/ModInitializer", "onInitialize", descriptor, &[Value::of(object.clone())])
                        };
                        let quilt = self.find_method(class, "onInitialize", "(Lorg/quiltmc/loader/api/ModContainer;)V").is_some();
                        if quilt {
                            self.invoke(Call::Virtual, class, "onInitialize", "(Lorg/quiltmc/loader/api/ModContainer;)V", &[Value::of(object.clone()), Value::of(Obj::mc(Mc::ModContainer(def.id)))])
                        } else {
                            call(self, "()V")
                        }
                        .map(|_| ())
                    }),
                    Entrypoint::ModClass(class) => self.construct_mod_class(class, def.id).map(|_| ()),
                    Entrypoint::Subscriber(class) => {
                        self.init(class).map(|()| self.register_subscriber(&Obj::class(class)))
                    }
                    Entrypoint::Main(_) => Ok(()),
                };
                if let Err(thrown) = started {
                    let text = self.describe(&thrown);
                    report(def, &text);
                }
            }
        }
        // Once every mod has registered its content, the registries are frozen, as Fabric freezes them after the
        // mods' initializers: that binds each entry's value, which is how the game reads entries back.
        if let Some(first) = self.state.mods.first().copied() {
            for error in self.freeze_registries() {
                report(first, &error);
            }
        }
    }

    /// Freezes the built-in registries as the game's bootstrap does (`BuiltInRegistries.freeze`): the root registry,
    /// then each registry with its bootstrapped tags bound empty. A registry the converted game left unfilled, or
    /// that cannot be frozen, is skipped with an error; the others are still frozen. Done once.
    pub fn freeze_registries(&mut self) -> Vec<String> {
        const REGISTRIES: &str = "net/minecraft/core/registries/BuiltInRegistries";
        const REGISTRY: &str = "net/minecraft/core/Registry";
        const MAPPED: &str = "net/minecraft/core/MappedRegistry";
        if self.state.registries_frozen || !self.state.classes.contains_key(REGISTRIES) || self.find_method(MAPPED, "freeze", "()Lnet/minecraft/core/Registry;").is_none() {
            return Vec::new();
        }
        self.state.registries_frozen = true;
        let mut errors = Vec::new();
        for (registry, owner, ids) in [("BLOCK", "net/minecraft/world/level/block/Block", "BLOCK_STATE_REGISTRY"), ("FLUID", "net/minecraft/world/level/material/Fluid", "FLUID_STATE_REGISTRY")] {
            if let Err(thrown) = self.number_late_states(registry, owner, ids) {
                errors.push(format!("the states of mods' {} entries could not be numbered: {}", registry.to_lowercase(), self.describe(&thrown)));
            }
        }
        let frozen = (|| -> JResult<Vec<Value>> {
            let root = self.get_static(REGISTRIES, "REGISTRY", "Lnet/minecraft/core/Registry;")?;
            self.invoke(Call::Interface, REGISTRY, "freeze", "()Lnet/minecraft/core/Registry;", std::slice::from_ref(&root))?;
            let items = crate::inherit::elements(self, &root)?;
            Ok(items)
        })();
        let registries = match frozen {
            Ok(registries) => registries,
            Err(thrown) => return vec![format!("the root registry could not be frozen: {}", self.describe(&thrown))],
        };
        for registry in registries {
            let result = (|| -> JResult<()> {
                if let Some(obj) = registry.r()
                    && self.instance_of(&Some(obj), MAPPED)
                {
                    self.invoke(Call::Virtual, MAPPED, "bindAllTagsToEmpty", "()V", std::slice::from_ref(&registry))?;
                }
                self.invoke(Call::Interface, REGISTRY, "freeze", "()Lnet/minecraft/core/Registry;", std::slice::from_ref(&registry))?;
                Ok(())
            })();
            if let Err(thrown) = result {
                let text = self.describe(&thrown);
                if self.state.trace.is_some() {
                    eprintln!("[trace] a registry could not be frozen: {text}");
                }
                errors.push(format!("a registry could not be frozen: {text}"));
            }
        }
        if let Err(thrown) = self.bind_default_components() {
            errors.push(format!("the default components of items could not be bound: {}", self.describe(&thrown)));
        }
        errors
    }

    /// Binds the default components of the game's and the mods' items (and other holders with components), as the
    /// game does once its registries load: `Item.components()` throws until then. The data-driven registries the
    /// initializers refer to (damage type tags, say) are stand-ins, as the converted game does not load them.
    fn bind_default_components(&mut self) -> JResult<()> {
        const INITIALIZERS: &str = "net/minecraft/core/component/DataComponentInitializers";
        if !self.state.classes.contains_key(INITIALIZERS) {
            return Ok(());
        }
        let initializers = self.get_static("net/minecraft/core/registries/BuiltInRegistries", "DATA_COMPONENT_INITIALIZERS", "Lnet/minecraft/core/component/DataComponentInitializers;")?;
        let provider = crate::mc::value(crate::mc::Mc::MinecraftValue(crate::mc::STAND_IN_REGISTRIES));
        let pending = self.invoke(Call::Virtual, INITIALIZERS, "build", "(Lnet/minecraft/core/HolderLookup$Provider;)Ljava/util/List;", &[initializers, provider])?;
        for each in crate::inherit::elements(self, &pending)? {
            self.invoke(Call::Interface, "net/minecraft/core/component/DataComponentInitializers$PendingComponents", "apply", "()V", &[each])?;
        }
        Ok(())
    }

    /// Gives the states of blocks (or fluids) registered after vanilla's bootstrap their ids, in registry order, as
    /// Fabric API does for mods' entries (vanilla numbers only its own, in `Blocks` and `Fluids`): a Fabric client
    /// numbers them the same way.
    fn number_late_states(&mut self, registry: &'static str, owner: &'static str, ids: &'static str) -> JResult<()> {
        const ID_MAPPER: &str = "net/minecraft/core/IdMapper";
        let entries = self.get_static("net/minecraft/core/registries/BuiltInRegistries", registry, "Lnet/minecraft/core/DefaultedRegistry;")?;
        let mapper = self.get_static(owner, ids, "Lnet/minecraft/core/IdMapper;")?;
        for entry in crate::inherit::elements(self, &entries)? {
            let definition = self.invoke(Call::Virtual, owner, "getStateDefinition", "()Lnet/minecraft/world/level/block/state/StateDefinition;", &[entry])?;
            let states = self.invoke(Call::Virtual, "net/minecraft/world/level/block/state/StateDefinition", "getPossibleStates", "()Lcom/google/common/collect/ImmutableList;", &[definition])?;
            for state in crate::inherit::elements(self, &states)? {
                let known = self.invoke(Call::Virtual, ID_MAPPER, "getId", "(Ljava/lang/Object;)I", &[mapper.clone(), state.clone()])?;
                if matches!(known, Value::I(-1)) {
                    self.invoke(Call::Virtual, ID_MAPPER, "add", "(Ljava/lang/Object;)V", &[mapper.clone(), state])?;
                }
            }
        }
        Ok(())
    }

    fn construct(&mut self, class: &'static str, descriptor: &'static str, args: &[Value]) -> JResult<Obj> {
        let object = self.new_instance(class, descriptor, args)?;
        self.state.instances.push(object.clone());
        Ok(object)
    }

    /// `new Class(args)`: a new object, built by the constructor with this descriptor.
    pub fn new_instance(&mut self, class: &'static str, descriptor: &'static str, args: &[Value]) -> JResult<Obj> {
        let object = self.new_object(class)?.ok_or_else(|| self.null_pointer())?;
        let mut full = vec![Value::of(object.clone())];
        full.extend_from_slice(args);
        self.invoke(Call::Special, class, "<init>", descriptor, &full)?;
        Ok(object)
    }

    /// NeoForge passes the mod's event bus, container and dist to whichever constructor the `@Mod` class declares.
    fn construct_mod_class(&mut self, class: &'static str, id: &'static str) -> JResult<Obj> {
        let Some(info) = self.state.class(class) else {
            return Err(self.unsupported(class));
        };
        let constructor = info.methods.iter().find(|method| method.name == "<init>").map(|method| method.descriptor).unwrap_or("()V");
        let args: Vec<Value> = crate::descriptor::parameters(constructor)
            .iter()
            .map(|parameter| match *parameter {
                "Lnet/neoforged/bus/api/IEventBus;" | "Lnet/minecraftforge/eventbus/api/IEventBus;" => Value::of(Obj::mc(Mc::EventBus { game: false })),
                "Lnet/neoforged/fml/ModContainer;" => Value::of(Obj::mc(Mc::ModContainer(id))),
                "Lnet/neoforged/api/distmarker/Dist;" => Value::of(Obj::mc(Mc::Dist)),
                "Lnet/minecraftforge/fml/javafmlmod/FMLJavaModLoadingContext;" => Value::of(Obj::mc(Mc::LoadingContext)),
                _ => Value::null(),
            })
            .collect();
        self.construct(class, constructor, &args)
    }
}

pub fn default_of(descriptor: &str) -> Value {
    match descriptor.as_bytes().first() {
        Some(b'J') => Value::J(0),
        Some(b'F') => Value::F(0.0),
        Some(b'D') => Value::D(0.0),
        Some(b'L' | b'[') => Value::null(),
        _ => Value::I(0),
    }
}

/// `adapt_arguments` on arguments the caller owns, given the parameters' kinds (`LambdaShape::parameters`): only
/// values of the wrong shape are replaced.
fn adapt_to(kinds: &[u8], has_receiver: bool, args: &mut [Value]) {
    let offset = usize::from(has_receiver);
    for (arg, &kind) in args.iter_mut().skip(offset).zip(kinds) {
        let fits = match (kind, &*arg) {
            (b'L' | b'[', Value::R(_)) | (b'J', Value::J(_)) | (b'F', Value::F(_)) | (b'D', Value::D(_)) => true,
            (b'Z' | b'B' | b'S' | b'C' | b'I', Value::I(_)) => true,
            _ => false,
        };
        if !fits {
            *arg = conform(kind, arg);
        }
    }
}

/// `adapt_return` given the return type's first byte.
fn adapt_return_kind(kind: u8, value: Value) -> Value {
    match kind {
        b'V' => Value::Void,
        kind => conform(kind, &value),
    }
}

/// Converts arguments to what a method's descriptor expects, unboxing and boxing the way `LambdaMetafactory` does.
pub fn adapt_arguments(descriptor: &str, has_receiver: bool, args: &[Value]) -> Vec<Value> {
    let parameters = crate::descriptor::parameters(descriptor);
    let mut out = Vec::with_capacity(args.len());
    let offset = usize::from(has_receiver);
    for (index, arg) in args.iter().enumerate() {
        let Some(parameter) = index.checked_sub(offset).and_then(|at| parameters.get(at)) else {
            out.push(arg.clone());
            continue;
        };
        out.push(conform(parameter.as_bytes()[0], arg));
    }
    out
}

/// Boxes a primitive as the wrapper of its own type.
pub fn box_as(kind: u8, value: &Value) -> Value {
    let boxed = match kind {
        b'Z' => Boxed::Bool(value.i() != 0),
        b'B' => Boxed::Byte(value.i() as i8),
        b'S' => Boxed::Short(value.i() as i16),
        b'C' => Boxed::Char(value.i() as u16),
        b'J' => Boxed::Long(value.j()),
        b'F' => Boxed::Float(value.f()),
        b'D' => Boxed::Double(value.d()),
        _ => Boxed::Int(value.i()),
    };
    Value::of(Obj::new(Kind::Boxed(boxed)))
}

/// Makes a value fit a descriptor type: primitives become boxes where an object is expected, and the other way round.
pub fn conform(kind: u8, value: &Value) -> Value {
    match (kind, value) {
        (b'L' | b'[', Value::R(_)) => value.clone(),
        (b'L' | b'[', Value::I(_)) => Value::of(Obj::new(Kind::Boxed(Boxed::Int(value.i())))),
        (b'L' | b'[', Value::J(_)) => Value::of(Obj::new(Kind::Boxed(Boxed::Long(value.j())))),
        (b'L' | b'[', Value::F(_)) => Value::of(Obj::new(Kind::Boxed(Boxed::Float(value.f())))),
        (b'L' | b'[', Value::D(_)) => Value::of(Obj::new(Kind::Boxed(Boxed::Double(value.d())))),
        (b'L' | b'[', Value::Void) => Value::null(),
        (b'J', _) => Value::J(value.j()),
        (b'F', _) => Value::F(value.f()),
        (b'D', _) => Value::D(value.d()),
        (_, _) => Value::I(value.i()),
    }
}
