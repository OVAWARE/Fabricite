//! Behaviour hooks whose declaring class no rule maps.
//!
//! In a vanilla build every such class is a gap in Calcite's port, and the build fails listing them. In a modded
//! build the extra classes are the mods' own (vanilla's are all mapped): those take the rule of the vanilla base
//! the hook falls back to (`Block`, `Item`, ...) and are listed as a build warning, the mod behaviour Calcite does
//! not run yet.

use std::collections::BTreeSet;
use std::sync::Mutex;

static UNMAPPED: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());
static MOD_HOOKS: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

/// The base classes whose rule an unmapped mod class falls back to, most specific first. The empty name is the
/// rule for no override at all (a hook the vanilla base does not have, such as bonemeal on a plain block).
const BASES: &[&str] = &["Block", "BlockBehaviour", "Item", "Fluid", "MobEffect", "Entity", "BlockItem", ""];

/// Whether this is a modded build (`scripts/mods.sh`), whose tables include mod blocks and items.
pub fn modded() -> bool {
    std::env::var_os("CALCITE_MODDED").is_some_and(|value| !value.is_empty())
}

pub fn mapped<'a>(rules: &[(&str, &'a str)], hook: &str, class: &str) -> &'a str {
    match rules.iter().find(|(name, _)| *name == class) {
        Some((_, rule)) => rule,
        None => {
            let base = modded().then(|| BASES.iter().find_map(|base| rules.iter().find(|(name, _)| name == base))).flatten();
            match base {
                Some((_, rule)) => {
                    mod_hook(hook, class);
                    rule
                }
                None => {
                    note(hook, class);
                    "Unmapped"
                }
            }
        }
    }
}

/// A rule picked by class name: `known` when it maps one, else, in a modded build, `fallback` (the vanilla base's
/// rule) with the mod's hook listed; a vanilla build fails on it.
pub fn or_mod_default<T>(known: Option<T>, fallback: T, hook: &str, class: &str) -> T {
    match known {
        Some(rule) => rule,
        None if modded() => {
            mod_hook(hook, class);
            fallback
        }
        None => panic!("{hook} from {class} is not ported"),
    }
}

pub fn note(hook: &str, class: &str) {
    UNMAPPED.lock().expect("the unmapped list is never poisoned").insert(format!("{hook} from {class}"));
}

/// A mod's own override of a hook Calcite answers with a table: the vanilla rule stands in until mod code runs in
/// the world.
pub fn mod_hook(hook: &str, class: &str) {
    MOD_HOOKS.lock().expect("the mod hook list is never poisoned").insert(format!("{hook} from {class}"));
}

pub fn check() {
    let unmapped = UNMAPPED.lock().expect("the unmapped list is never poisoned");
    let lines: Vec<&str> = unmapped.iter().map(String::as_str).collect();
    assert!(lines.is_empty(), "these hooks come from classes no rule maps, so their behaviour is not ported:\n{}", lines.join("\n"));
    let hooks = MOD_HOOKS.lock().expect("the mod hook list is never poisoned");
    if !hooks.is_empty() {
        println!("cargo::warning={} mod overrides of block and item hooks use the vanilla rule for now (see mod-hooks.txt in the build output)", hooks.len());
        let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("cargo sets OUT_DIR"));
        let list: Vec<&str> = hooks.iter().map(String::as_str).collect();
        std::fs::write(out.join("mod-hooks.txt"), list.join("\n") + "\n").expect("OUT_DIR is writable");
    }
}
