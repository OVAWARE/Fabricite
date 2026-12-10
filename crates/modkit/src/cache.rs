//! Caches for answers that depend only on the loaded classes: which method a call reaches, which bridge native
//! answers it, whether one class extends another. The class tables never change while mods are loaded, so an
//! answer found once holds until they are reloaded (a new `ModState` starts empty).

use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

/// FNV-1a: fast for the short names these caches are keyed by.
#[derive(Default)]
pub struct Fnv(u64);

impl Hasher for Fnv {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        let mut hash = if self.0 == 0 { 0xcbf2_9ce4_8422_2325 } else { self.0 };
        for byte in bytes {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        }
        self.0 = hash;
    }

    fn write_u64(&mut self, value: u64) {
        self.write(&value.to_le_bytes());
    }
}

pub type FnvMap<K, V> = HashMap<K, V, BuildHasherDefault<Fnv>>;

fn key_of(parts: &[&str]) -> u64 {
    let mut hasher = Fnv::default();
    for part in parts {
        hasher.write(part.as_bytes());
        hasher.write(&[0]);
    }
    hasher.finish()
}

fn same(stored: &str, parts: &[&str]) -> bool {
    let mut rest = stored;
    for part in parts {
        let Some(after) = rest.strip_prefix(part) else { return false };
        let Some(after) = after.strip_prefix('\0') else { return false };
        rest = after;
    }
    rest.is_empty()
}

/// The entries whose names hash alike: each with its names joined, to tell them apart.
type Bucket<V> = Vec<(Box<str>, V)>;

/// Answers keyed by a few names (class, method, descriptor), looked up without allocating.
pub struct SigCache<V> {
    map: RefCell<FnvMap<u64, Bucket<V>>>,
}

impl<V> Default for SigCache<V> {
    fn default() -> SigCache<V> {
        SigCache { map: RefCell::new(FnvMap::default()) }
    }
}

impl<V: Copy> SigCache<V> {
    pub fn get(&self, parts: &[&str]) -> Option<V> {
        let map = self.map.borrow();
        map.get(&key_of(parts))?.iter().find(|(stored, _)| same(stored, parts)).map(|(_, value)| *value)
    }

    pub fn insert(&self, parts: &[&str], value: V) {
        let mut joined = String::new();
        for part in parts {
            joined.push_str(part);
            joined.push('\0');
        }
        self.map.borrow_mut().entry(key_of(parts)).or_default().push((joined.into_boxed_str(), value));
    }

    /// The cached answer, or `compute`'s (then kept).
    pub fn get_or(&self, parts: &[&str], compute: impl FnOnce() -> V) -> V {
        if let Some(value) = self.get(parts) {
            return value;
        }
        let value = compute();
        self.insert(parts, value);
        value
    }
}

/// A multiply-rotate hasher for keys made of machine words.
#[derive(Default)]
pub struct Words(u64);

impl Hasher for Words {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for chunk in bytes.chunks(8) {
            let mut word = [0u8; 8];
            word[..chunk.len()].copy_from_slice(chunk);
            self.write_u64(u64::from_le_bytes(word));
        }
    }

    fn write_u64(&mut self, value: u64) {
        self.0 = (self.0.rotate_left(5) ^ value).wrapping_mul(0x517c_c1b7_2722_0a95);
    }

    fn write_usize(&mut self, value: usize) {
        self.write_u64(value as u64);
    }
}

/// Answers keyed by `'static` names (the names a converted call site passes), by where the names are: a name
/// that is `'static` stays where it is, so the same place is the same name.
pub struct StaticCache<V> {
    map: RefCell<HashMap<[usize; 6], V, BuildHasherDefault<Words>>>,
}

impl<V> Default for StaticCache<V> {
    fn default() -> StaticCache<V> {
        StaticCache { map: RefCell::new(HashMap::default()) }
    }
}

fn place(parts: [&'static str; 3]) -> [usize; 6] {
    [parts[0].as_ptr() as usize, parts[0].len(), parts[1].as_ptr() as usize, parts[1].len(), parts[2].as_ptr() as usize, parts[2].len()]
}

impl<V: Copy> StaticCache<V> {
    pub fn get(&self, parts: [&'static str; 3]) -> Option<V> {
        self.map.borrow().get(&place(parts)).copied()
    }

    pub fn insert(&self, parts: [&'static str; 3], value: V) {
        self.map.borrow_mut().insert(place(parts), value);
    }
}

thread_local! {
    static INTERNED: RefCell<std::collections::HashSet<&'static str, BuildHasherDefault<Fnv>>> = RefCell::new(std::collections::HashSet::default());
    static INTERNED_BYTES: RefCell<std::collections::HashSet<&'static [u8], BuildHasherDefault<Fnv>>> = RefCell::new(std::collections::HashSet::default());
}

/// A `'static` copy of a name, made once per distinct name (class names found at run time, for the bridge tables
/// that need `'static` names).
pub fn intern(text: &str) -> &'static str {
    INTERNED.with(|interned| {
        let mut interned = interned.borrow_mut();
        if let Some(found) = interned.get(text) {
            return *found;
        }
        let leaked: &'static str = Box::leak(text.to_owned().into_boxed_str());
        interned.insert(leaked);
        leaked
    })
}

/// `intern` for bytes (a lambda's parameter kinds): one copy per distinct value.
pub fn intern_bytes(bytes: &[u8]) -> &'static [u8] {
    INTERNED_BYTES.with(|interned| {
        let mut interned = interned.borrow_mut();
        if let Some(found) = interned.get(bytes) {
            return *found;
        }
        let leaked: &'static [u8] = Box::leak(bytes.to_vec().into_boxed_slice());
        interned.insert(leaked);
        leaked
    })
}
