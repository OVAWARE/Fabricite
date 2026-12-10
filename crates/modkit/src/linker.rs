//! Calls between converted code in different crates.
//!
//! Large conversions are split into crates that do not depend on one another (see calcite-modport's `split`). A
//! call from one into another names its target by path; the top crate installs the table of those paths when the
//! mods are first listed, and each call site keeps the function pointer it found (`linked!`).

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::class::MethodFn;

static TABLE: OnceLock<HashMap<&'static str, MethodFn>> = OnceLock::new();

/// Installs the link table (once; later calls keep the first).
pub fn install(table: fn() -> Vec<(&'static str, MethodFn)>) {
    TABLE.get_or_init(|| table().into_iter().collect());
}

/// The method at a path.
///
/// # Panics
///
/// If the path is not in the table, which would be a bug in the converter: every path it writes into a call site
/// it also writes into the table.
pub fn resolve(path: &str) -> MethodFn {
    match TABLE.get().and_then(|table| table.get(path)) {
        Some(found) => *found,
        None => panic!("converted method {path} is not linked"),
    }
}

/// A converted method in another crate, found once per call site.
#[macro_export]
macro_rules! linked {
    ($path:literal) => {{
        static FOUND: ::std::sync::OnceLock<$crate::class::MethodFn> = ::std::sync::OnceLock::new();
        *FOUND.get_or_init(|| $crate::linker::resolve($path))
    }};
}
