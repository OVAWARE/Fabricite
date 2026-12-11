//! Which methods can ever run: rapid type analysis from the mods' entrypoints.
//!
//! Starting from what a mod loader calls (initializers, `@Mod` constructors, event subscribers, mixin handlers), every
//! call is followed: static and special calls to their one target, virtual calls to the matching method of every class
//! the program instantiates that is a subtype of the call's owner. Methods of instantiated classes that game or
//! callback code outside the conversion may call (overrides of Minecraft, loader and functional-interface methods)
//! count as reached too. Methods nothing reaches get no Rust code; classes nothing mentions are left out.

use std::collections::{HashMap, HashSet};

use crate::bytecode::{self, Invoke, Op};
use crate::classfile::{ClassFile, Constant};
use crate::model::{Batch, Entry};

pub struct Reach {
    /// (class, method index) pairs that can run.
    pub methods: HashSet<(String, usize)>,
    pub instantiated: HashSet<String>,
    /// Classes reachable code mentions in any way, with their supertypes: these keep a class table.
    pub classes: HashSet<String>,
}

impl Reach {
    pub fn reaches(&self, class: &str, index: usize) -> bool {
        self.methods.contains(&(class.to_owned(), index))
    }

    pub fn keeps(&self, class: &str) -> bool {
        self.classes.contains(class)
    }
}

const ALWAYS: &[&str] = &["toString", "equals", "hashCode", "compareTo"];

/// Supertypes outside the conversion whose methods the game, a mod loader or the runtime calls on a mod's objects.
fn called_from_outside(class: &str) -> bool {
    class.starts_with("net/minecraft/")
        || class.starts_with("net/fabricmc/")
        || class.starts_with("net/neoforged/")
        || class.starts_with("net/minecraftforge/")
        || class.starts_with("org/quiltmc/")
        || class.starts_with("com/mojang/")
        || class.starts_with("org/spongepowered/")
        // The runtime's JDK natives call back into mod objects that extend or implement JDK types (a Writer's
        // write(char[], int, int), a CharSequence's charAt, a collection's iterator).
        || (class.starts_with("java/") && class != "java/lang/Object")
        || class.starts_with("javax/")
}

struct Walker<'a> {
    batch: &'a Batch,
    methods: HashSet<(String, usize)>,
    pending: Vec<(String, usize)>,
    instantiated: HashSet<String>,
    initialized: HashSet<String>,
    mentioned: HashSet<String>,
    /// Classes reflection may construct and fill (class literals, `Class.forName`, classes of fields of those).
    reflected: HashSet<String>,
    /// Whether reachable code enumerates or constructs through reflection.
    reflection_used: bool,
    /// Whether reachable code lists methods through reflection (`getDeclaredMethods`).
    methods_listed: bool,
    /// Method names reachable code looks up by name (`getDeclaredMethod("name", ...)`).
    method_names: HashSet<String>,
    /// Owners of the virtual calls seen, by method name and descriptor.
    calls: HashMap<(String, String), HashSet<String>>,
    /// Instantiated classes that have (declare or inherit) a method, by name and descriptor.
    answerers: HashMap<(String, String), Vec<String>>,
    supertypes: HashMap<String, HashSet<String>>,
}

impl Walker<'_> {
    fn add(&mut self, class: &str, index: usize) {
        if self.methods.insert((class.to_owned(), index)) {
            self.pending.push((class.to_owned(), index));
        }
    }

    fn add_named(&mut self, class: &str, name: &str, descriptor: &str) {
        if let Some((owner, index)) = self.batch.resolve_method(class, name, descriptor) {
            self.add(&owner, index);
        }
    }

    /// Every supertype name of a class, including itself and the outside classes its chain names.
    fn supertypes_of(&mut self, class: &str) -> HashSet<String> {
        if let Some(found) = self.supertypes.get(class) {
            return found.clone();
        }
        let mut found = HashSet::new();
        let mut pending = vec![class.to_owned()];
        while let Some(next) = pending.pop() {
            if !found.insert(next.clone()) {
                continue;
            }
            if let Some(file) = self.batch.class(&next) {
                pending.extend(file.super_name.clone());
                pending.extend(file.interfaces.iter().cloned());
            }
        }
        self.supertypes.insert(class.to_owned(), found.clone());
        found
    }

    fn mention(&mut self, class: &str) {
        if self.batch.class(class).is_none() || self.mentioned.contains(class) {
            return;
        }
        for supertype in self.supertypes_of(class) {
            if self.batch.class(&supertype).is_some() {
                self.mentioned.insert(supertype);
            }
        }
        // Annotation interfaces hold the defaults reflection reads.
        let Some(file) = self.batch.class(class) else {
            return;
        };
        let annotations: Vec<String> = file
            .annotations
            .iter()
            .chain(file.fields.iter().flat_map(|field| field.annotations.iter()))
            .chain(file.methods.iter().flat_map(|method| method.annotations.iter()))
            .filter(|annotation| annotation.visible)
            .map(|annotation| calcite_modkit::descriptor::class_of(&annotation.descriptor).to_owned())
            .collect();
        for annotation in annotations {
            self.mention(&annotation);
        }
    }

    /// A class reflection may build: its constructors and annotated methods can run, and the classes of its fields
    /// (including type arguments, such as `Foo` in `List<Foo>`) may be built the same way, as Gson and config
    /// libraries do.
    fn reflect(&mut self, class: &str) {
        if self.batch.class(class).is_none() || !self.reflected.insert(class.to_owned()) {
            return;
        }
        self.instantiate(class);
        let Some(file) = self.batch.class(class) else {
            return;
        };
        let record = file.super_name.as_deref() == Some("java/lang/Record");
        let wanted: Vec<usize> = file
            .methods
            .iter()
            .enumerate()
            .filter(|(_, method)| {
                method.name == "<init>"
                    || !method.annotations.is_empty()
                    || self.method_names.contains(&method.name)
                    || (self.methods_listed && !method.name.starts_with('<'))
                    || (record && method.descriptor.starts_with("()") && file.record_components.iter().any(|(name, ..)| *name == method.name))
            })
            .map(|(index, _)| index)
            .collect();
        for index in wanted {
            self.add(class, index);
        }
        let mut field_classes = Vec::new();
        let mut current = Some(class.to_owned());
        while let Some(name) = current {
            let Some(file) = self.batch.class(&name) else {
                break;
            };
            for field in file.fields.iter().filter(|field| !field.is_static()) {
                field_classes.extend(classes_in(field.signature.as_deref().unwrap_or(&field.descriptor)));
            }
            current = file.super_name.clone();
        }
        for field_class in field_classes {
            self.reflect(&field_class);
        }
    }

    fn initialize(&mut self, class: &str) {
        if !self.initialized.insert(class.to_owned()) {
            return;
        }
        self.mention(class);
        let Some(file) = self.batch.class(class) else {
            return;
        };
        if let Some(index) = file.methods.iter().position(|method| method.name == "<clinit>") {
            self.add(class, index);
        }
        if let Some(super_name) = file.super_name.clone() {
            self.initialize(&super_name);
        }
    }

    fn instantiate(&mut self, class: &str) {
        if self.batch.class(class).is_none() || !self.instantiated.insert(class.to_owned()) {
            return;
        }
        self.initialize(class);
        // An enum's values(), which EnumSet.allOf, Class.getEnumConstants and EnumMap reach without a call in code.
        if let Some(file) = self.batch.class(class)
            && file.super_name.as_deref() == Some("java/lang/Enum")
        {
            self.add_named(class, "values", &format!("()[L{class};"));
        }
        let supertypes = self.supertypes_of(class);
        let outside_callbacks = supertypes.iter().any(|supertype| self.batch.class(supertype).is_none() && called_from_outside(supertype));
        // Every instance method this class has, declared or inherited from converted classes.
        let mut answered: Vec<(String, String)> = Vec::new();
        let mut current = Some(class.to_owned());
        let mut seen = HashSet::new();
        while let Some(name) = current {
            let Some(file) = self.batch.class(&name) else {
                break;
            };
            for method in file.methods.iter().filter(|method| !method.is_static() && !method.name.starts_with('<')) {
                if seen.insert((method.name.clone(), method.descriptor.clone())) {
                    answered.push((method.name.clone(), method.descriptor.clone()));
                }
            }
            current = file.super_name.clone();
        }
        // Default methods of the interfaces it implements.
        for supertype in &supertypes {
            let Some(file) = self.batch.class(supertype) else {
                continue;
            };
            if !file.is_interface() {
                continue;
            }
            for method in file.methods.iter().filter(|method| !method.is_static() && !method.name.starts_with('<') && method.code.is_some()) {
                if seen.insert((method.name.clone(), method.descriptor.clone())) {
                    answered.push((method.name.clone(), method.descriptor.clone()));
                }
            }
        }
        for (name, descriptor) in answered {
            let key = (name.clone(), descriptor.clone());
            self.answerers.entry(key.clone()).or_default().push(class.to_owned());
            let called = self.calls.get(&key).is_some_and(|owners| owners.iter().any(|owner| supertypes.contains(owner)));
            if called || ALWAYS.contains(&name.as_str()) || outside_callbacks {
                self.add_named(class, &name, &descriptor);
            }
        }
    }

    fn call_virtual(&mut self, owner: &str, name: &str, descriptor: &str) {
        let key = (name.to_owned(), descriptor.to_owned());
        if !self.calls.entry(key.clone()).or_default().insert(owner.to_owned()) {
            return;
        }
        let answerers = self.answerers.get(&key).cloned().unwrap_or_default();
        for class in answerers {
            if self.supertypes_of(&class).contains(owner) {
                self.add_named(&class, name, descriptor);
            }
        }
    }

    fn walk(&mut self, class: &str, index: usize) {
        let Some(file) = self.batch.class(class) else {
            return;
        };
        let method = &file.methods[index];
        for parameter in calcite_modkit::descriptor::parameters(&method.descriptor) {
            self.mention(calcite_modkit::descriptor::class_of(parameter.trim_start_matches('[')));
        }
        let Some(code) = &method.code else {
            return;
        };
        for handler in &code.handlers {
            if let Some(catch) = &handler.catch {
                self.mention(catch);
            }
        }
        let Ok(insns) = bytecode::decode(&code.bytes, file) else {
            return;
        };
        let mut last_string: Option<String> = None;
        let mut recent_string: Option<String> = None;
        for insn in insns {
            if let Op::Invoke(_, member) = &insn.op
                && member.owner == "java/lang/Class"
            {
                match member.name.as_str() {
                    "forName" => {
                        if let Some(name) = &last_string {
                            self.reflect(&name.replace('.', "/"));
                        }
                    }
                    "getDeclaredMethod" | "getMethod" => {
                        self.reflection_used = true;
                        if let Some(name) = recent_string.clone()
                            && self.method_names.insert(name)
                        {
                            self.reflected.clear();
                        }
                    }
                    "getDeclaredMethods" | "getMethods" => {
                        self.reflection_used = true;
                        if !self.methods_listed {
                            self.methods_listed = true;
                            self.reflected.clear();
                        }
                    }
                    "getDeclaredFields" | "getFields" | "getDeclaredField" | "getField" | "getDeclaredConstructor" | "getDeclaredConstructors" | "getConstructor" | "getConstructors" | "newInstance" | "getRecordComponents" => self.reflection_used = true,
                    _ => {}
                }
            }
            last_string = match &insn.op {
                Op::Ldc(Constant::Str(text)) => Some(text.clone()),
                _ => None,
            };
            if let Some(text) = &last_string {
                recent_string = Some(text.clone());
            }
            match insn.op {
                Op::Invoke(Invoke::Static | Invoke::Special, member) => {
                    self.initialize(&member.owner);
                    self.add_named(&member.owner, &member.name, &member.descriptor);
                }
                Op::Invoke(Invoke::Virtual | Invoke::Interface, member) => {
                    self.mention(&member.owner);
                    self.add_named(&member.owner, &member.name, &member.descriptor);
                    self.call_virtual(&member.owner, &member.name, &member.descriptor);
                }
                Op::New(class) => self.instantiate(&class),
                Op::GetStatic(member) | Op::PutStatic(member) => {
                    let owner = self.batch.field_owner(&member.owner, &member.name).unwrap_or(member.owner);
                    self.initialize(&owner);
                }
                Op::GetField(member) | Op::PutField(member) => self.mention(&member.owner),
                Op::CheckCast(class) | Op::InstanceOf(class) | Op::ANewArray(class) | Op::MultiANewArray(class, _) => {
                    self.mention(class.trim_start_matches('[').trim_start_matches('L').trim_end_matches(';'));
                }
                Op::Ldc(Constant::Class(name)) => {
                    // A class literal: an event bus, codec or reflection may construct it or call any annotated method.
                    let name = name.trim_start_matches('[').trim_start_matches('L').trim_end_matches(';').to_owned();
                    self.reflect(&name);
                }
                Op::InvokeDynamic { bootstrap, .. } => {
                    if let Some(bootstrap) = file.bootstraps.get(bootstrap) {
                        for argument in &bootstrap.args {
                            match argument {
                                Constant::Handle(handle) => {
                                    let member = &handle.member;
                                    if handle.kind == 8 {
                                        self.instantiate(&member.owner);
                                    }
                                    self.initialize(&member.owner);
                                    self.add_named(&member.owner, &member.name, &member.descriptor);
                                    if matches!(handle.kind, 5 | 9) {
                                        self.call_virtual(&member.owner, &member.name, &member.descriptor);
                                    }
                                }
                                Constant::Class(name) => self.mention(name),
                                _ => {}
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

/// Classes of converted libraries that the bridge constructs, so all their methods can run.
const BRIDGE_BUILT: &[&str] = &[
    "com/mojang/brigadier/exceptions/BuiltInExceptions",
    // The leaf codecs encode through JSON.
    "com/mojang/serialization/JsonOps",
    "com/mojang/serialization/DataResult",
    "com/mojang/datafixers/util/Pair",
    "com/google/gson/JsonParser",
    // NbtIo builds tags of every type from what a file holds.
    "net/minecraft/nbt/CompoundTag",
    "net/minecraft/nbt/ListTag",
    "net/minecraft/nbt/EndTag",
    "net/minecraft/nbt/ByteTag",
    "net/minecraft/nbt/ShortTag",
    "net/minecraft/nbt/IntTag",
    "net/minecraft/nbt/LongTag",
    "net/minecraft/nbt/FloatTag",
    "net/minecraft/nbt/DoubleTag",
    "net/minecraft/nbt/StringTag",
    "net/minecraft/nbt/ByteArrayTag",
    "net/minecraft/nbt/IntArrayTag",
    "net/minecraft/nbt/LongArrayTag",
    // The vanilla bootstrap (`Rt::bootstrap_vanilla`): the game version, then the built-in content.
    "net/minecraft/SharedConstants",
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
    // Frozen once the mods have registered their content (`Rt::freeze_registries`), then items' default components
    // are built and bound (`Rt::bind_default_components`, which calls `apply` on what `build` returns).
    "net/minecraft/core/MappedRegistry",
    "net/minecraft/core/component/DataComponentInitializers",
    "net/minecraft/core/component/DataComponentInitializers$1",
];

/// Works out what can run, given the mixin classes (all of whose methods are roots).
pub fn reach(batch: &Batch, mixin_classes: &HashSet<String>) -> Reach {
    let mut walker = Walker {
        batch,
        methods: HashSet::new(),
        pending: Vec::new(),
        instantiated: HashSet::new(),
        initialized: HashSet::new(),
        mentioned: HashSet::new(),
        calls: HashMap::new(),
        answerers: HashMap::new(),
        supertypes: HashMap::new(),
        reflected: HashSet::new(),
        reflection_used: false,
        methods_listed: false,
        method_names: HashSet::new(),
    };
    let mut roots: Vec<String> = Vec::new();
    for jar in batch.mods.iter().filter(|jar| !jar.library) {
        for entry in &jar.entrypoints {
            let (Entry::Initializer(class) | Entry::ModClass(class) | Entry::Subscriber(class) | Entry::Main(class)) = entry;
            roots.push(class.clone());
        }
    }
    roots.extend(mixin_classes.iter().cloned());
    // Library classes the bridge itself constructs (`CommandSyntaxException.BUILT_IN_EXCEPTIONS`).
    roots.extend(BRIDGE_BUILT.iter().filter(|class| batch.class(class).is_some()).map(|class| (*class).to_owned()));
    // Service providers (`META-INF/services`) that `ServiceLoader` constructs by name.
    let mut providers = Vec::new();
    for jar in &batch.mods {
        for (path, bytes) in &jar.resources {
            if path.starts_with("META-INF/services/") {
                for line in String::from_utf8_lossy(bytes).lines() {
                    let name = line.split('#').next().unwrap_or_default().trim();
                    if !name.is_empty() {
                        providers.push(name.replace('.', "/"));
                    }
                }
            }
        }
    }
    for class in roots {
        walker.instantiate(&class);
        if let Some(file) = batch.class(&class) {
            for index in 0..file.methods.len() {
                walker.add(&class, index);
            }
        }
    }
    for provider in providers {
        walker.reflect(&provider);
    }
    loop {
        while let Some((class, index)) = walker.pending.pop() {
            walker.mention(&class);
            walker.walk(&class, index);
        }
        // Code that lists fields or constructors through reflection may do so on any object it is handed.
        if !walker.reflection_used {
            break;
        }
        // Libraries' own objects are not what mods hand to reflection (their config and data classes are).
        let in_mod = |class: &String| batch.index.get(class).is_some_and(|(mod_index, _)| !batch.mods[*mod_index].library);
        let unreflected: Vec<String> = walker.instantiated.iter().filter(|class| !walker.reflected.contains(*class) && in_mod(class)).cloned().collect();
        if unreflected.is_empty() {
            break;
        }
        for class in unreflected {
            walker.reflect(&class);
        }
    }
    let mut classes = walker.mentioned;
    classes.extend(walker.instantiated.iter().cloned());
    for (class, _) in &walker.methods {
        classes.insert(class.clone());
    }
    Reach { methods: walker.methods, instantiated: walker.instantiated, classes }
}

/// Counts reachable methods per class, for the report.
pub fn reachable_count(reach: &Reach, class: &ClassFile) -> usize {
    (0..class.methods.len()).filter(|index| reach.reaches(&class.name, *index)).count()
}

/// Every class named in a descriptor or generic signature.
fn classes_in(signature: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes = signature.as_bytes();
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'L' && (at == 0 || matches!(bytes[at - 1], b'<' | b';' | b'[' | b'+' | b'-' | b'(' | b')' | b'>')) {
            let start = at + 1;
            let mut end = start;
            while end < bytes.len() && !matches!(bytes[end], b';' | b'<') {
                end += 1;
            }
            out.push(String::from_utf8_lossy(&bytes[start..end]).into_owned());
            at = end;
        } else {
            at += 1;
        }
    }
    out
}
