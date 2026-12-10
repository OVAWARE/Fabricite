//! `calcite-modrun [SCRIPT]`: runs every converted mod in `calcite-mods` against a simulated server and prints what
//! they do. See [`calcite_modkit::sim`] for the script format.

use std::io::Read;

fn main() {
    let mut script = String::new();
    match std::env::args().nth(1) {
        Some(path) => script = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}")),
        None => {
            let _ = std::io::stdin().read_to_string(&mut script);
        }
    }
    calcite_modkit::sim::run(calcite_mods::all(), &script, false);
}
