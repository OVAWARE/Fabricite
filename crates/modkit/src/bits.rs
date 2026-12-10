//! `java.util.BitSet`, as Rust words. DataFixerUpper keeps its rewrite rules' type sets in them.

use crate::class::JResult;
use crate::jdk::{Native, boolean, string};
use crate::rt::Rt;
use crate::value::{Array, Kind, Obj, Value};

fn words(rt: &Rt<'_>, value: &Value) -> JResult<Vec<u64>> {
    let obj = value.r().ok_or_else(|| rt.null_pointer())?;
    match &*obj.borrow() {
        Kind::BitSet(words) => Ok(words.clone()),
        _ => Err(rt.throwable("java/lang/ClassCastException", Some("not a BitSet".to_owned()))),
    }
}

fn update(rt: &Rt<'_>, value: &Value, change: impl FnOnce(&mut Vec<u64>)) -> JResult<()> {
    let obj = value.r().ok_or_else(|| rt.null_pointer())?;
    match &mut *obj.borrow_mut() {
        Kind::BitSet(words) => {
            change(words);
            while words.last() == Some(&0) {
                words.pop();
            }
            Ok(())
        }
        _ => Err(rt.throwable("java/lang/ClassCastException", Some("not a BitSet".to_owned()))),
    }
}

fn index(rt: &Rt<'_>, value: &Value) -> JResult<usize> {
    let raw = value.i();
    usize::try_from(raw).map_err(|_| rt.throwable("java/lang/IndexOutOfBoundsException", Some(format!("bitIndex < 0: {raw}"))))
}

fn get(words: &[u64], bit: usize) -> bool {
    words.get(bit / 64).is_some_and(|word| word >> (bit % 64) & 1 == 1)
}

fn set(words: &mut Vec<u64>, bit: usize, on: bool) {
    let word = bit / 64;
    if word >= words.len() {
        if !on {
            return;
        }
        words.resize(word + 1, 0);
    }
    if on {
        words[word] |= 1 << (bit % 64);
    } else {
        words[word] &= !(1 << (bit % 64));
    }
}

fn length(words: &[u64]) -> usize {
    words.iter().rposition(|word| *word != 0).map_or(0, |at| at * 64 + 64 - words[at].leading_zeros() as usize)
}

fn bits(words: &[u64]) -> Vec<usize> {
    (0..length(words)).filter(|bit| get(words, *bit)).collect()
}

pub fn text(words: &[u64]) -> String {
    let parts: Vec<String> = bits(words).iter().map(usize::to_string).collect();
    format!("{{{}}}", parts.join(", "))
}

pub fn hash(words: &[u64]) -> i32 {
    let mut hash: u64 = 1234;
    for (at, word) in words.iter().enumerate().rev() {
        hash ^= word.wrapping_mul(at as u64 + 1);
    }
    ((hash >> 32) ^ hash) as i32
}

fn new_set(words: Vec<u64>) -> Value {
    Value::of(Obj::new(Kind::BitSet(words)))
}

fn range(rt: &Rt<'_>, args: &[Value]) -> JResult<(usize, usize)> {
    let (from, to) = (index(rt, &args[1])?, index(rt, &args[2])?);
    if from > to {
        return Err(rt.throwable("java/lang/IndexOutOfBoundsException", Some(format!("fromIndex: {from} > toIndex: {to}"))));
    }
    Ok((from, to))
}

/// Sets each bit of a range to what `change` makes of it.
fn fill(rt: &Rt<'_>, args: &[Value], change: fn(bool) -> bool) -> JResult<Value> {
    let (from, to) = range(rt, args)?;
    update(rt, &args[0], |words| {
        for bit in from..to {
            let now = change(get(words, bit));
            set(words, bit, now);
        }
    })?;
    Ok(Value::Void)
}

/// Combines another set into this one, word by word.
fn combine(rt: &Rt<'_>, args: &[Value], operation: fn(u64, u64) -> u64) -> JResult<Value> {
    let other = words(rt, &args[1])?;
    update(rt, &args[0], |words| {
        let length = words.len().max(other.len());
        words.resize(length, 0);
        for (at, word) in words.iter_mut().enumerate() {
            *word = operation(*word, other.get(at).copied().unwrap_or(0));
        }
    })?;
    Ok(Value::Void)
}

pub fn method(name: &str, descriptor: &str) -> Option<Native> {
    let native: Native = match (name, descriptor) {
        ("<init>", _) => |_, _, args| {
            if let Some(obj) = args[0].r() {
                obj.replace(Kind::BitSet(Vec::new()));
            }
            Ok(Value::Void)
        },
        ("valueOf", "([J)Ljava/util/BitSet;") => |rt, _, args| {
            let obj = args[0].r().ok_or_else(|| rt.null_pointer())?;
            let mut words: Vec<u64> = match &*obj.borrow() {
                Kind::Array(Array::Long(longs)) => longs.iter().map(|long| *long as u64).collect(),
                _ => Vec::new(),
            };
            while words.last() == Some(&0) {
                words.pop();
            }
            Ok(new_set(words))
        },
        ("get", "(I)Z") => |rt, _, args| Ok(boolean(get(&words(rt, &args[0])?, index(rt, &args[1])?))),
        ("get", "(II)Ljava/util/BitSet;") => |rt, _, args| {
            let (from, to) = range(rt, args)?;
            let source = words(rt, &args[0])?;
            let mut out = Vec::new();
            for bit in from..to {
                if get(&source, bit) {
                    set(&mut out, bit - from, true);
                }
            }
            Ok(new_set(out))
        },
        ("set", "(I)V") => |rt, _, args| {
            let bit = index(rt, &args[1])?;
            update(rt, &args[0], |words| set(words, bit, true))?;
            Ok(Value::Void)
        },
        ("set", "(IZ)V") => |rt, _, args| {
            let bit = index(rt, &args[1])?;
            let on = args[2].z();
            update(rt, &args[0], |words| set(words, bit, on))?;
            Ok(Value::Void)
        },
        ("set", "(II)V") => |rt, _, args| fill(rt, args, |_| true),
        ("set", "(IIZ)V") => |rt, _, args| {
            if args[3].z() { fill(rt, args, |_| true) } else { fill(rt, args, |_| false) }
        },
        ("clear", "(II)V") => |rt, _, args| fill(rt, args, |_| false),
        ("flip", "(II)V") => |rt, _, args| fill(rt, args, |was| !was),
        ("clear", "(I)V") => |rt, _, args| {
            let bit = index(rt, &args[1])?;
            update(rt, &args[0], |words| set(words, bit, false))?;
            Ok(Value::Void)
        },
        ("clear", "()V") => |rt, _, args| {
            update(rt, &args[0], Vec::clear)?;
            Ok(Value::Void)
        },
        ("flip", "(I)V") => |rt, _, args| {
            let bit = index(rt, &args[1])?;
            update(rt, &args[0], |words| {
                let on = !get(words, bit);
                set(words, bit, on);
            })?;
            Ok(Value::Void)
        },
        ("cardinality", _) => |rt, _, args| Ok(Value::I(words(rt, &args[0])?.iter().map(|word| word.count_ones() as i32).sum())),
        ("isEmpty", _) => |rt, _, args| Ok(boolean(words(rt, &args[0])?.iter().all(|word| *word == 0))),
        ("length", _) => |rt, _, args| Ok(Value::I(length(&words(rt, &args[0])?) as i32)),
        ("size", _) => |rt, _, args| Ok(Value::I((words(rt, &args[0])?.len().max(1) * 64) as i32)),
        ("nextSetBit", _) => |rt, _, args| {
            let source = words(rt, &args[0])?;
            let from = index(rt, &args[1])?;
            Ok(Value::I((from..length(&source)).find(|bit| get(&source, *bit)).map_or(-1, |bit| bit as i32)))
        },
        ("nextClearBit", _) => |rt, _, args| {
            let source = words(rt, &args[0])?;
            let from = index(rt, &args[1])?;
            Ok(Value::I((from..).find(|bit| !get(&source, *bit)).map_or(-1, |bit| bit as i32)))
        },
        ("previousSetBit", _) => |rt, _, args| {
            let source = words(rt, &args[0])?;
            let from = args[1].i();
            if from < 0 {
                return Ok(Value::I(-1));
            }
            Ok(Value::I((0..=from as usize).rev().find(|bit| get(&source, *bit)).map_or(-1, |bit| bit as i32)))
        },
        ("and", _) => |rt, _, args| combine(rt, args, |left, right| left & right),
        ("or", _) => |rt, _, args| combine(rt, args, |left, right| left | right),
        ("xor", _) => |rt, _, args| combine(rt, args, |left, right| left ^ right),
        ("andNot", _) => |rt, _, args| combine(rt, args, |left, right| left & !right),
        ("intersects", _) => |rt, _, args| {
            let (left, right) = (words(rt, &args[0])?, words(rt, &args[1])?);
            Ok(boolean(left.iter().zip(&right).any(|(left, right)| left & right != 0)))
        },
        ("clone", _) => |rt, _, args| Ok(new_set(words(rt, &args[0])?)),
        ("equals", _) => |rt, _, args| {
            let left = words(rt, &args[0])?;
            let right = match args[1].r() {
                Some(obj) => match &*obj.borrow() {
                    Kind::BitSet(words) => Some(words.clone()),
                    _ => None,
                },
                None => None,
            };
            Ok(boolean(right.is_some_and(|right| right == left)))
        },
        ("hashCode", _) => |rt, _, args| Ok(Value::I(hash(&words(rt, &args[0])?))),
        ("toString", _) => |rt, _, args| Ok(string(&text(&words(rt, &args[0])?))),
        ("toLongArray", _) => |rt, _, args| Ok(Value::of(Obj::new(Kind::Array(Array::Long(words(rt, &args[0])?.into_iter().map(|word| word as i64).collect()))))),
        ("stream", _) => |rt, _, args| Ok(Value::of(Obj::new(Kind::Stream(bits(&words(rt, &args[0])?).into_iter().map(|bit| Value::I(bit as i32)).collect())))),
        _ => return None,
    };
    Some(native)
}
