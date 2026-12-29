//! Cucumber's own test files are in the folder cucumber. Each is read as Cucumber reads it, or refused. The specification
//! says the same, but it is read by this parser itself, so a fault could hide there.

#[path = "cucumber/compare.rs"]
mod compare;

use std::path::Path;

fn files(folder: &str) -> compare::Files {
    let all = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cucumber");
    compare::read_files(&all.join(folder)).unwrap()
}

// Scenario: Cucumber's good files
#[test]
fn good_files_are_read_as_cucumber_reads_them_or_refused() {
    let files = files("good");
    assert_eq!(files.different, [""; 0]);
    assert_eq!(files.same.len(), 13, "{:?}", files.same);
}

// Scenario: Cucumber's bad files
#[test]
fn bad_files_are_refused() {
    let files = files("bad");
    assert_eq!([files.same, files.different].concat(), [""; 0]);
    assert!(!files.refused.is_empty());
}
