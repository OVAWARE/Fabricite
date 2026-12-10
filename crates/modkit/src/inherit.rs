//! Mod classes that extend JDK classes.
//!
//! A mod class extending a concrete JDK class (`HashMap`, `ArrayList`, `Thread`, ...) gets a hidden base object of
//! that class, made by the JDK constructor; inherited methods run on the base. A mod class extending an abstract JDK
//! class (`AbstractMap`, `AbstractList`, ...) or implementing a collection interface inherits methods written in
//! terms of the ones it defines (`size`, `iterator`, `get`, `entrySet`), as in the JDK.

use crate::class::JResult;
use crate::jdk::{self, Native, boolean, string};
use crate::rt::{Call, Rt};
use crate::value::{Array, Kind, Obj, Value};

/// The field holding the base object.
pub const BASE_FIELD: &str = "\0base";

/// JDK classes whose constructor makes an object the mod subclass keeps as its base.
pub fn has_base(owner: &str) -> bool {
    matches!(
        owner,
        "java/util/HashMap"
            | "java/util/LinkedHashMap"
            | "java/util/TreeMap"
            | "java/util/concurrent/ConcurrentHashMap"
            | "java/util/ArrayList"
            | "java/util/LinkedList"
            | "java/util/HashSet"
            | "java/util/LinkedHashSet"
            | "java/util/TreeSet"
            | "java/util/ArrayDeque"
            | "java/util/Properties"
            | "java/util/Random"
            | "java/lang/ThreadLocal"
            | "java/lang/Thread"
            | "java/io/FilterReader"
            | "java/io/FilterWriter"
            | "java/io/FilterInputStream"
            | "java/io/FilterOutputStream"
            | "java/io/BufferedInputStream"
            | "java/io/BufferedOutputStream"
            | "java/io/DataInputStream"
            | "java/io/DataOutputStream"
            | "java/io/ByteArrayInputStream"
            | "java/io/ByteArrayOutputStream"
            | "java/io/BufferedReader"
            | "java/io/PushbackReader"
            | "java/io/LineNumberReader"
            | "net/minecraft/world/BossEvent"
            | "net/minecraft/server/level/ServerBossEvent"
            | "java/util/concurrent/atomic/AtomicInteger"
            | "java/util/concurrent/atomic/AtomicLong"
            | "java/util/concurrent/atomic/AtomicBoolean"
            | "java/util/concurrent/atomic/AtomicReference"
            | "java/util/AbstractMap$SimpleEntry"
            | "java/lang/ref/WeakReference"
            | "java/lang/ref/SoftReference"
            | "java/util/AbstractMap$SimpleImmutableEntry"
    )
}

pub fn base_of(obj: &Obj) -> Option<Obj> {
    match &*obj.borrow() {
        Kind::Instance { fields, .. } => fields.iter().find(|(name, _)| *name == BASE_FIELD).and_then(|(_, value)| value.r()),
        _ => None,
    }
}

/// Runs the JDK constructor for a mod object's base and keeps the result.
pub fn construct_base(rt: &mut Rt<'_>, owner: &'static str, descriptor: &'static str, native: Native, args: &[Value]) -> JResult<Value> {
    let base = Obj::new(Kind::Uninit(owner.to_owned()));
    let mut with_base = args.to_vec();
    with_base[0] = Value::of(base.clone());
    native(rt, descriptor, &with_base)?;
    // A thread's run is the mod class's own.
    if let Kind::Thread { outer, .. } = &mut *base.borrow_mut() {
        *outer = args[0].r();
    }
    rt.put_field(owner, BASE_FIELD, &args[0].r(), Value::of(base))?;
    Ok(Value::Void)
}

fn is_collection(owner: &str) -> bool {
    matches!(
        owner,
        "java/util/AbstractCollection" | "java/util/AbstractList" | "java/util/AbstractSet" | "java/util/AbstractQueue" | "java/util/AbstractSequentialList" | "java/util/Collection" | "java/util/List" | "java/util/Set" | "java/util/Queue" | "java/util/Deque" | "java/util/SortedSet" | "java/util/NavigableSet" | "java/lang/Iterable" | "java/util/SequencedCollection"
    )
}

fn is_map(owner: &str) -> bool {
    matches!(owner, "java/util/AbstractMap" | "java/util/Map" | "java/util/SortedMap" | "java/util/NavigableMap" | "java/util/SequencedMap")
}

fn virtual_call(rt: &mut Rt<'_>, this: &Value, owner: &'static str, name: &'static str, descriptor: &'static str, args: &[Value]) -> JResult<Value> {
    let mut full = vec![this.clone()];
    full.extend_from_slice(args);
    rt.invoke(Call::Interface, owner, name, descriptor, &full)
}

/// Every element of a collection, whatever it is: a JDK collection, or a mod object with an `iterator()`.
pub fn elements(rt: &mut Rt<'_>, collection: &Value) -> JResult<Vec<Value>> {
    let obj = collection.r().ok_or_else(|| rt.null_pointer())?;
    if matches!(&*obj.borrow(), Kind::Set(_) | Kind::MapView(..)) {
        return jdk::collection_items(rt, &obj);
    }
    // A map read as a collection: its entries, as its entrySet would give them.
    if matches!(&*obj.borrow(), Kind::Map(_)) {
        let entries = crate::order::map_entries_of(rt, &obj)?;
        return Ok(entries.into_iter().map(|(key, value)| Value::of(Obj::new(Kind::Entry { key, value, map: Some(obj.clone()) }))).collect());
    }
    let direct = match &*obj.borrow() {
        Kind::List(items) | Kind::Stream(items) => Some(items.clone()),
        Kind::Array(array) => Some(array.values()),
        _ => None,
    };
    if let Some(items) = direct {
        return Ok(items);
    }
    // A mod collection: through its own iterator(), or AbstractList's get(int)/size(). Without either there is no
    // way to read it (and asking the inherited methods would only come back here).
    let class = rt.class_name(&obj);
    let has = |rt: &Rt<'_>, name: &str, descriptor: &str| rt.find_method(&class, name, descriptor).is_some_and(|method| method.code.is_some());
    // A lambda or proxy implementing Iterable (BlockPos.betweenClosed's) answers iterator() itself.
    let is_instance = matches!(&*obj.borrow(), Kind::Instance { .. });
    if is_instance && !has(rt, "iterator", "()Ljava/util/Iterator;") {
        if has(rt, "get", "(I)Ljava/lang/Object;") && has(rt, "size", "()I") {
            return list_elements(rt, collection);
        }
        let base = base_of(&obj);
        if let Some(base) = base {
            return elements(rt, &Value::of(base));
        }
        return Err(rt.unsupported(&format!("reading the collection {}", class.replace('/', "."))));
    }
    let iterator = virtual_call(rt, collection, "java/lang/Iterable", "iterator", "()Ljava/util/Iterator;", &[])?;
    let mut items = Vec::new();
    while virtual_call(rt, &iterator, "java/util/Iterator", "hasNext", "()Z", &[])?.z() {
        items.push(virtual_call(rt, &iterator, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[])?);
        if items.len() > 50_000_000 {
            return Err(rt.throwable("java/lang/OutOfMemoryError", Some("collection too large".to_owned())));
        }
    }
    Ok(items)
}

fn list_elements(rt: &mut Rt<'_>, this: &Value) -> JResult<Vec<Value>> {
    // AbstractList's iterator is built on size() and get(int).
    let size = virtual_call(rt, this, "java/util/List", "size", "()I", &[])?.i();
    let mut items = Vec::new();
    for index in 0..size.max(0) {
        items.push(virtual_call(rt, this, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::I(index)])?);
    }
    Ok(items)
}

/// Every entry of a map, whatever it is: a JDK map, or a mod object with an `entrySet()`.
pub fn entries(rt: &mut Rt<'_>, this: &Value) -> JResult<Vec<(Value, Value)>> {
    if let Some(obj) = this.r() {
        if matches!(&*obj.borrow(), Kind::Map(_)) {
            return crate::order::map_entries_of(rt, &obj);
        }
    }
    let set = virtual_call(rt, this, "java/util/Map", "entrySet", "()Ljava/util/Set;", &[])?;
    let mut pairs = Vec::new();
    for entry in elements(rt, &set)? {
        let key = virtual_call(rt, &entry, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[])?;
        let value = virtual_call(rt, &entry, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[])?;
        pairs.push((key, value));
    }
    Ok(pairs)
}

fn text(rt: &mut Rt<'_>, value: &Value) -> JResult<String> {
    match value.r() {
        Some(obj) => rt.to_string(&obj),
        None => Ok("null".to_owned()),
    }
}

/// An inherited method for a mod object without a base, or `None` when the mod must define it.
pub fn method(owner: &str, name: &str, descriptor: &str) -> Option<Native> {
    if matches!(owner, "java/util/AbstractList" | "java/util/AbstractSequentialList" | "java/util/List")
        && let Some(native) = list_method(name, descriptor)
    {
        return Some(native);
    }
    if is_collection(owner) {
        return collection_method(name, descriptor);
    }
    if is_map(owner) {
        return map_method(name, descriptor);
    }
    if owner == "java/io/Writer" || owner == "java/io/PrintWriter" {
        return writer_method(name, descriptor);
    }
    if owner == "java/io/Reader" {
        return reader_method(name, descriptor);
    }
    // AnnotatedElement's default methods, for a library's own AnnotatedType (geantyref's, say).
    if matches!(owner, "java/lang/reflect/AnnotatedElement" | "java/lang/reflect/AnnotatedType" | "java/lang/reflect/AnnotatedParameterizedType" | "java/lang/reflect/AnnotatedArrayType" | "java/lang/reflect/AnnotatedWildcardType" | "java/lang/reflect/AnnotatedTypeVariable") {
        let native: Native = match name {
            "isAnnotationPresent" => |rt, _, args| {
                let found = virtual_call(rt, &args[0], "java/lang/reflect/AnnotatedElement", "getAnnotation", "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;", &args[1..2])?;
                Ok(boolean(found.r().is_some()))
            },
            "getDeclaredAnnotation" => |rt, _, args| {
                // The declared annotation of that type: AnnotatedElement looks through getDeclaredAnnotations().
                let all = virtual_call(rt, &args[0], "java/lang/reflect/AnnotatedElement", "getDeclaredAnnotations", "()[Ljava/lang/annotation/Annotation;", &[])?;
                for annotation in elements(rt, &all)? {
                    let kind = rt.invoke(Call::Interface, "java/lang/annotation/Annotation", "annotationType", "()Ljava/lang/Class;", std::slice::from_ref(&annotation))?;
                    if kind.r().zip(args[1].r()).is_some_and(|(a, b)| a.same(&b)) {
                        return Ok(annotation);
                    }
                }
                Ok(Value::null())
            },
            _ => return None,
        };
        return Some(native);
    }
    if owner == "java/util/Iterator" && name == "forEachRemaining" {
        return Some(|rt, _, args| {
            let action = args[1].r().ok_or_else(|| rt.null_pointer())?;
            while virtual_call(rt, &args[0], "java/util/Iterator", "hasNext", "()Z", &[])?.z() {
                let item = virtual_call(rt, &args[0], "java/util/Iterator", "next", "()Ljava/lang/Object;", &[])?;
                rt.call_functional(&action, "accept", "(Ljava/lang/Object;)V", &[item])?;
            }
            Ok(Value::Void)
        });
    }
    if owner == "java/util/Iterator" && name == "remove" {
        return Some(|rt, _, _| Err(rt.throwable("java/lang/UnsupportedOperationException", Some("remove".to_owned()))));
    }
    None
}

fn all(rt: &mut Rt<'_>, this: &Value, list: bool) -> JResult<Vec<Value>> {
    if list { list_elements(rt, this) } else { elements(rt, this) }
}

/// `AbstractList`'s methods, built on the subclass's `size`, `get`, `set`, `add(int, E)` and `remove(int)`.
fn list_method(name: &str, descriptor: &str) -> Option<Native> {
    let native: Native = match (name, descriptor) {
        ("add", "(Ljava/lang/Object;)Z") => |rt, _, args| {
            let size = virtual_call(rt, &args[0], "java/util/List", "size", "()I", &[])?;
            virtual_call(rt, &args[0], "java/util/List", "add", "(ILjava/lang/Object;)V", &[size, args[1].clone()])?;
            Ok(boolean(true))
        },
        ("addAll", "(Ljava/util/Collection;)Z") => |rt, _, args| {
            let mut changed = false;
            for item in elements(rt, &args[1])? {
                let size = virtual_call(rt, &args[0], "java/util/List", "size", "()I", &[])?;
                virtual_call(rt, &args[0], "java/util/List", "add", "(ILjava/lang/Object;)V", &[size, item])?;
                changed = true;
            }
            Ok(boolean(changed))
        },
        ("addAll", "(ILjava/util/Collection;)Z") => |rt, _, args| {
            let mut at = args[1].i();
            let items = elements(rt, &args[2])?;
            let changed = !items.is_empty();
            for item in items {
                virtual_call(rt, &args[0], "java/util/List", "add", "(ILjava/lang/Object;)V", &[Value::I(at), item])?;
                at += 1;
            }
            Ok(boolean(changed))
        },
        ("remove", "(Ljava/lang/Object;)Z") => |rt, _, args| {
            for (index, item) in list_elements(rt, &args[0])?.iter().enumerate() {
                if jdk::equals(rt, item, &args[1])? {
                    virtual_call(rt, &args[0], "java/util/List", "remove", "(I)Ljava/lang/Object;", &[Value::I(index as i32)])?;
                    return Ok(boolean(true));
                }
            }
            Ok(boolean(false))
        },
        ("removeIf", _) => |rt, _, args| {
            let filter = args[1].r().ok_or_else(|| rt.null_pointer())?;
            let items = list_elements(rt, &args[0])?;
            let mut removed = 0;
            for (index, item) in items.into_iter().enumerate() {
                if rt.call_functional(&filter, "test", "(Ljava/lang/Object;)Z", &[item])?.z() {
                    virtual_call(rt, &args[0], "java/util/List", "remove", "(I)Ljava/lang/Object;", &[Value::I((index - removed) as i32)])?;
                    removed += 1;
                }
            }
            Ok(boolean(removed > 0))
        },
        ("clear", "()V") => |rt, _, args| {
            let size = virtual_call(rt, &args[0], "java/util/List", "size", "()I", &[])?.i();
            for index in (0..size).rev() {
                virtual_call(rt, &args[0], "java/util/List", "remove", "(I)Ljava/lang/Object;", &[Value::I(index)])?;
            }
            Ok(Value::Void)
        },
        ("lastIndexOf", _) => |rt, _, args| {
            for (index, item) in list_elements(rt, &args[0])?.iter().enumerate().rev() {
                if jdk::equals(rt, item, &args[1])? {
                    return Ok(Value::I(index as i32));
                }
            }
            Ok(Value::I(-1))
        },
        ("equals", _) => |rt, _, args| {
            let Some(other) = args[1].r() else { return Ok(boolean(false)) };
            if args[0].r().is_some_and(|this| this.same(&other)) {
                return Ok(boolean(true));
            }
            if !rt.instance_of(&Some(other.clone()), "java/util/List") {
                return Ok(boolean(false));
            }
            let mine = list_elements(rt, &args[0])?;
            let theirs = elements(rt, &args[1])?;
            if mine.len() != theirs.len() {
                return Ok(boolean(false));
            }
            for (left, right) in mine.iter().zip(&theirs) {
                if !jdk::equals(rt, left, right)? {
                    return Ok(boolean(false));
                }
            }
            Ok(boolean(true))
        },
        ("sort", _) => |rt, _, args| {
            let mut items = list_elements(rt, &args[0])?;
            let comparator = args[1].r();
            jdk::sort_with(rt, &mut items, comparator)?;
            for (index, item) in items.into_iter().enumerate() {
                virtual_call(rt, &args[0], "java/util/List", "set", "(ILjava/lang/Object;)Ljava/lang/Object;", &[Value::I(index as i32), item])?;
            }
            Ok(Value::Void)
        },
        ("replaceAll", _) => |rt, _, args| {
            let operator = args[1].r().ok_or_else(|| rt.null_pointer())?;
            for (index, item) in list_elements(rt, &args[0])?.into_iter().enumerate() {
                let replaced = rt.call_functional(&operator, "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[item])?;
                virtual_call(rt, &args[0], "java/util/List", "set", "(ILjava/lang/Object;)Ljava/lang/Object;", &[Value::I(index as i32), replaced])?;
            }
            Ok(Value::Void)
        },
        ("subList", _) => |rt, _, args| {
            let items = list_elements(rt, &args[0])?;
            let (from, to) = (args[1].i(), args[2].i());
            if from < 0 || to as usize > items.len() || from > to {
                return Err(rt.throwable("java/lang/IndexOutOfBoundsException", Some(format!("fromIndex: {from}, toIndex: {to}, size: {}", items.len()))));
            }
            Ok(jdk::new_list(items[from as usize..to as usize].to_vec()))
        },
        ("contains", _) => |rt, _, args| {
            for item in list_elements(rt, &args[0])? {
                if jdk::equals(rt, &item, &args[1])? {
                    return Ok(boolean(true));
                }
            }
            Ok(boolean(false))
        },
        _ => return None,
    };
    Some(native)
}

/// Whether an object's own converted class (or a converted superclass) has the method.
fn own_method(rt: &Rt<'_>, this: &Value, name: &str, descriptor: &str) -> bool {
    let Some(obj) = this.r() else {
        return false;
    };
    let class = rt.class_name(&obj);
    rt.find_method(&class, name, descriptor).is_some_and(|method| method.code.is_some())
}

fn collection_method(name: &str, descriptor: &str) -> Option<Native> {
    let native: Native = match name {
        "isEmpty" => |rt, _, args| Ok(boolean(virtual_call(rt, &args[0], "java/util/Collection", "size", "()I", &[])?.i() == 0)),
        "contains" => |rt, _, args| {
            for item in elements(rt, &args[0])? {
                if jdk::equals(rt, &item, &args[1])? {
                    return Ok(boolean(true));
                }
            }
            Ok(boolean(false))
        },
        "containsAll" => |rt, _, args| {
            let items = elements(rt, &args[0])?;
            for wanted in elements(rt, &args[1])? {
                let mut found = false;
                for item in &items {
                    if jdk::equals(rt, item, &wanted)? {
                        found = true;
                        break;
                    }
                }
                if !found {
                    return Ok(boolean(false));
                }
            }
            Ok(boolean(true))
        },
        "addAll" => |rt, _, args| {
            let mut changed = false;
            for item in elements(rt, &args[1])? {
                changed |= virtual_call(rt, &args[0], "java/util/Collection", "add", "(Ljava/lang/Object;)Z", &[item])?.z();
            }
            Ok(boolean(changed))
        },
        // AbstractQueue's add, remove() and element() are built on the subclass's offer, poll and peek (Guava's
        // cache queues); a collection without offer cannot add.
        "add" => |rt, _, args| {
            if !own_method(rt, &args[0], "offer", "(Ljava/lang/Object;)Z") {
                return Err(rt.throwable("java/lang/UnsupportedOperationException", None));
            }
            if virtual_call(rt, &args[0], "java/util/Queue", "offer", "(Ljava/lang/Object;)Z", &args[1..2])?.z() {
                return Ok(boolean(true));
            }
            Err(rt.throwable("java/lang/IllegalStateException", Some("Queue full".to_owned())))
        },
        "remove" if descriptor == "()Ljava/lang/Object;" => |rt, _, args| {
            let head = virtual_call(rt, &args[0], "java/util/Queue", "poll", "()Ljava/lang/Object;", &[])?;
            if head.is_null() {
                return Err(rt.throwable("java/util/NoSuchElementException", None));
            }
            Ok(head)
        },
        "element" => |rt, _, args| {
            let head = virtual_call(rt, &args[0], "java/util/Queue", "peek", "()Ljava/lang/Object;", &[])?;
            if head.is_null() {
                return Err(rt.throwable("java/util/NoSuchElementException", None));
            }
            Ok(head)
        },
        "iterator" | "listIterator" => |rt, _, args| {
            let items = list_elements(rt, &args[0])?;
            Ok(Value::of(Obj::new(Kind::Iter { items, at: 0, source: None, removed: 0 })))
        },
        "forEach" => |rt, _, args| {
            let action = args[1].r().ok_or_else(|| rt.null_pointer())?;
            for item in elements(rt, &args[0])? {
                rt.call_functional(&action, "accept", "(Ljava/lang/Object;)V", &[item])?;
            }
            Ok(Value::Void)
        },
        "stream" | "parallelStream" => |rt, _, args| Ok(Value::of(Obj::new(Kind::Stream(elements(rt, &args[0])?)))),
        "toArray" => |rt, _, args| {
            let items = elements(rt, &args[0])?;
            Ok(Value::of(Obj::new(Kind::Array(Array::Ref("java/lang/Object".to_owned(), items.iter().map(Value::r).collect())))))
        },
        "toString" => |rt, _, args| {
            let mut parts = Vec::new();
            for item in elements(rt, &args[0])? {
                parts.push(if item.r().is_some_and(|obj| args[0].r().is_some_and(|this| this.identity() == obj.identity())) { "(this Collection)".to_owned() } else { text(rt, &item)? });
            }
            Ok(string(format!("[{}]", parts.join(", "))))
        },
        "indexOf" => |rt, _, args| {
            for (index, item) in all(rt, &args[0], true)?.iter().enumerate() {
                if jdk::equals(rt, item, &args[1])? {
                    return Ok(Value::I(index as i32));
                }
            }
            Ok(Value::I(-1))
        },
        "getFirst" => |rt, _, args| {
            let items = elements(rt, &args[0])?;
            items.first().cloned().ok_or_else(|| rt.throwable("java/util/NoSuchElementException", None))
        },
        "getLast" => |rt, _, args| {
            let items = elements(rt, &args[0])?;
            items.last().cloned().ok_or_else(|| rt.throwable("java/util/NoSuchElementException", None))
        },
        "hashCode" => |rt, _, args| {
            let mut hash = 1i32;
            for item in elements(rt, &args[0])? {
                hash = hash.wrapping_mul(31).wrapping_add(if item.r().is_some() { jdk::hash_code(rt, &item)? } else { 0 });
            }
            Ok(Value::I(hash))
        },
        _ => return None,
    };
    Some(native)
}

fn map_method(name: &str, descriptor: &str) -> Option<Native> {
    let _ = descriptor;
    let native: Native = match name {
        "size" => |rt, _, args| Ok(Value::I(entries(rt, &args[0])?.len() as i32)),
        "isEmpty" => |rt, _, args| Ok(boolean(virtual_call(rt, &args[0], "java/util/Map", "size", "()I", &[])?.i() == 0)),
        "get" | "getOrDefault" => |rt, _, args| {
            for (key, value) in entries(rt, &args[0])? {
                if jdk::equals(rt, &key, &args[1])? {
                    return Ok(value);
                }
            }
            Ok(args.get(2).cloned().unwrap_or_else(Value::null))
        },
        "containsKey" => |rt, _, args| {
            for (key, _) in entries(rt, &args[0])? {
                if jdk::equals(rt, &key, &args[1])? {
                    return Ok(boolean(true));
                }
            }
            Ok(boolean(false))
        },
        "containsValue" => |rt, _, args| {
            for (_, value) in entries(rt, &args[0])? {
                if jdk::equals(rt, &value, &args[1])? {
                    return Ok(boolean(true));
                }
            }
            Ok(boolean(false))
        },
        "keySet" => |rt, _, args| Ok(Value::of(Obj::new(Kind::Set(entries(rt, &args[0])?.into_iter().map(|(key, _)| key).collect())))),
        "values" => |rt, _, args| Ok(jdk::new_list(entries(rt, &args[0])?.into_iter().map(|(_, value)| value).collect())),
        "forEach" => |rt, _, args| {
            let action = args[1].r().ok_or_else(|| rt.null_pointer())?;
            for (key, value) in entries(rt, &args[0])? {
                rt.call_functional(&action, "accept", "(Ljava/lang/Object;Ljava/lang/Object;)V", &[key, value])?;
            }
            Ok(Value::Void)
        },
        "putAll" => |rt, _, args| {
            for (key, value) in entries(rt, &args[1])? {
                virtual_call(rt, &args[0], "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[key, value])?;
            }
            Ok(Value::Void)
        },
        "putIfAbsent" | "computeIfAbsent" => |rt, descriptor, args| {
            let current = virtual_call(rt, &args[0], "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[args[1].clone()])?;
            if current.r().is_some() {
                return Ok(if descriptor.contains("Function") { current } else { current });
            }
            let made = if descriptor.contains("Function") {
                let function = args[2].r().ok_or_else(|| rt.null_pointer())?;
                rt.call_functional(&function, "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[args[1].clone()])?
            } else {
                args[2].clone()
            };
            if made.r().is_some() {
                virtual_call(rt, &args[0], "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[args[1].clone(), made.clone()])?;
            }
            Ok(if descriptor.contains("Function") { made } else { Value::null() })
        },
        "put" => |rt, _, _| Err(rt.throwable("java/lang/UnsupportedOperationException", None)),
        "toString" => |rt, _, args| {
            let mut parts = Vec::new();
            for (key, value) in entries(rt, &args[0])? {
                parts.push(format!("{}={}", text(rt, &key)?, text(rt, &value)?));
            }
            Ok(string(format!("{{{}}}", parts.join(", "))))
        },
        _ => return None,
    };
    Some(native)
}

/// `Writer` methods a subclass inherits: all of them come down to `write(char[], int, int)`, as in the JDK.
fn writer_method(name: &str, descriptor: &str) -> Option<Native> {
    fn write_chars(rt: &mut Rt<'_>, this: &Value, text: &str) -> JResult<()> {
        let units: Vec<u16> = text.encode_utf16().collect();
        let length = units.len() as i32;
        let chars = Value::of(Obj::new(Kind::Array(Array::Char(units))));
        virtual_call(rt, this, "java/io/Writer", "write", "([CII)V", &[chars, Value::I(0), Value::I(length)])?;
        Ok(())
    }
    let native: Native = match (name, descriptor) {
        ("write", "(I)V") => |rt, _, args| {
            let unit = char::from_u32(args[1].i() as u32 & 0xFFFF).unwrap_or('\u{FFFD}');
            write_chars(rt, &args[0], &unit.to_string())?;
            Ok(Value::Void)
        },
        ("write", "(Ljava/lang/String;)V") => |rt, _, args| {
            let text = text(rt, &args[1])?;
            write_chars(rt, &args[0], &text)?;
            Ok(Value::Void)
        },
        ("write", "(Ljava/lang/String;II)V") => |rt, _, args| {
            let text: Vec<u16> = text(rt, &args[1])?.encode_utf16().collect();
            let (offset, length) = (args[2].i().max(0) as usize, args[3].i().max(0) as usize);
            let piece = String::from_utf16_lossy(&text[offset.min(text.len())..(offset + length).min(text.len())]);
            write_chars(rt, &args[0], &piece)?;
            Ok(Value::Void)
        },
        ("write", "([C)V") => |rt, _, args| {
            let length = args[1].r().map_or(0, |obj| match &*obj.borrow() {
                Kind::Array(array) => array.len() as i32,
                _ => 0,
            });
            virtual_call(rt, &args[0], "java/io/Writer", "write", "([CII)V", &[args[1].clone(), Value::I(0), Value::I(length)])?;
            Ok(Value::Void)
        },
        ("append", "(C)Ljava/io/Writer;") => |rt, _, args| {
            let unit = char::from_u32(args[1].i() as u32 & 0xFFFF).unwrap_or('\u{FFFD}');
            write_chars(rt, &args[0], &unit.to_string())?;
            Ok(args[0].clone())
        },
        ("append", _) => |rt, _, args| {
            let mut text = text(rt, &args[1])?;
            if args.len() > 3 {
                let units: Vec<u16> = text.encode_utf16().collect();
                let (start, end) = (args[2].i().max(0) as usize, args[3].i().max(0) as usize);
                text = String::from_utf16_lossy(&units[start.min(units.len())..end.min(units.len())]);
            }
            write_chars(rt, &args[0], &text)?;
            Ok(args[0].clone())
        },
        ("flush" | "close", _) => |_, _, _| Ok(Value::Void),
        _ => return None,
    };
    Some(native)
}

/// `Reader` methods a subclass inherits, built on `read(char[], int, int)`.
fn reader_method(name: &str, descriptor: &str) -> Option<Native> {
    let native: Native = match (name, descriptor) {
        ("read", "()I") => |rt, _, args| {
            let buffer = Value::of(Obj::new(Kind::Array(Array::Char(vec![0]))));
            let count = virtual_call(rt, &args[0], "java/io/Reader", "read", "([CII)I", &[buffer.clone(), Value::I(0), Value::I(1)])?.i();
            if count <= 0 {
                return Ok(Value::I(-1));
            }
            let unit = buffer.r().map_or(0, |obj| match &*obj.borrow() {
                Kind::Array(Array::Char(units)) => i32::from(units[0]),
                _ => 0,
            });
            Ok(Value::I(unit))
        },
        ("read", "([C)I") => |rt, _, args| {
            let length = args[1].r().map_or(0, |obj| match &*obj.borrow() {
                Kind::Array(array) => array.len() as i32,
                _ => 0,
            });
            virtual_call(rt, &args[0], "java/io/Reader", "read", "([CII)I", &[args[1].clone(), Value::I(0), Value::I(length)])
        },
        ("close" | "mark" | "reset", _) => |_, _, _| Ok(Value::Void),
        ("ready" | "markSupported", _) => |_, _, _| Ok(boolean(false)),
        _ => return None,
    };
    Some(native)
}
