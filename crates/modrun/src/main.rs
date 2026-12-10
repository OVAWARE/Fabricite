//! `calcite-modrun [SCRIPT]`: runs every converted mod in `calcite-mods` against a simulated server and prints what
//! they do. See [`calcite_modkit::sim`] for the script format.
//!
//! `calcite-modrun extract SOURCE COUNT ARG... [SOURCE COUNT ARG...]` instead runs Calcite's data extractors on the
//! converted game with the mods loaded, taking the same arguments as `crates/data/build/Extractors.java` does on the
//! JVM: each extractor's source file, how many arguments follow, and the arguments (its output files). The build
//! scripts call this when `CALCITE_MODDED` names this binary, so Calcite's generated tables cover the mods' blocks.
//! Every extractor runs; those that failed are listed in `extract-failed.txt` and the exit status is 2.

use std::io::Read;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("extract") {
        let mut jobs = Vec::new();
        let mut rest = &args[1..];
        while let [source, count, tail @ ..] = rest {
            let count: usize = count.parse().unwrap_or_else(|_| panic!("{count} is not an argument count"));
            let class = std::path::Path::new(source).file_stem().and_then(|stem| stem.to_str()).unwrap_or(source).to_owned();
            jobs.push((class, tail[..count].to_vec()));
            rest = &tail[count..];
        }
        // The extractors that failed are listed in extract-failed.txt (in the working directory, where the build
        // scripts look), one class name per line, and the exit status says so.
        let failed = calcite_modkit::sim::extract(calcite_mods::all(), &jobs);
        let listed: String = failed.iter().map(|(class, _)| format!("{class}\n")).collect();
        if let Err(error) = std::fs::write("extract-failed.txt", listed) {
            eprintln!("extract-failed.txt: {error}");
        }
        if !failed.is_empty() {
            std::process::exit(2);
        }
        return;
    }
    let mut script = String::new();
    match std::env::args().nth(1) {
        Some(path) => script = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}")),
        None => {
            let _ = std::io::stdin().read_to_string(&mut script);
        }
    }
    calcite_modkit::sim::run(calcite_mods::all(), &script, false);
}
