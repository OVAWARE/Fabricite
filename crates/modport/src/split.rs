//! Splits generated code into several crates.
//!
//! Each converted mod is a module (`src/m3_name/`) of class files (`c7.rs`). Converted vanilla code alone is tens of
//! megabytes and its classes all refer to one another, so splitting by mod is not enough: one crate would still be
//! too large for `rustc` to compile in bounded memory. Instead the class files are packed into crates of a bounded
//! size ("chunks", under `parts/`) that do not depend on one another at all:
//!
//! - a reference to a method in the same chunk stays a direct path (`crate::m3_name::c7::m2`);
//! - a reference to a method in another chunk becomes `calcite_modkit::linked!("m3_name::c7::m2")`, a function
//!   pointer looked up once in a table the top crate installs, then kept in a static at the call site.
//!
//! The top crate keeps each module's `mod.rs` (its class list, mixins and resources), re-exports the class files
//! from their chunks, and builds the link table. `all()` installs the table before any converted code can run, so
//! the server sees no difference. Chunks compile in parallel and none waits for another.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;

use crate::codegen::Output;

type Files = BTreeMap<String, String>;
type Resources = BTreeMap<String, Vec<u8>>;

/// The most generated Rust one chunk holds.
const CHUNK_BYTES: usize = 3 << 20;

/// `src/m3_name/c7.rs` → (`m3_name`, `c7`).
fn class_file(path: &str) -> Option<(&str, &str)> {
    let rest = path.strip_prefix("src/")?;
    let (module, file) = rest.split_once('/')?;
    let class = file.strip_suffix(".rs")?;
    (class.starts_with('c') && class[1..].chars().all(|c| c.is_ascii_digit()) && !class[1..].is_empty()).then_some((module, class))
}

/// Every `crate::m3_name::c7::m2` path in a piece of generated code: where it starts, where it ends, and its parts.
/// The identifier at the start of `text`.
fn word(text: &str) -> &str {
    text.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).map_or(text, |end| &text[..end])
}

fn method_paths(text: &str) -> Vec<(usize, usize, String, String, String)> {
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(at) = text[from..].find("crate::") {
        let start = from + at;
        let after = &text[start + 7..];
        let parts: Vec<&str> = after.splitn(4, "::").collect();
        if parts.len() >= 3 {
            let (module, class) = (parts[0], parts[1]);
            let method = word(parts[2]);
            let is_module = module.starts_with('m') && module.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && module == word(module);
            let is_class = class.starts_with('c') && class.len() > 1 && class[1..].chars().all(|c| c.is_ascii_digit());
            if is_module && is_class && !method.is_empty() {
                let end = start + 7 + module.len() + 2 + class.len() + 2 + method.len();
                found.push((start, end, module.to_owned(), class.to_owned(), method.to_owned()));
                from = end;
                continue;
            }
        }
        from = start + 7;
    }
    found
}

/// The local function that stands for a method in another chunk.
fn trampoline_name(path: &str) -> String {
    format!("linked_{}", path.replace("::", "_"))
}

/// Rewrites `output` as a top crate plus chunk crates under `parts/`.
pub fn split(output: &Output, package: &str) -> (Files, Resources) {
    // Pack the class files into chunks, keeping each mod's classes together and in order.
    let mut classes: Vec<(&str, &str, &String)> = output.files.iter().filter_map(|(path, text)| class_file(path).map(|(module, class)| (module, class, text))).collect();
    classes.sort_by(|left, right| left.0.cmp(right.0).then(left.1[1..].parse::<u64>().unwrap_or(0).cmp(&right.1[1..].parse::<u64>().unwrap_or(0))));
    let mut chunk_of: HashMap<(String, String), usize> = HashMap::new();
    let mut chunks: Vec<Vec<(String, String)>> = Vec::new();
    let mut size = 0;
    for (module, class, text) in &classes {
        if chunks.is_empty() || size + text.len() > CHUNK_BYTES && !chunks.last().is_some_and(Vec::is_empty) {
            chunks.push(Vec::new());
            size = 0;
        }
        size += text.len();
        chunk_of.insert(((*module).to_owned(), (*class).to_owned()), chunks.len() - 1);
        chunks.last_mut().expect("a chunk").push(((*module).to_owned(), (*class).to_owned()));
    }
    let chunk_crate = |number: usize| (format!("{package}-part{number}"), format!("{}_part{number}", package.replace('-', "_")));

    let mut files = Files::new();
    let mut resources = Resources::new();
    // Methods called across chunks: the link table lists them.
    let mut linked: BTreeSet<String> = BTreeSet::new();
    for (module, class, text) in &classes {
        let own = chunk_of[&((*module).to_owned(), (*class).to_owned())];
        let mut rewritten = String::with_capacity(text.len());
        let mut last = 0;
        // Each target in another chunk gets a local function that calls it through the link table: a plain `fn`
        // item, so it also serves where a static (a class's method table) needs a constant.
        let mut trampolines: BTreeSet<String> = BTreeSet::new();
        for (start, end, target_module, target_class, method) in method_paths(text) {
            match chunk_of.get(&(target_module.clone(), target_class.clone())) {
                Some(&other) if other != own => {
                    let path = format!("{target_module}::{target_class}::{method}");
                    rewritten.push_str(&text[last..start]);
                    let _ = write!(rewritten, "{}", trampoline_name(&path));
                    trampolines.insert(path.clone());
                    linked.insert(path);
                    last = end;
                }
                _ => {}
            }
        }
        rewritten.push_str(&text[last..]);
        for path in trampolines {
            let _ = write!(
                rewritten,
                "\n#[inline]\nfn {}(rt: &mut calcite_modkit::rt::Rt<'_>, args: &[calcite_modkit::value::Value]) -> calcite_modkit::class::JResult<calcite_modkit::value::Value> {{ (calcite_modkit::linked!(\"{path}\"))(rt, args) }}\n",
                trampoline_name(&path)
            );
        }
        files.insert(format!("parts/part{own}/src/{module}/{class}.rs"), rewritten);
    }
    for (number, members) in chunks.iter().enumerate() {
        let (name, _) = chunk_crate(number);
        let mut by_module: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for (module, class) in members {
            by_module.entry(module).or_default().push(class);
        }
        let mut lib = String::from("//! Part of the mods converted by calcite-modport. Generated: do not edit.\n#![allow(clippy::all, unused)]\n\n");
        for (module, classes) in by_module {
            let _ = writeln!(lib, "pub mod {module} {{");
            for class in classes {
                let _ = writeln!(lib, "    pub mod {class};");
            }
            lib.push_str("}\n");
        }
        files.insert(format!("parts/part{number}/src/lib.rs"), lib);
        let manifest = format!(
            "# Generated by calcite-modport: do not edit.\n[package]\nname = \"{name}\"\nversion.workspace = true\nedition.workspace = true\npublish = false\n\n[dependencies]\ncalcite-modkit.workspace = true\n\n[lints.rust]\nunsafe_code = \"forbid\"\n"
        );
        files.insert(format!("parts/part{number}/Cargo.toml"), manifest);
    }

    // The top crate: each module's mod.rs, with its class files re-exported from their chunks.
    for (path, text) in &output.files {
        if class_file(path).is_some() || path == "src/lib.rs" {
            continue;
        }
        let Some(module) = path.strip_prefix("src/").and_then(|rest| rest.strip_suffix("/mod.rs")) else {
            files.insert(path.clone(), text.clone());
            continue;
        };
        let mut rewritten = String::with_capacity(text.len());
        for line in text.lines() {
            let declared = line.strip_prefix("pub mod ").and_then(|rest| rest.strip_suffix(';'));
            match declared.and_then(|class| chunk_of.get(&(module.to_owned(), class.to_owned())).map(|&chunk| (class, chunk))) {
                Some((class, chunk)) => {
                    let _ = writeln!(rewritten, "pub use ::{}::{module}::{class};", chunk_crate(chunk).1);
                }
                None => {
                    rewritten.push_str(line);
                    rewritten.push('\n');
                }
            }
        }
        files.insert(path.clone(), rewritten);
    }
    for (path, bytes) in &output.resources {
        resources.insert(path.clone(), bytes.clone());
    }
    let original = output.files.get("src/lib.rs").map_or("", String::as_str);
    let mut lib = String::new();
    let mut installed = false;
    for line in original.lines() {
        // all() installs the link table before handing the mods out.
        if !installed && line.trim_start().starts_with("pub fn all()") {
            lib.push_str("/// Methods that converted code calls across chunks, by path.\nfn link_table() -> Vec<(&'static str, calcite_modkit::class::MethodFn)> {\n    vec![\n");
            for path in &linked {
                let _ = writeln!(lib, "        ({path:?}, {path}),");
            }
            lib.push_str("    ]\n}\n\n");
            lib.push_str(line);
            lib.push('\n');
            lib.push_str("    calcite_modkit::linker::install(link_table);\n");
            installed = true;
            continue;
        }
        lib.push_str(line);
        lib.push('\n');
    }
    files.insert("src/lib.rs".to_owned(), lib);
    let mut manifest = format!(
        "# Generated by calcite-modport: do not edit. The converted code is split into the crates under parts/.\n[package]\nname = \"{package}\"\nversion.workspace = true\nedition.workspace = true\npublish = false\n\n[dependencies]\ncalcite-modkit.workspace = true\n"
    );
    for number in 0..chunks.len() {
        let _ = writeln!(manifest, "{} = {{ path = \"parts/part{number}\" }}", chunk_crate(number).0);
    }
    manifest.push_str("\n[lints.rust]\nunsafe_code = \"forbid\"\n");
    files.insert("Cargo.toml".to_owned(), manifest);
    (files, resources)
}
