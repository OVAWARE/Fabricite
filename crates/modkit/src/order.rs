//! Iteration order of JDK maps and sets.
//!
//! Calcite stores every map and set in insertion order, which is `LinkedHashMap`'s order. A `HashMap` or `HashSet`
//! iterates by hash bucket instead, and a `TreeMap` or `TreeSet` in sorted order; mods see that order when they print
//! a map, iterate a set or copy one into a list. The collections built as such are recorded here, and their elements
//! are put in Java's order when they are read in order. Lookups do not need it.

use std::collections::HashMap;

use crate::class::JResult;
use crate::rt::Rt;
use crate::value::{Kind, Obj, Value, WeakObj};

#[derive(Clone)]
pub enum Order {
    /// `HashMap` and `HashSet`: by bucket of `hash ^ (hash >>> 16)` in a table that only grows; insertion order within
    /// a bucket.
    Hash { capacity: usize },
    /// `TreeMap` and `TreeSet`: by the comparator, or natural order.
    Tree(Option<Obj>),
    /// `IdentityHashMap`: keys are the same only if they are the same object. Iterated in insertion order (Java's
    /// order follows identity hash codes, which no program can rely on).
    Identity,
}

#[derive(Default)]
pub struct Orders(HashMap<usize, (WeakObj, Order)>);

impl Orders {
    fn get(&self, obj: &Obj) -> Option<Order> {
        self.0.get(&obj.identity()).filter(|(weak, _)| weak.points_to(obj)).map(|(_, order)| order.clone())
    }

    fn set(&mut self, obj: &Obj, order: Order) {
        // Forget collections that are gone, now and then, so addresses that are reused are not misread.
        if self.0.len() > 4096 && self.0.len().is_power_of_two() {
            self.0.retain(|_, (weak, _)| weak.alive());
        }
        self.0.insert(obj.identity(), (obj.downgrade(), order));
    }
}

/// HashMap's table size for a requested capacity (`tableSizeFor`), at least 1.
fn table_size(capacity: usize) -> usize {
    capacity.max(1).next_power_of_two().min(1 << 30)
}

pub fn hash_table(rt: &mut Rt<'_>, obj: &Obj, capacity: usize) {
    rt.state.orders.set(obj, Order::Hash { capacity: table_size(capacity) });
}

pub fn tree(rt: &mut Rt<'_>, obj: &Obj, comparator: Option<Obj>) {
    rt.state.orders.set(obj, Order::Tree(comparator));
}

/// The default table of a `HashMap`, and the one for `HashMap(Map)` or `HashSet(Collection)` of `size` elements.
pub fn identity(rt: &mut Rt<'_>, obj: &Obj) {
    rt.state.orders.set(obj, Order::Identity);
}

/// Whether a map compares its keys by identity (`IdentityHashMap`).
pub fn is_identity(rt: &Rt<'_>, obj: &Obj) -> bool {
    matches!(rt.state.orders.get(obj), Some(Order::Identity))
}

pub fn capacity_for(size: usize) -> usize {
    ((size as f64 / 0.75) as usize + 1).max(16)
}

fn spread(hash: i32) -> u32 {
    let hash = hash as u32;
    hash ^ (hash >> 16)
}

/// Keys in Java's order for the collection, as indexes into `keys`.
fn order_of(rt: &mut Rt<'_>, obj: &Obj, keys: &[Value]) -> JResult<Option<Vec<usize>>> {
    let Some(order) = rt.state.orders.get(obj) else {
        return Ok(None);
    };
    let mut indexes: Vec<usize> = (0..keys.len()).collect();
    match order {
        Order::Identity => return Ok(None),
        Order::Hash { capacity } => {
            // The table grows when the size passes three quarters of it.
            let mut capacity = capacity;
            while keys.len() > capacity / 4 * 3 && capacity < 1 << 30 {
                capacity *= 2;
            }
            rt.state.orders.set(obj, Order::Hash { capacity });
            let mut buckets = Vec::with_capacity(keys.len());
            for key in keys {
                let hash = if key.r().is_some() { crate::jdk::hash_code(rt, key)? } else { 0 };
                buckets.push(spread(hash) as usize & (capacity - 1));
            }
            indexes.sort_by_key(|index| buckets[*index]);
        }
        Order::Tree(comparator) => {
            let mut sorted = keys.to_vec();
            crate::jdk::sort_with(rt, &mut sorted, comparator)?;
            // Map the sorted keys back to their places (by identity, then by value for primitives).
            let mut used = vec![false; keys.len()];
            indexes = Vec::with_capacity(keys.len());
            for key in &sorted {
                let at = keys.iter().enumerate().position(|(index, candidate)| !used[index] && same(candidate, key)).unwrap_or(0);
                used[at] = true;
                indexes.push(at);
            }
        }
    }
    Ok(Some(indexes))
}

fn same(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::R(Some(left)), Value::R(Some(right))) => left.same(right),
        (Value::R(None), Value::R(None)) => true,
        (left, right) => left.j() == right.j() && left.d().to_bits() == right.d().to_bits(),
    }
}

/// A set's elements in Java's iteration order.
pub fn items(rt: &mut Rt<'_>, obj: &Obj, items: Vec<Value>) -> JResult<Vec<Value>> {
    Ok(match order_of(rt, obj, &items)? {
        Some(indexes) => indexes.into_iter().map(|index| items[index].clone()).collect(),
        None => items,
    })
}

/// A map's entries in Java's iteration order.
pub fn entries(rt: &mut Rt<'_>, obj: &Obj, entries: Vec<(Value, Value)>) -> JResult<Vec<(Value, Value)>> {
    let keys: Vec<Value> = entries.iter().map(|(key, _)| key.clone()).collect();
    Ok(match order_of(rt, obj, &keys)? {
        Some(indexes) => indexes.into_iter().map(|index| entries[index].clone()).collect(),
        None => entries,
    })
}

/// A map's or set's contents in Java's order, whatever kind of collection it is.
pub fn map_entries_of(rt: &mut Rt<'_>, obj: &Obj) -> JResult<Vec<(Value, Value)>> {
    let raw = match &*obj.borrow() {
        Kind::Map(entries) => entries.to_vec(),
        _ => Vec::new(),
    };
    entries(rt, obj, raw)
}

/// A map view's elements in the map's order.
pub fn view_items(rt: &mut Rt<'_>, map: &Obj, part: u8) -> JResult<Vec<Value>> {
    let ordered = map_entries_of(rt, map)?;
    Ok(ordered
        .into_iter()
        .map(|(key, value)| match part {
            b'K' => key,
            b'V' => value,
            _ => Value::of(Obj::new(Kind::Entry { key, value, map: Some(map.clone()) })),
        })
        .collect())
}

fn comparator_of(rt: &Rt<'_>, obj: &Obj) -> Option<Obj> {
    match rt.state.orders.get(obj) {
        Some(Order::Tree(comparator)) => comparator,
        _ => None,
    }
}

fn compare(rt: &mut Rt<'_>, comparator: Option<&Obj>, left: &Value, right: &Value) -> JResult<i32> {
    match comparator {
        Some(comparator) => Ok(rt.call_functional(comparator, "compare", "(Ljava/lang/Object;Ljava/lang/Object;)I", &[left.clone(), right.clone()])?.i()),
        None => crate::jdk::compare_natural(rt, left, right),
    }
}

fn receiver(rt: &Rt<'_>, args: &[Value]) -> JResult<Obj> {
    args.first().and_then(Value::r).ok_or_else(|| rt.null_pointer())
}

fn entry(key: Value, value: Value) -> Value {
    Value::of(Obj::new(Kind::Entry { key, value, map: None }))
}

/// The first key (in sorted order) that relates to `target` as `wanted` says: `<`, `<=`, `>=` or `>`, scanning from
/// the matching end.
fn navigate(rt: &mut Rt<'_>, comparator: Option<&Obj>, keys: &[Value], target: &Value, wanted: &str) -> JResult<Option<usize>> {
    match wanted {
        ">=" | ">" => {
            for (index, key) in keys.iter().enumerate() {
                let order = compare(rt, comparator, key, target)?;
                if order > 0 || (wanted == ">=" && order == 0) {
                    return Ok(Some(index));
                }
            }
        }
        _ => {
            for (index, key) in keys.iter().enumerate().rev() {
                let order = compare(rt, comparator, key, target)?;
                if order < 0 || (wanted == "<=" && order == 0) {
                    return Ok(Some(index));
                }
            }
        }
    }
    Ok(None)
}

/// A sorted copy with only the keys in range (`headMap`, `tailMap`, `subMap` and the set forms); the copy keeps the
/// comparator. Java's are views; mods use them to read.
fn range(rt: &mut Rt<'_>, obj: &Obj, entries: Vec<(Value, Value)>, low: Option<(&Value, bool)>, high: Option<(&Value, bool)>, set: bool) -> JResult<Value> {
    let comparator = comparator_of(rt, obj);
    let mut kept = Vec::new();
    for (key, value) in entries {
        if let Some((low, inclusive)) = low {
            let order = compare(rt, comparator.as_ref(), &key, low)?;
            if order < 0 || (order == 0 && !inclusive) {
                continue;
            }
        }
        if let Some((high, inclusive)) = high {
            let order = compare(rt, comparator.as_ref(), &key, high)?;
            if order > 0 || (order == 0 && !inclusive) {
                continue;
            }
        }
        kept.push((key, value));
    }
    let copy = if set { Obj::new(Kind::Set(kept.into_iter().map(|(key, _)| key).collect())) } else { Obj::new(Kind::Map(kept.into())) };
    tree(rt, &copy, comparator);
    Ok(Value::of(copy))
}

fn sorted_entries(rt: &mut Rt<'_>, args: &[Value]) -> JResult<(Obj, Vec<(Value, Value)>)> {
    let obj = receiver(rt, args)?;
    let entries = map_entries_of(rt, &obj)?;
    Ok((obj, entries))
}

fn sorted_keys(rt: &mut Rt<'_>, args: &[Value]) -> JResult<(Obj, Vec<Value>)> {
    let obj = receiver(rt, args)?;
    let keys = crate::jdk::collection_items(rt, &obj)?;
    Ok((obj, keys))
}

/// `SortedMap` and `NavigableMap` on `TreeMap`s.
pub fn sorted_map_method(name: &str, descriptor: &str) -> Option<crate::jdk::Native> {
    use crate::jdk::Native;
    let native: Native = match (name, descriptor) {
        ("firstKey", _) => |rt, _, args| end_key(rt, args, true),
        ("lastKey", _) => |rt, _, args| end_key(rt, args, false),
        ("firstEntry", _) => |rt, _, args| Ok(sorted_entries(rt, args)?.1.into_iter().next().map_or_else(Value::null, |(key, value)| entry(key, value))),
        ("lastEntry", _) => |rt, _, args| Ok(sorted_entries(rt, args)?.1.into_iter().last().map_or_else(Value::null, |(key, value)| entry(key, value))),
        ("pollFirstEntry", _) => |rt, _, args| poll_entry(rt, args, true),
        ("pollLastEntry", _) => |rt, _, args| poll_entry(rt, args, false),
        ("ceilingKey", _) => |rt, _, args| near_key(rt, args, ">=", false),
        ("floorKey", _) => |rt, _, args| near_key(rt, args, "<=", false),
        ("higherKey", _) => |rt, _, args| near_key(rt, args, ">", false),
        ("lowerKey", _) => |rt, _, args| near_key(rt, args, "<", false),
        ("ceilingEntry", _) => |rt, _, args| near_key(rt, args, ">=", true),
        ("floorEntry", _) => |rt, _, args| near_key(rt, args, "<=", true),
        ("higherEntry", _) => |rt, _, args| near_key(rt, args, ">", true),
        ("lowerEntry", _) => |rt, _, args| near_key(rt, args, "<", true),
        ("headMap", _) => |rt, descriptor, args| {
            let (obj, entries) = sorted_entries(rt, args)?;
            let inclusive = descriptor.contains("Z)") && args[2].z();
            range(rt, &obj, entries, None, Some((&args[1], inclusive)), false)
        },
        ("tailMap", _) => |rt, descriptor, args| {
            let (obj, entries) = sorted_entries(rt, args)?;
            let inclusive = !descriptor.contains("Z)") || args[2].z();
            range(rt, &obj, entries, Some((&args[1], inclusive)), None, false)
        },
        ("subMap", _) => |rt, descriptor, args| {
            let (obj, entries) = sorted_entries(rt, args)?;
            // subMap(from, to) is [from, to); subMap(from, fromInclusive, to, toInclusive) says.
            let (low, high) = if descriptor.contains("ZLjava/lang/Object;Z") { ((&args[1], args[2].z()), (&args[3], args[4].z())) } else { ((&args[1], true), (&args[2], false)) };
            range(rt, &obj, entries, Some(low), Some(high), false)
        },
        ("descendingMap", _) => |rt, _, args| {
            let (_, mut entries) = sorted_entries(rt, args)?;
            entries.reverse();
            Ok(Value::of(Obj::new(Kind::Map(entries.into()))))
        },
        ("descendingKeySet", _) => |rt, _, args| {
            let (_, entries) = sorted_entries(rt, args)?;
            Ok(Value::of(Obj::new(Kind::Set(entries.into_iter().rev().map(|(key, _)| key).collect()))))
        },
        ("comparator", _) => |rt, _, args| Ok(comparator_of(rt, &receiver(rt, args)?).map_or_else(Value::null, Value::of)),
        _ => return None,
    };
    Some(native)
}

/// `SortedSet` and `NavigableSet` on `TreeSet`s.
pub fn sorted_set_method(name: &str, descriptor: &str) -> Option<crate::jdk::Native> {
    use crate::jdk::Native;
    let native: Native = match (name, descriptor) {
        ("first", _) => |rt, _, args| end_element(rt, args, true),
        ("last", _) => |rt, _, args| end_element(rt, args, false),
        ("pollFirst", _) => |rt, _, args| poll_element(rt, args, true),
        ("pollLast", _) => |rt, _, args| poll_element(rt, args, false),
        ("ceiling", _) => |rt, _, args| near_element(rt, args, ">="),
        ("floor", _) => |rt, _, args| near_element(rt, args, "<="),
        ("higher", _) => |rt, _, args| near_element(rt, args, ">"),
        ("lower", _) => |rt, _, args| near_element(rt, args, "<"),
        ("headSet", _) => |rt, descriptor, args| {
            let (obj, keys) = sorted_keys(rt, args)?;
            let inclusive = descriptor.contains("Z)") && args[2].z();
            range(rt, &obj, keys.into_iter().map(|key| (key, Value::null())).collect(), None, Some((&args[1], inclusive)), true)
        },
        ("tailSet", _) => |rt, descriptor, args| {
            let (obj, keys) = sorted_keys(rt, args)?;
            let inclusive = !descriptor.contains("Z)") || args[2].z();
            range(rt, &obj, keys.into_iter().map(|key| (key, Value::null())).collect(), Some((&args[1], inclusive)), None, true)
        },
        ("subSet", _) => |rt, descriptor, args| {
            let (obj, keys) = sorted_keys(rt, args)?;
            let (low, high) = if descriptor.contains("ZLjava/lang/Object;Z") { ((&args[1], args[2].z()), (&args[3], args[4].z())) } else { ((&args[1], true), (&args[2], false)) };
            range(rt, &obj, keys.into_iter().map(|key| (key, Value::null())).collect(), Some(low), Some(high), true)
        },
        ("descendingSet", _) => |rt, _, args| {
            let (_, keys) = sorted_keys(rt, args)?;
            Ok(Value::of(Obj::new(Kind::Set(keys.into_iter().rev().collect()))))
        },
        ("comparator", _) => |rt, _, args| Ok(comparator_of(rt, &receiver(rt, args)?).map_or_else(Value::null, Value::of)),
        _ => return None,
    };
    Some(native)
}

fn end_key(rt: &mut Rt<'_>, args: &[Value], first: bool) -> JResult<Value> {
    let (_, entries) = sorted_entries(rt, args)?;
    let found = if first { entries.first() } else { entries.last() };
    found.map(|(key, _)| key.clone()).ok_or_else(|| rt.throwable("java/util/NoSuchElementException", None))
}

fn poll_entry(rt: &mut Rt<'_>, args: &[Value], first: bool) -> JResult<Value> {
    let (obj, entries) = sorted_entries(rt, args)?;
    let taken = if first { entries.first().cloned() } else { entries.last().cloned() };
    let Some((key, value)) = taken else { return Ok(Value::null()) };
    if let Kind::Map(stored) = &mut *obj.borrow_mut() {
        stored.retain(|(candidate, _)| !same(candidate, &key));
    }
    Ok(entry(key, value))
}

fn near_key(rt: &mut Rt<'_>, args: &[Value], wanted: &str, as_entry: bool) -> JResult<Value> {
    let (obj, entries) = sorted_entries(rt, args)?;
    let keys: Vec<Value> = entries.iter().map(|(key, _)| key.clone()).collect();
    let comparator = comparator_of(rt, &obj);
    Ok(match navigate(rt, comparator.as_ref(), &keys, &args[1], wanted)? {
        Some(index) if as_entry => entry(entries[index].0.clone(), entries[index].1.clone()),
        Some(index) => keys[index].clone(),
        None => Value::null(),
    })
}

fn end_element(rt: &mut Rt<'_>, args: &[Value], first: bool) -> JResult<Value> {
    let (_, keys) = sorted_keys(rt, args)?;
    let found = if first { keys.first() } else { keys.last() };
    found.cloned().ok_or_else(|| rt.throwable("java/util/NoSuchElementException", None))
}

fn poll_element(rt: &mut Rt<'_>, args: &[Value], first: bool) -> JResult<Value> {
    let (obj, keys) = sorted_keys(rt, args)?;
    let taken = if first { keys.first().cloned() } else { keys.last().cloned() };
    let Some(key) = taken else { return Ok(Value::null()) };
    if let Kind::Set(stored) = &mut *obj.borrow_mut() {
        stored.retain(|candidate| !same(candidate, &key));
    }
    Ok(key)
}

fn near_element(rt: &mut Rt<'_>, args: &[Value], wanted: &str) -> JResult<Value> {
    let (obj, keys) = sorted_keys(rt, args)?;
    let comparator = comparator_of(rt, &obj);
    Ok(navigate(rt, comparator.as_ref(), &keys, &args[1], wanted)?.map_or_else(Value::null, |index| keys[index].clone()))
}
