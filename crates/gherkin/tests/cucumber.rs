//! Cucumber's own test files are in the folder cucumber. Each is read as Cucumber reads it, or refused.

use gherkin::{Feature, Group, Step};
use yaml_serde::Value;

/// What a file holds: outside the rules and then in each rule, the steps of the background and the scenarios.
type Groups = Vec<(Vec<Plain>, Vec<(u64, String, Vec<Plain>)>)>;
/// A step: its line, its text, its block and its table.
type Plain = (u64, String, Option<String>, Vec<Vec<String>>);

fn ours(feature: &Feature) -> Groups {
    let steps = |all: &[Step]| -> Vec<Plain> {
        all.iter()
            .map(|s| (s.line as u64, s.text.clone(), s.block.clone(), s.table.clone()))
            .collect()
    };
    let group = |g: &Group| {
        let scenarios = g
            .scenarios
            .iter()
            .map(|s| (s.line as u64, s.name.clone(), steps(&s.steps)));
        (steps(g.background.as_deref().unwrap_or_default()), scenarios.collect())
    };
    std::iter::once(&feature.outside)
        .chain(&feature.rules)
        .map(group)
        .collect()
}

fn all(list: &Value) -> impl Iterator<Item = &Value> {
    list.as_sequence().into_iter().flatten()
}

fn text(value: &Value) -> String {
    value.as_str().unwrap().to_string()
}

fn line(node: &Value) -> u64 {
    node["location"]["line"].as_u64().unwrap()
}

fn cucumbers(children: &Value) -> Groups {
    let row = |r: &Value| all(&r["cells"]).map(|c| text(&c["value"])).collect();
    let steps = |node: &Value| -> Vec<Plain> {
        let step = |s: &Value| {
            let block = s.get("docString").map(|b| text(&b["content"]));
            let table = s.get("dataTable").map(|t| all(&t["rows"]).map(row).collect());
            (line(s), text(&s["text"]), block, table.unwrap_or_default())
        };
        all(&node["steps"]).map(step).collect()
    };
    let background = all(children)
        .filter_map(|c| c.get("background"))
        .flat_map(steps)
        .collect();
    let scenarios = all(children)
        .filter_map(|c| c.get("scenario"))
        .map(|s| (line(s), text(&s["name"]), steps(s)));
    let rules = all(children)
        .filter_map(|c| c.get("rule"))
        .flat_map(|r| cucumbers(&r["children"]));
    std::iter::once((background, scenarios.collect()))
        .chain(rules)
        .collect()
}

/// The paths of the feature files in a folder, without their ending, in order.
fn files(folder: &str) -> Vec<String> {
    let entries = std::fs::read_dir(format!("{}/tests/cucumber/{folder}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let paths = entries.map(|e| e.unwrap().path().to_str().unwrap().to_string());
    let mut files: Vec<String> = paths
        .filter_map(|p| p.strip_suffix(".feature").map(str::to_string))
        .collect();
    files.sort();
    files
}

fn read(path: &str) -> String {
    std::fs::read_to_string(path).unwrap()
}

// Scenario: Cucumber's good files
#[test]
fn good_files_are_read_as_cucumber_reads_them_or_refused() {
    let mut same = Vec::new();
    for file in files("good") {
        let Ok(feature) = gherkin::parse(&read(&format!("{file}.feature"))) else {
            continue;
        };
        let theirs: Value = yaml_serde::from_str(&read(&format!("{file}.feature.ast.ndjson"))).unwrap();
        let theirs = &theirs["gherkinDocument"]["feature"];
        assert_eq!(feature.line as u64, line(theirs), "{file}");
        assert_eq!(ours(&feature), cucumbers(&theirs["children"]), "{file}");
        same.push(file.rsplit('/').next().unwrap().to_string());
    }
    let wanted = [
        "background",
        "datatables",
        "datatables_with_new_lines",
        "escaped_pipes",
        "incomplete_feature_1",
        "incomplete_feature_2",
        "language",
        "minimal",
        "minimal.crlf",
        "rule_without_name_and_description",
        "trim_space",
        "trim_tab",
        "very_long",
    ];
    assert_eq!(same, wanted);
}

// Scenario: Cucumber's bad files
#[test]
fn bad_files_are_refused() {
    let files = files("bad");
    assert!(!files.is_empty());
    for file in files {
        assert!(gherkin::parse(&read(&format!("{file}.feature"))).is_err(), "{file}");
    }
}
