//! Reads Cucumber's own test files, and compares what the parser makes of them with what Cucumber does.

use std::path::Path;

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

/// The names of the files in a folder, by what comes of them.
#[derive(Default)]
pub struct Files {
    pub same: Vec<String>,
    pub refused: Vec<String>,
    /// Those that are read, but not as Cucumber reads them.
    pub different: Vec<String>,
}

/// Reads every feature file in the folder. The file beside it says what Cucumber makes of it.
pub fn read_files(folder: &Path) -> Result<Files, String> {
    let read = |path: &Path| std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()));
    let entries = std::fs::read_dir(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let names = entries.filter_map(|e| Some(e.ok()?.file_name().to_str()?.strip_suffix(".feature")?.to_string()));
    let mut names: Vec<String> = names.collect();
    names.sort();
    let mut files = Files::default();
    for name in names {
        let list = match gherkin::parse(&read(&folder.join(format!("{name}.feature")))?) {
            Err(_) => &mut files.refused,
            Ok(feature) => {
                let theirs = read(&folder.join(format!("{name}.feature.ast.ndjson")))?;
                let theirs: Value = yaml_serde::from_str(&theirs).map_err(|e| format!("{name}: {e}"))?;
                let theirs = &theirs["gherkinDocument"]["feature"];
                if feature.line as u64 == line(theirs) && ours(&feature) == cucumbers(&theirs["children"]) {
                    &mut files.same
                } else {
                    &mut files.different
                }
            }
        };
        list.push(name);
    }
    Ok(files)
}
