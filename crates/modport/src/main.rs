//! `calcite-modport [--out DIR] [--report FILE] [--top N] [--check] JAR...` (or `--none` to write the crate with no mods)
//!
//! Converts mod jars into the `calcite-mods` crate (by default `crates/mods` of this workspace). Rebuild Calcite
//! afterwards and the mods run inside it; `restart` in the console swaps the new build in without kicking anyone.

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

fn main() -> ExitCode {
    let mut out = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../mods"));
    let mut report_path: Option<PathBuf> = None;
    let mut check = false;
    let mut keep_all = false;
    let mut libraries = true;
    let mut none = false;
    let mut top = 60;
    let mut jars: Vec<PathBuf> = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--out" => out = args.next().map(PathBuf::from).unwrap_or(out),
            "--report" => report_path = args.next().map(PathBuf::from),
            "--check" => check = true,
            "--keep-all" => keep_all = true,
            "--no-libraries" => libraries = false,
            // Writes the mods crate with no mods in it: the server runs vanilla only.
            "--none" => none = true,
            "--top" => top = args.next().and_then(|count| count.parse().ok()).unwrap_or(top),
            "--help" | "-h" => {
                eprintln!("usage: calcite-modport [--out DIR] [--report FILE] [--check] [--keep-all] [--no-libraries] [--top N] JAR...\n       calcite-modport [--out DIR] --none");
                return ExitCode::SUCCESS;
            }
            _ => {
                let path = PathBuf::from(&arg);
                if path.is_dir() {
                    let mut found: Vec<PathBuf> = std::fs::read_dir(&path).map(|entries| entries.filter_map(Result::ok).map(|entry| entry.path()).filter(|path| path.extension().is_some_and(|ext| ext == "jar")).collect()).unwrap_or_default();
                    found.sort();
                    jars.extend(found);
                } else {
                    jars.push(path);
                }
            }
        }
    }
    if jars.is_empty() && !none {
        eprintln!("usage: calcite-modport [--out DIR] [--report FILE] [--check] JAR... (or --none for no mods)");
        return ExitCode::FAILURE;
    }
    if none {
        jars.clear();
        libraries = false;
    }
    let started = Instant::now();
    let refs: Vec<&Path> = jars.iter().map(PathBuf::as_path).collect();
    let library_paths = if libraries { calcite_modport::vanilla_libraries(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../.vanilla"))) } else { Vec::new() };
    let library_refs: Vec<&Path> = library_paths.iter().map(PathBuf::as_path).collect();
    let options = calcite_modport::codegen::Options { keep_all };
    let (batch, output) = match calcite_modport::convert(&refs, &library_refs, &options) {
        Ok(result) => result,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::FAILURE;
        }
    };
    let elapsed = started.elapsed();
    for (jar, stats) in batch.mods.iter().zip(&output.stats) {
        println!("{}", calcite_modport::report::summary_line(&format!("{} {}", jar.id, jar.version), stats));
    }
    let bytes: usize = output.files.values().map(String::len).sum();
    println!("Converted {} mods in {:.2}s into {} files ({:.1} MB of Rust)", batch.mods.len(), elapsed.as_secs_f64(), output.files.len(), bytes as f64 / 1e6);
    let report = calcite_modport::report::markdown(&batch, &output.stats, &output.problems, top);
    if let Some(path) = report_path {
        if let Err(error) = std::fs::write(&path, &report) {
            eprintln!("error: {}: {error}", path.display());
            return ExitCode::FAILURE;
        }
    }
    if !check {
        if let Err(error) = calcite_modport::codegen::write(&out, &output) {
            eprintln!("error: {}: {error}", out.display());
            return ExitCode::FAILURE;
        }
        println!("Wrote {}", out.display());
    }
    ExitCode::SUCCESS
}
