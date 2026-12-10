use std::path::Path;

use calcite_vanilla::Vanilla;

pub fn run(manifest_dir: &Path, vanilla: &Vanilla, source: &str, out_dir: &Path, args: &[&Path]) {
    let args: Vec<&std::ffi::OsStr> = args.iter().map(|arg| arg.as_os_str()).collect();
    let status = vanilla.run_extractor(&manifest_dir.join(source), &args, out_dir);
    assert!(status.success(), "{source} failed with {status}");
    println!("cargo::rerun-if-changed={}", manifest_dir.join(source).display());
}
