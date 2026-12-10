//! The converted conformance program must print exactly what the JVM printed (`expected.txt`).
//! `scripts/conformance.sh` rebuilds the jar, the JVM's output and the converted code from `java/`.

#[test]
fn converted_program_matches_the_jvm() {
    let directory = std::env::temp_dir().join(format!("calcite-conformance-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    std::env::set_current_dir(&directory).unwrap();
    let lines = calcite_modkit::sim::run(calcite_conformance::all(), "stop\n", true);
    let _ = std::fs::remove_dir_all(&directory);
    let expected = include_str!("../expected.txt");
    let mut mismatches = Vec::new();
    for (index, line) in expected.lines().enumerate() {
        let actual = lines.get(index).map_or("<missing>", String::as_str);
        if actual != line {
            mismatches.push(format!("line {}:\n  jvm:  {line}\n  rust: {actual}", index + 1));
        }
    }
    if lines.len() > expected.lines().count() {
        mismatches.push(format!("extra lines: {:?}", &lines[expected.lines().count()..]));
    }
    assert!(mismatches.is_empty(), "{} differences:\n{}", mismatches.len(), mismatches.join("\n"));
}
