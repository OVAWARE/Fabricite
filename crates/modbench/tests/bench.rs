//! Times converted mod code against the JVM: `crates/modbench/java/Bench.java` runs typical server-mod workloads
//! (arithmetic, collections, strings, Gson, DataFixerUpper codecs over NBT) and prints how long each took. Run it
//! converted with `cargo test --release -p calcite-modbench -- --nocapture`, and on the JVM as `scripts/modbench.sh`
//! does, to compare.

#[test]
fn converted_workloads() {
    let directory = std::env::temp_dir().join(format!("calcite-modbench-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    std::env::set_current_dir(&directory).unwrap();
    let lines = calcite_modkit::sim::run(calcite_modbench::all(), "stop\n", true);
    let _ = std::fs::remove_dir_all(&directory);
    for line in &lines {
        println!("{line}");
    }
    assert!(lines.iter().any(|line| line == "bench done true"), "the benchmark did not finish: {lines:?}");
}
