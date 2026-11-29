//! The files `llvm-cov.sh` leaves out of the denominator (for the local run and CI's alike) are named in its `IGNORE`
//! regex, and every one still exists, so an exclusion cannot outlive what it excluded. No database.

use std::path::Path;

/// The files the script names, as the regex spells them (a `.` is escaped there).
const FILES: [&str; 5] = [
    "migration/build.rs",
    "src/openapi_bodies.rs",
    "src/auth/tests.rs",
    "src/auth/area_tests.rs",
    "src/tba/tests.rs",
];

#[test]
fn llvm_cov_script_excludes_only_files_that_exist() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = std::fs::read_to_string(dir.join("llvm-cov.sh")).expect("llvm-cov.sh");
    let regex = script
        .lines()
        .find(|l| l.starts_with("IGNORE='"))
        .expect("an IGNORE regex in llvm-cov.sh");
    for file in FILES.iter().chain(["src/datetime/golden.rs"].iter()) {
        assert!(
            regex.contains(&file.replace('.', "\\.")),
            "llvm-cov.sh excludes {file}"
        );
        assert!(dir.join(file).exists(), "the excluded {file} exists");
    }
    // Test code and benchmarks are left out by directory.
    assert!(regex.contains("tests|benches|fuzz|target"));
}
