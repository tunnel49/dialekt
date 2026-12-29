//! Nothing is lost on the way from openspec/specs to dialekt/spec. This goes away with openspec/.

use std::collections::BTreeSet;
use std::path::Path;

const FROM: &str = "# From OpenSpec: ";

/// The texts of the files two folders down, each with the name of its folder.
fn texts(folder: &str) -> Vec<(String, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(folder);
    let mut all = Vec::new();
    for folder in root
        .read_dir()
        .unwrap()
        .map(|f| f.unwrap().path())
        .filter(|f| f.is_dir())
    {
        let name = folder.file_name().unwrap().to_str().unwrap().to_string();
        for file in folder.read_dir().unwrap() {
            all.push((name.clone(), std::fs::read_to_string(file.unwrap().path()).unwrap()));
        }
    }
    all
}

#[test]
fn every_scenario_in_openspec_has_a_successor() {
    let mut old = BTreeSet::new();
    for (spec, text) in texts("openspec/specs") {
        let names = text.lines().filter_map(|l| l.strip_prefix("#### Scenario: "));
        old.extend(names.map(|name| format!("{spec} / {name}")));
    }
    let mut named = BTreeSet::new();
    for (_, text) in texts("dialekt/spec") {
        let comments = text.lines().filter_map(|l| l.trim().strip_prefix(FROM));
        named.extend(comments.map(str::to_string));
    }
    let lost: Vec<_> = old.difference(&named).collect();
    assert!(
        lost.is_empty(),
        "no scenario in dialekt/spec/ came from these: {lost:#?}"
    );
    let gone: Vec<_> = named.difference(&old).collect();
    assert!(
        gone.is_empty(),
        "a comment in dialekt/spec/ names these, and they aren't there: {gone:#?}"
    );
}
