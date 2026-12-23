//! Writes the lists of the content compiled into the backend, so a new scenario or recording is
//! its file alone:
//!
//! data/scenarios/*.json ─► $OUT_DIR/scenarios.rs  `const SCENARIOS: &[&str]`
//! qa/fixtures/*.json    ─► $OUT_DIR/fixtures.rs   `const FIXTURES: &[(&str, &str)]` (name, json)

use std::path::Path;

const SCENARIOS: &str = "data/scenarios";
const FIXTURES: &str = "qa/fixtures";
/// Recorded phrases of the word list: they sit with the fixtures but belong to no scenario.
const PHRASES: &str = "phrases";
/// From this crate to the repository, where both folders are.
const ROOT: &str = "../..";

fn main() {
    let scenarios: String = names(SCENARIOS)
        .iter()
        .map(|n| format!("    {},\n", include(SCENARIOS, n)))
        .collect();
    write(
        "scenarios.rs",
        &format!("const SCENARIOS: &[&str] = &[\n{scenarios}];\n"),
    );

    let fixtures: String = names(FIXTURES)
        .iter()
        .filter(|n| *n != PHRASES)
        .map(|n| format!("    ({n:?}, {}),\n", include(FIXTURES, n)))
        .collect();
    write(
        "fixtures.rs",
        &format!("const FIXTURES: &[(&str, &str)] = &[\n{fixtures}];\n"),
    );
}

/// The names (without `.json`) of the folder's files, sorted so that every build is the same.
/// Cargo runs this script again when the folder changes.
fn names(folder: &str) -> Vec<String> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(ROOT)
        .join(folder);
    println!("cargo:rerun-if-changed={ROOT}/{folder}");

    let entries =
        std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("content folder {}: {e}", dir.display()));
    let mut names: Vec<String> = entries
        .map(|e| e.expect("readable content folder").path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .map(|p| {
            let name = p.file_stem().and_then(|n| n.to_str());
            name.expect("content file names are UTF-8").to_string()
        })
        .collect();
    names.sort();
    names
}

/// `include_str!` of one file, from the crate that compiles it.
fn include(folder: &str, name: &str) -> String {
    let path = format!("/{ROOT}/{folder}/{name}.json");
    format!("include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"), {path:?}))")
}

fn write(file: &str, code: &str) {
    let out = std::env::var_os("OUT_DIR").expect("cargo sets OUT_DIR");
    std::fs::write(Path::new(&out).join(file), code).expect("OUT_DIR is writable");
}
