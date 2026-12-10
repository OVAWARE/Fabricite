//! `java.util.stream`, `java.util.concurrent` and other JDK APIs mods lean on, done eagerly.
//!
//! Streams are evaluated as they are built: each step produces the next list of values. That gives the same results
//! as Java's lazy pipeline for the stateless, ordered streams mods write (short-circuiting steps such as `findFirst`
//! simply stop early), without modelling spliterators.

use crate::class::JResult;
use crate::jdk::{Native, arg_str, boolean, equals, new_list, string};
use crate::rt::Rt;
use crate::value::{Array, Boxed, Kind, Obj, Value};

fn stream(items: Vec<Value>) -> Value {
    Value::of(Obj::new(Kind::Stream(items)))
}

fn items_of(rt: &mut Rt<'_>, value: &Value) -> JResult<Vec<Value>> {
    let obj = value.r().ok_or_else(|| rt.null_pointer())?;
    // Sets, maps and their views stream in Java's iteration order.
    let ordered = matches!(&*obj.borrow(), Kind::Set(_) | Kind::MapView(..));
    if ordered {
        return Ok(crate::jdk::collection_items(rt, &obj)?);
    }
    let is_map = matches!(&*obj.borrow(), Kind::Map(_));
    if is_map {
        let entries = crate::order::map_entries_of(rt, &obj)?;
        return Ok(entries.into_iter().map(|(key, value)| Value::of(Obj::new(Kind::Entry { key, value, map: Some(obj.clone()) }))).collect());
    }
    let items = match &*obj.borrow() {
        Kind::Stream(items) | Kind::List(items) => items.clone(),
        Kind::Array(array) => array.values(),
        Kind::Optional(inner) => inner.iter().map(|obj| Value::of(obj.clone())).collect(),
        _ => return Err(rt.unsupported("streaming this kind of object")),
    };
    Ok(items)
}

fn call(rt: &mut Rt<'_>, function: &Value, method: &'static str, descriptor: &'static str, args: &[Value]) -> JResult<Value> {
    let function = function.r().ok_or_else(|| rt.null_pointer())?;
    rt.call_functional(&function, method, descriptor, args)
}

fn map_with(rt: &mut Rt<'_>, args: &[Value], method: &'static str, descriptor: &'static str) -> JResult<Value> {
    let mut out = Vec::new();
    for item in items_of(rt, &args[0])? {
        out.push(call(rt, &args[1], method, descriptor, &[item])?);
    }
    Ok(stream(out))
}

fn optional(value: Option<Value>) -> Value {
    Value::of(Obj::new(Kind::Optional(value.and_then(|value| value.r()))))
}

fn number(value: &Value) -> f64 {
    value.d()
}

/// The methods of `Stream`, `IntStream`, `LongStream`, `DoubleStream` and the ways of making them.
#[allow(clippy::too_many_lines)]
/// `Stream.builder()`'s builder: a list of the elements so far.
pub fn builder_method(name: &str) -> Option<Native> {
    let native: Native = match name {
        "add" | "accept" => |rt, descriptor, args| {
            let obj = args[0].r().ok_or_else(|| rt.null_pointer())?;
            if let Kind::List(items) = &mut *obj.borrow_mut() {
                items.push(args[1].clone());
            }
            Ok(if descriptor.ends_with(")V") { Value::Void } else { args[0].clone() })
        },
        "build" => |rt, _, args| {
            let obj = args[0].r().ok_or_else(|| rt.null_pointer())?;
            let items = match &*obj.borrow() {
                Kind::List(items) => items.clone(),
                _ => Vec::new(),
            };
            Ok(Value::of(Obj::new(Kind::Stream(items))))
        },
        _ => return None,
    };
    Some(native)
}

pub fn stream_method(owner: &str, name: &str, descriptor: &str) -> Option<Native> {
    let primitive = matches!(owner, "java/util/stream/IntStream" | "java/util/stream/LongStream" | "java/util/stream/DoubleStream");
    let native: Native = match name {
        "builder" => |_, _, _| Ok(Value::of(Obj::new(Kind::List(Vec::new())))),
        "of" => |_, _, args| {
            let items = if args.len() == 1
                && let Some(obj) = args[0].r()
                && let Kind::Array(array) = &*obj.borrow()
            {
                array.values()
            } else {
                args.to_vec()
            };
            Ok(stream(items))
        },
        "empty" => |_, _, _| Ok(stream(Vec::new())),
        "ofNullable" => |_, _, args| Ok(stream(if args[0].is_null() { Vec::new() } else { vec![args[0].clone()] })),
        "concat" => |rt, _, args| {
            let mut items = items_of(rt, &args[0])?;
            items.extend(items_of(rt, &args[1])?);
            Ok(stream(items))
        },
        "range" => |_, descriptor, args| Ok(stream(if descriptor.starts_with("(JJ") { (args[0].j()..args[1].j()).map(Value::J).collect() } else { (args[0].i()..args[1].i()).map(Value::I).collect() })),
        "rangeClosed" => |_, descriptor, args| Ok(stream(if descriptor.starts_with("(JJ") { (args[0].j()..=args[1].j()).map(Value::J).collect() } else { (args[0].i()..=args[1].i()).map(Value::I).collect() })),
        "iterate" if descriptor.contains("Predicate") => |rt, _, args| {
            let mut out = Vec::new();
            let mut current = args[0].clone();
            while call(rt, &args[1], "test", "(Ljava/lang/Object;)Z", std::slice::from_ref(&current))?.z() && out.len() < 1_000_000 {
                out.push(current.clone());
                current = call(rt, &args[2], "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[current])?;
            }
            Ok(stream(out))
        },
        "map" | "mapToObj" | "mapToInt" | "mapToLong" | "mapToDouble" | "asLongStream" | "asDoubleStream" => {
            if primitive && name == "map" {
                |rt, _, args| map_with(rt, args, "applyAsInt", "(I)I")
            } else {
                match name {
                    "mapToInt" => |rt, _, args| map_with(rt, args, "applyAsInt", "(Ljava/lang/Object;)I"),
                    "mapToLong" => |rt, _, args| map_with(rt, args, "applyAsLong", "(Ljava/lang/Object;)J"),
                    "mapToDouble" => |rt, _, args| map_with(rt, args, "applyAsDouble", "(Ljava/lang/Object;)D"),
                    "asLongStream" => |rt, _, args| Ok(stream(items_of(rt, &args[0])?.iter().map(|value| Value::J(value.j())).collect())),
                    "asDoubleStream" => |rt, _, args| Ok(stream(items_of(rt, &args[0])?.iter().map(|value| Value::D(value.d())).collect())),
                    _ => |rt, _, args| map_with(rt, args, "apply", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                }
            }
        }
        "boxed" => |rt, _, args| Ok(stream(items_of(rt, &args[0])?.iter().map(|value| Value::R(value.r())).collect())),
        "filter" => |rt, _, args| {
            let mut out = Vec::new();
            for item in items_of(rt, &args[0])? {
                if call(rt, &args[1], "test", "(Ljava/lang/Object;)Z", std::slice::from_ref(&item))?.z() {
                    out.push(item);
                }
            }
            Ok(stream(out))
        },
        "flatMap" => |rt, _, args| {
            let mut out = Vec::new();
            for item in items_of(rt, &args[0])? {
                let inner = call(rt, &args[1], "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[item])?;
                if !inner.is_null() {
                    out.extend(items_of(rt, &inner)?);
                }
            }
            Ok(stream(out))
        },
        "peek" => |rt, _, args| {
            let items = items_of(rt, &args[0])?;
            for item in &items {
                call(rt, &args[1], "accept", "(Ljava/lang/Object;)V", std::slice::from_ref(item))?;
            }
            Ok(stream(items))
        },
        "distinct" => |rt, _, args| {
            let mut out: Vec<Value> = Vec::new();
            for item in items_of(rt, &args[0])? {
                let mut seen = false;
                for existing in &out {
                    if equals(rt, existing, &item)? {
                        seen = true;
                        break;
                    }
                }
                if !seen {
                    out.push(item);
                }
            }
            Ok(stream(out))
        },
        "sorted" => |rt, _, args| {
            let mut items = items_of(rt, &args[0])?;
            let comparator = args.get(1).and_then(Value::r);
            crate::jdk::sort_with(rt, &mut items, comparator)?;
            Ok(stream(items))
        },
        "limit" => |rt, _, args| Ok(stream(items_of(rt, &args[0])?.into_iter().take(args[1].j().max(0) as usize).collect())),
        "skip" => |rt, _, args| Ok(stream(items_of(rt, &args[0])?.into_iter().skip(args[1].j().max(0) as usize).collect())),
        "takeWhile" => |rt, _, args| take_or_drop(rt, args, true),
        "dropWhile" => |rt, _, args| take_or_drop(rt, args, false),
        "forEach" | "forEachOrdered" => |rt, _, args| {
            for item in items_of(rt, &args[0])? {
                call(rt, &args[1], "accept", "(Ljava/lang/Object;)V", &[item])?;
            }
            Ok(Value::Void)
        },
        "anyMatch" => |rt, _, args| {
            for item in items_of(rt, &args[0])? {
                if call(rt, &args[1], "test", "(Ljava/lang/Object;)Z", &[item])?.z() {
                    return Ok(boolean(true));
                }
            }
            Ok(boolean(false))
        },
        "allMatch" => |rt, _, args| {
            for item in items_of(rt, &args[0])? {
                if !call(rt, &args[1], "test", "(Ljava/lang/Object;)Z", &[item])?.z() {
                    return Ok(boolean(false));
                }
            }
            Ok(boolean(true))
        },
        "noneMatch" => |rt, _, args| {
            for item in items_of(rt, &args[0])? {
                if call(rt, &args[1], "test", "(Ljava/lang/Object;)Z", &[item])?.z() {
                    return Ok(boolean(false));
                }
            }
            Ok(boolean(true))
        },
        "findFirst" | "findAny" => |rt, _, args| Ok(optional(items_of(rt, &args[0])?.into_iter().next())),
        "count" => |rt, _, args| Ok(Value::J(items_of(rt, &args[0])?.len() as i64)),
        "sum" => |rt, descriptor, args| {
            let items = items_of(rt, &args[0])?;
            Ok(match descriptor.as_bytes().last() {
                Some(b'J') => Value::J(items.iter().map(Value::j).fold(0i64, i64::wrapping_add)),
                Some(b'D') => Value::D(items.iter().map(number).sum()),
                _ => Value::I(items.iter().map(Value::i).fold(0i32, i32::wrapping_add)),
            })
        },
        "average" => |rt, _, args| {
            let items = items_of(rt, &args[0])?;
            Ok(Value::of(Obj::new(Kind::Optional((!items.is_empty()).then(|| Obj::new(Kind::Boxed(Boxed::Double(items.iter().map(number).sum::<f64>() / items.len() as f64))))))))
        },
        "max" => |rt, _, args| extreme(rt, args, true),
        "min" => |rt, _, args| extreme(rt, args, false),
        "reduce" => |rt, descriptor, args| {
            let items = items_of(rt, &args[0])?;
            if args.len() >= 3 || descriptor.starts_with("(Ljava/lang/Object;L") || descriptor.starts_with("(IL") || descriptor.starts_with("(JL") || descriptor.starts_with("(DL") {
                let mut accumulated = args[1].clone();
                for item in items {
                    accumulated = call(rt, &args[2], "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[accumulated, item])?;
                }
                return Ok(accumulated);
            }
            let mut accumulated: Option<Value> = None;
            for item in items {
                accumulated = Some(match accumulated {
                    None => item,
                    Some(current) => call(rt, &args[1], "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[current, item])?,
                });
            }
            Ok(optional(accumulated))
        },
        "toList" => |rt, _, args| Ok(new_list(items_of(rt, &args[0])?)),
        "toArray" => |rt, _, args| {
            let items = items_of(rt, &args[0])?;
            let all_ints = items.iter().all(|item| matches!(item, Value::I(_)));
            Ok(Value::of(Obj::new(Kind::Array(if all_ints && !items.is_empty() {
                Array::Int(items.iter().map(Value::i).collect())
            } else {
                Array::Ref("java/lang/Object".to_owned(), items.iter().map(Value::r).collect())
            }))))
        },
        "iterator" => |rt, _, args| Ok(Value::of(Obj::new(Kind::Iter { items: items_of(rt, &args[0])?, at: 0, source: None, removed: 0 }))),
        "collect" => |rt, _, args| {
            let items = items_of(rt, &args[0])?;
            if args.len() == 4 {
                // collect(supplier, accumulator, combiner)
                let how = Collect::Custom { supplier: args[1].clone(), accumulator: args[2].clone(), finisher: None };
                return collect(rt, items, &how);
            }
            let collector = args[1].r().ok_or_else(|| rt.null_pointer())?;
            let how = how_to_collect(rt, &collector)?;
            collect(rt, items, &how)
        },
        "parallel" | "sequential" | "unordered" | "onClose" | "stream" => |_, _, args| Ok(args[0].clone()),
        "close" => |_, _, _| Ok(Value::Void),
        _ => return None,
    };
    Some(native)
}

/// How a `Collectors` collector gathers a stream.
#[derive(Clone)]
pub enum Collect {
    List,
    Set,
    Joining(String, String, String),
    ToMap(Value, Value, Option<Value>),
    Grouping(Value, Option<Box<Collect>>),
    Counting,
    Summing(u8, Value),
    Mapping(Value, Box<Collect>),
    /// `Collector.of(supplier, accumulator, combiner[, finisher])`, `toCollection(supplier)`, or a mod's own
    /// `Collector` object: a container from the supplier, each item accumulated into it, then the finisher.
    Custom { supplier: Value, accumulator: Value, finisher: Option<Value> },
}

fn collect(rt: &mut Rt<'_>, items: Vec<Value>, how: &Collect) -> JResult<Value> {
    Ok(match how {
        Collect::Custom { supplier, accumulator, finisher } => {
            let supplier = supplier.r().ok_or_else(|| rt.null_pointer())?;
            let accumulator = accumulator.r().ok_or_else(|| rt.null_pointer())?;
            let container = rt.call_functional(&supplier, "get", "()Ljava/lang/Object;", &[])?;
            let adds = matches!(&*accumulator.borrow(), Kind::Opaque(name) if name == "java/util/Collection.add");
            for item in items {
                if adds {
                    rt.invoke(crate::rt::Call::Interface, "java/util/Collection", "add", "(Ljava/lang/Object;)Z", &[container.clone(), item])?;
                } else {
                    rt.call_functional(&accumulator, "accept", "(Ljava/lang/Object;Ljava/lang/Object;)V", &[container.clone(), item])?;
                }
            }
            match finisher.as_ref().and_then(Value::r) {
                Some(finisher) => rt.call_functional(&finisher, "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[container])?,
                None => container,
            }
        }
        Collect::List => new_list(items),
        Collect::Set => {
            let mut out: Vec<Value> = Vec::new();
            for item in items {
                let mut seen = false;
                for existing in &out {
                    if equals(rt, existing, &item)? {
                        seen = true;
                        break;
                    }
                }
                if !seen {
                    out.push(item);
                }
            }
            // Collectors.toSet() builds a HashSet.
            let set = Obj::new(Kind::Set(out));
            crate::order::hash_table(rt, &set, 16);
            Value::of(set)
        }
        Collect::Joining(separator, prefix, suffix) => {
            let mut parts = Vec::new();
            for item in &items {
                parts.push(rt.stringify(b'L', item)?);
            }
            string(format!("{prefix}{}{suffix}", parts.join(separator)))
        }
        Collect::ToMap(key, value, merge) => {
            let mut entries: Vec<(Value, Value)> = Vec::new();
            for item in items {
                let k = call(rt, key, "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", std::slice::from_ref(&item))?;
                let v = call(rt, value, "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[item])?;
                let mut found = None;
                for (index, (existing, _)) in entries.iter().enumerate() {
                    if equals(rt, existing, &k)? {
                        found = Some(index);
                        break;
                    }
                }
                match (found, merge) {
                    (Some(index), Some(merge)) => {
                        let merged = call(rt, merge, "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[entries[index].1.clone(), v])?;
                        entries[index].1 = merged;
                    }
                    (Some(_), None) => {
                        let key = rt.stringify(b'L', &k)?;
                        return Err(rt.throwable("java/lang/IllegalStateException", Some(format!("Duplicate key {key}"))));
                    }
                    (None, _) => entries.push((k, v)),
                }
            }
            // Collectors.toMap() and groupingBy() build HashMaps.
            let map = Obj::new(Kind::Map(entries.into()));
            crate::order::hash_table(rt, &map, 16);
            Value::of(map)
        }
        Collect::Grouping(classifier, downstream) => {
            let mut groups: Vec<(Value, Vec<Value>)> = Vec::new();
            for item in items {
                let k = call(rt, classifier, "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", std::slice::from_ref(&item))?;
                let mut found = None;
                for (index, (existing, _)) in groups.iter().enumerate() {
                    if equals(rt, existing, &k)? {
                        found = Some(index);
                        break;
                    }
                }
                match found {
                    Some(index) => groups[index].1.push(item),
                    None => groups.push((k, vec![item])),
                }
            }
            let mut entries = Vec::new();
            for (k, members) in groups {
                let collected = match downstream {
                    Some(downstream) => collect(rt, members, downstream)?,
                    None => new_list(members),
                };
                entries.push((k, collected));
            }
            let map = Obj::new(Kind::Map(entries.into()));
            crate::order::hash_table(rt, &map, 16);
            Value::of(map)
        }
        Collect::Counting => Value::of(Obj::new(Kind::Boxed(Boxed::Long(items.len() as i64)))),
        Collect::Summing(kind, function) => {
            let (method, descriptor) = match kind {
                b'J' => ("applyAsLong", "(Ljava/lang/Object;)J"),
                b'D' => ("applyAsDouble", "(Ljava/lang/Object;)D"),
                _ => ("applyAsInt", "(Ljava/lang/Object;)I"),
            };
            let mut total = 0f64;
            let mut long_total = 0i64;
            for item in items {
                let value = call(rt, function, method, descriptor, &[item])?;
                total += value.d();
                long_total = long_total.wrapping_add(value.j());
            }
            Value::of(Obj::new(Kind::Boxed(match kind {
                b'J' => Boxed::Long(long_total),
                b'D' => Boxed::Double(total),
                _ => Boxed::Int(long_total as i32),
            })))
        }
        Collect::Mapping(function, downstream) => {
            let mut mapped = Vec::new();
            for item in items {
                mapped.push(call(rt, function, "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[item])?);
            }
            collect(rt, mapped, downstream)?
        }
    })
}

fn collector(how: Collect) -> Value {
    Value::of(Obj::new(Kind::Collector(how)))
}

fn downstream(rt: &mut Rt<'_>, value: Option<&Value>) -> JResult<Option<Box<Collect>>> {
    let Some(obj) = value.and_then(Value::r) else {
        return Ok(None);
    };
    how_to_collect(rt, &obj).map(|how| Some(Box::new(how)))
}

/// How a collector gathers: one of the JDK's, or any object implementing `Collector` (through its supplier,
/// accumulator and finisher).
pub fn how_to_collect(rt: &mut Rt<'_>, obj: &Obj) -> JResult<Collect> {
    if let Kind::Collector(how) = &*obj.borrow() {
        return Ok(how.clone());
    }
    let this = Value::of(obj.clone());
    let supplier = rt.invoke(crate::rt::Call::Interface, "java/util/stream/Collector", "supplier", "()Ljava/util/function/Supplier;", std::slice::from_ref(&this))?;
    let accumulator = rt.invoke(crate::rt::Call::Interface, "java/util/stream/Collector", "accumulator", "()Ljava/util/function/BiConsumer;", std::slice::from_ref(&this))?;
    let finisher = rt.invoke(crate::rt::Call::Interface, "java/util/stream/Collector", "finisher", "()Ljava/util/function/Function;", std::slice::from_ref(&this))?;
    Ok(Collect::Custom { supplier, accumulator, finisher: Some(finisher) })
}

/// `Collector`'s own methods, for collectors made by `Collector.of` and `Collectors`.
pub fn collector_method(name: &str) -> Option<Native> {
    let native: Native = match name {
        "of" => |_, descriptor, args| {
            // of(supplier, accumulator, combiner, characteristics...) or of(supplier, accumulator, combiner, finisher, characteristics...)
            let finisher = descriptor.contains("BinaryOperator;Ljava/util/function/Function;").then(|| args[3].clone());
            Ok(collector(Collect::Custom { supplier: args[0].clone(), accumulator: args[1].clone(), finisher }))
        },
        "supplier" | "accumulator" | "finisher" | "combiner" | "characteristics" => |rt, descriptor, args| {
            let obj = args[0].r().ok_or_else(|| rt.null_pointer())?;
            let how = match &*obj.borrow() {
                Kind::Collector(how) => how.clone(),
                _ => return Err(rt.unsupported("Collector parts of this collector")),
            };
            match (how, descriptor) {
                (Collect::Custom { supplier, .. }, "()Ljava/util/function/Supplier;") => Ok(supplier),
                (Collect::Custom { accumulator, .. }, "()Ljava/util/function/BiConsumer;") => Ok(accumulator),
                (Collect::Custom { finisher: Some(finisher), .. }, "()Ljava/util/function/Function;") => Ok(finisher),
                (_, "()Ljava/util/Set;") => Ok(Value::of(Obj::new(Kind::Set(Vec::new())))),
                _ => Err(rt.unsupported("Collector parts of a Collectors collector")),
            }
        },
        _ => return None,
    };
    Some(native)
}

pub fn collectors_method(name: &str, descriptor: &str) -> Option<Native> {
    let native: Native = match name {
        "toList" | "toUnmodifiableList" => |_, _, _| Ok(collector(Collect::List)),
        "toCollection" => |_, _, args| {
            // The collection from the supplier, each item added to it.
            let adder = Value::of(Obj::new(Kind::Opaque("java/util/Collection.add".to_owned())));
            Ok(collector(Collect::Custom { supplier: args[0].clone(), accumulator: adder, finisher: None }))
        },
        "toSet" | "toUnmodifiableSet" => |_, _, _| Ok(collector(Collect::Set)),
        "joining" => |_, _, args| Ok(collector(Collect::Joining(
            args.first().and_then(|value| value.r()).and_then(|obj| obj.as_str()).unwrap_or_default(),
            arg_str(args, 1).unwrap_or_default(),
            arg_str(args, 2).unwrap_or_default(),
        ))),
        "toMap" | "toUnmodifiableMap" => |_, _, args| Ok(collector(Collect::ToMap(args[0].clone(), args[1].clone(), args.get(2).cloned()))),
        "groupingBy" => |rt, _, args| {
            let downstream = downstream(rt, args.last().filter(|_| args.len() > 1))?;
            Ok(collector(Collect::Grouping(args[0].clone(), downstream)))
        },
        "counting" => |_, _, _| Ok(collector(Collect::Counting)),
        "summingInt" => |_, _, args| Ok(collector(Collect::Summing(b'I', args[0].clone()))),
        "summingLong" => |_, _, args| Ok(collector(Collect::Summing(b'J', args[0].clone()))),
        "summingDouble" => |_, _, args| Ok(collector(Collect::Summing(b'D', args[0].clone()))),
        "mapping" => |rt, _, args| {
            let downstream = downstream(rt, args.get(1))?.ok_or_else(|| rt.null_pointer())?;
            Ok(collector(Collect::Mapping(args[0].clone(), downstream)))
        },
        _ => return None,
    };
    let _ = descriptor;
    Some(native)
}

/// `AtomicReference`, `AtomicBoolean`, `AtomicInteger` and `AtomicLong`: Calcite runs mods on one thread, so plain
/// reads and writes are atomic.
pub fn atomic_method(name: &str) -> Option<Native> {
    let native: Native = match name {
        "<init>" => |_, _, args| {
            if let Some(obj) = args[0].r() {
                obj.replace(Kind::Atomic(args.get(1).cloned().unwrap_or(Value::I(0))));
            }
            Ok(Value::Void)
        },
        "get" | "getPlain" | "getAcquire" | "getOpaque" | "intValue" | "longValue" => |rt, _, args| atomic_value(rt, args),
        "set" | "lazySet" | "setPlain" | "setRelease" | "setOpaque" => |rt, _, args| {
            set_atomic(rt, args, args[1].clone())?;
            Ok(Value::Void)
        },
        "getAndSet" => |rt, _, args| {
            let old = atomic_value(rt, args)?;
            set_atomic(rt, args, args[1].clone())?;
            Ok(old)
        },
        "compareAndSet" | "weakCompareAndSet" | "weakCompareAndSetPlain" | "compareAndExchange" => |rt, _, args| {
            let old = atomic_value(rt, args)?;
            let same = match (&old, &args[1]) {
                (Value::R(left), Value::R(right)) => Rt::strings_equal(left, right),
                (left, right) => left.j() == right.j() && left.d() == right.d(),
            };
            if same {
                set_atomic(rt, args, args[2].clone())?;
            }
            Ok(boolean(same))
        },
        "updateAndGet" => |rt, _, args| update(rt, args, true),
        "getAndUpdate" => |rt, _, args| update(rt, args, false),
        "incrementAndGet" => |rt, _, args| add(rt, args, 1, true),
        "getAndIncrement" => |rt, _, args| add(rt, args, 1, false),
        "decrementAndGet" => |rt, _, args| add(rt, args, -1, true),
        "getAndDecrement" => |rt, _, args| add(rt, args, -1, false),
        "addAndGet" => |rt, _, args| add(rt, args, args[1].j(), true),
        "getAndAdd" => |rt, _, args| add(rt, args, args[1].j(), false),
        _ => return None,
    };
    Some(native)
}

fn atomic_value(rt: &Rt<'_>, args: &[Value]) -> JResult<Value> {
    let obj = args[0].r().ok_or_else(|| rt.null_pointer())?;
    let value = match &*obj.borrow() {
        Kind::Atomic(value) => value.clone(),
        _ => Value::I(0),
    };
    Ok(value)
}

fn set_atomic(rt: &Rt<'_>, args: &[Value], value: Value) -> JResult<()> {
    let obj = args[0].r().ok_or_else(|| rt.null_pointer())?;
    obj.replace(Kind::Atomic(value));
    Ok(())
}

fn add(rt: &Rt<'_>, args: &[Value], delta: i64, after: bool) -> JResult<Value> {
    let old = atomic_value(rt, args)?;
    let new = match old {
        Value::J(value) => Value::J(value.wrapping_add(delta)),
        ref other => Value::I(other.i().wrapping_add(delta as i32)),
    };
    set_atomic(rt, args, new.clone())?;
    Ok(if after { new } else { old })
}

/// `CompletableFuture`: Calcite completes futures as soon as they are created, on the server thread.
/// The exception a failed future holds, if it failed.
fn failure_of(future: &Value) -> Option<Obj> {
    let obj = future.r()?;
    match &*obj.borrow() {
        Kind::Failed(thrown) => Some(thrown.clone()),
        _ => None,
    }
}

fn rethrow(rt: &Rt<'_>, args: &[Value], wrapper: &str) -> JResult<Value> {
    let thrown = failure_of(&args[0]).ok_or_else(|| rt.null_pointer())?;
    Err(crate::rt::Thrown(Obj::new(Kind::Throwable { class: wrapper.to_owned(), message: Some(format!("{:?}", thrown.borrow())), cause: Some(thrown) })))
}

/// Futures that failed: chained stages pass the failure on; `exceptionally`, `handle` and `whenComplete` see it, and
/// `join`/`get` throw it wrapped as the JDK does.
pub fn failed_method(name: &str) -> Option<Native> {
    let native: Native = match name {
        "exceptionally" | "exceptionallyAsync" => |rt, _, args| {
            let thrown = failure_of(&args[0]).ok_or_else(|| rt.null_pointer())?;
            let recovered = call(rt, &args[1], "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::of(thrown)])?;
            Ok(Value::of(Obj::new(Kind::Future(Some(recovered)))))
        },
        "handle" | "handleAsync" => |rt, _, args| {
            let thrown = failure_of(&args[0]).ok_or_else(|| rt.null_pointer())?;
            let result = call(rt, &args[1], "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::null(), Value::of(thrown)])?;
            Ok(Value::of(Obj::new(Kind::Future(Some(result)))))
        },
        "whenComplete" | "whenCompleteAsync" => |rt, _, args| {
            let thrown = failure_of(&args[0]).ok_or_else(|| rt.null_pointer())?;
            call(rt, &args[1], "accept", "(Ljava/lang/Object;Ljava/lang/Object;)V", &[Value::null(), Value::of(thrown)])?;
            Ok(args[0].clone())
        },
        "join" | "getNow" => |rt, _, args| rethrow(rt, args, "java/util/concurrent/CompletionException"),
        "get" | "resultNow" => |rt, _, args| rethrow(rt, args, "java/util/concurrent/ExecutionException"),
        "isDone" | "isCompletedExceptionally" => |_, _, _| Ok(boolean(true)),
        "isCancelled" => |_, _, _| Ok(boolean(false)),
        _ => |_, _, args| Ok(args[0].clone()),
    };
    Some(native)
}

pub fn future_method(name: &str) -> Option<Native> {
    let native: Native = match name {
        "failedFuture" | "failedStage" => |rt, _, args| Ok(Value::of(Obj::new(Kind::Failed(args[0].r().ok_or_else(|| rt.null_pointer())?)))),
        "isCompletedExceptionally" | "isCancelled" => |_, _, _| Ok(boolean(false)),
        "completeExceptionally" => |_, _, args| {
            if let (Some(future), Some(thrown)) = (args[0].r(), args[1].r()) {
                let pending = matches!(&*future.borrow(), Kind::Future(None));
                if pending {
                    future.replace(Kind::Failed(thrown));
                    return Ok(boolean(true));
                }
            }
            Ok(boolean(false))
        },
        "completedFuture" | "completedStage" => |_, _, args| Ok(Value::of(Obj::new(Kind::Future(Some(args[0].clone()))))),
        "supplyAsync" => |rt, _, args| {
            let value = call(rt, &args[0], "get", "()Ljava/lang/Object;", &[])?;
            Ok(Value::of(Obj::new(Kind::Future(Some(value)))))
        },
        "runAsync" => |rt, _, args| {
            call(rt, &args[0], "run", "()V", &[])?;
            Ok(Value::of(Obj::new(Kind::Future(Some(Value::null())))))
        },
        "<init>" => |_, _, args| {
            if let Some(obj) = args[0].r() {
                obj.replace(Kind::Future(None));
            }
            Ok(Value::Void)
        },
        "complete" => |rt, _, args| {
            let obj = args[0].r().ok_or_else(|| rt.null_pointer())?;
            let done = matches!(&*obj.borrow(), Kind::Future(Some(_)));
            if !done {
                obj.replace(Kind::Future(Some(args[1].clone())));
            }
            Ok(boolean(!done))
        },
        "join" | "get" | "getNow" | "resultNow" => |rt, _, args| {
            let obj = args[0].r().ok_or_else(|| rt.null_pointer())?;
            let value = match &*obj.borrow() {
                Kind::Future(value) => value.clone(),
                _ => None,
            };
            Ok(value.or_else(|| args.get(1).cloned()).unwrap_or_else(Value::null))
        },
        "isDone" => |rt, _, args| {
            let obj = args[0].r().ok_or_else(|| rt.null_pointer())?;
            Ok(boolean(matches!(&*obj.borrow(), Kind::Future(Some(_)))))
        },
        "handle" | "handleAsync" => |rt, _, args| {
            let value = future_value(rt, &args[0])?;
            let result = call(rt, &args[1], "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[value, Value::null()])?;
            Ok(Value::of(Obj::new(Kind::Future(Some(result)))))
        },
        "thenCombine" | "thenCombineAsync" => |rt, _, args| {
            let left = future_value(rt, &args[0])?;
            let right = future_value(rt, &args[1])?;
            let result = call(rt, &args[2], "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[left, right])?;
            Ok(Value::of(Obj::new(Kind::Future(Some(result)))))
        },
        "thenAcceptBoth" | "thenAcceptBothAsync" => |rt, _, args| {
            let left = future_value(rt, &args[0])?;
            let right = future_value(rt, &args[1])?;
            call(rt, &args[2], "accept", "(Ljava/lang/Object;Ljava/lang/Object;)V", &[left, right])?;
            Ok(Value::of(Obj::new(Kind::Future(Some(Value::null())))))
        },
        "thenApply" | "thenApplyAsync" | "thenCompose" | "thenComposeAsync" => |rt, _, args| {
            let value = future_value(rt, &args[0])?;
            let result = call(rt, &args[1], "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[value])?;
            let result = match result.r() {
                Some(obj) if matches!(&*obj.borrow(), Kind::Future(_)) => return Ok(Value::of(obj)),
                _ => result,
            };
            Ok(Value::of(Obj::new(Kind::Future(Some(result)))))
        },
        "thenAccept" | "thenAcceptAsync" | "thenRun" | "whenComplete" | "whenCompleteAsync" => |rt, descriptor, args| {
            let value = future_value(rt, &args[0])?;
            if descriptor.contains("Runnable") {
                call(rt, &args[1], "run", "()V", &[])?;
            } else if descriptor.contains("BiConsumer") {
                call(rt, &args[1], "accept", "(Ljava/lang/Object;Ljava/lang/Object;)V", &[value.clone(), Value::null()])?;
            } else {
                call(rt, &args[1], "accept", "(Ljava/lang/Object;)V", std::slice::from_ref(&value))?;
            }
            Ok(Value::of(Obj::new(Kind::Future(Some(value)))))
        },
        "exceptionally" | "orTimeout" | "completeOnTimeout" => |_, _, args| Ok(args[0].clone()),
        "allOf" | "anyOf" => |_, _, _| Ok(Value::of(Obj::new(Kind::Future(Some(Value::null()))))),
        _ => return None,
    };
    Some(native)
}

fn future_value(rt: &Rt<'_>, future: &Value) -> JResult<Value> {
    let obj = future.r().ok_or_else(|| rt.null_pointer())?;
    let value = match &*obj.borrow() {
        Kind::Future(value) => value.clone().unwrap_or_else(Value::null),
        _ => Value::null(),
    };
    Ok(value)
}

fn take_or_drop(rt: &mut Rt<'_>, args: &[Value], take: bool) -> JResult<Value> {
    let items = items_of(rt, &args[0])?;
    let mut cut = items.len();
    for (index, item) in items.iter().enumerate() {
        if !call(rt, &args[1], "test", "(Ljava/lang/Object;)Z", std::slice::from_ref(item))?.z() {
            cut = index;
            break;
        }
    }
    let (head, tail) = items.split_at(cut);
    Ok(stream(if take { head.to_vec() } else { tail.to_vec() }))
}

fn extreme(rt: &mut Rt<'_>, args: &[Value], want_max: bool) -> JResult<Value> {
    let items = items_of(rt, &args[0])?;
    let comparator = args.get(1).and_then(Value::r);
    let mut best: Option<Value> = None;
    for item in items {
        best = Some(match best {
            None => item,
            Some(current) => {
                let order = match &comparator {
                    Some(comparator) => rt.call_functional(comparator, "compare", "(Ljava/lang/Object;Ljava/lang/Object;)I", &[current.clone(), item.clone()])?.i(),
                    None => match (&current, &item) {
                        (Value::R(_), _) => crate::jdk::compare_natural(rt, &current, &item)?,
                        _ => current.d().total_cmp(&item.d()) as i32,
                    },
                };
                if (order < 0) == want_max { item } else { current }
            }
        });
    }
    // IntStream.max returns OptionalInt, which Calcite models as an Optional of the boxed value.
    Ok(optional(best))
}

fn update(rt: &mut Rt<'_>, args: &[Value], return_new: bool) -> JResult<Value> {
    let old = atomic_value(rt, args)?;
    let (method, descriptor) = match old {
        Value::I(_) => ("applyAsInt", "(I)I"),
        Value::J(_) => ("applyAsLong", "(J)J"),
        _ => ("apply", "(Ljava/lang/Object;)Ljava/lang/Object;"),
    };
    let new = call(rt, &args[1], method, descriptor, std::slice::from_ref(&old))?;
    let new = match old {
        Value::I(_) => Value::I(new.i()),
        Value::J(_) => Value::J(new.j()),
        _ => new,
    };
    set_atomic(rt, args, new.clone())?;
    Ok(if return_new { new } else { old })
}
