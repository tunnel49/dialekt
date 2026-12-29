//! Runs dialekt/spec/changes/changes.feature. The code behind the words of `changes v0` is here.

use std::path::Path;

use dialekt::{Code, Data, Module, Part, change, run_in, texts};
use yaml_serde::{Mapping, Value};

const PAGE: &str = include_str!("../../../dialekt/dsl/changes.yaml");

/// The functions that `changes v0` calls. A specification is known by its place in the list.
fn changes() -> Code<Vec<String>> {
    Code::new(PAGE, Vec::new)
        .introduces("add_specification", |all: &mut Vec<String>, args| {
            all.push(args[0].text()?.to_string());
            Ok((all.len() - 1).to_string())
        })
        .gives("read_page", |_, args| {
            let [name] = texts(args)?;
            let all = changes().vocabularies();
            let found = all.iter().find(|v| v.called() == name).ok_or("it isn't there")?;
            Ok(Part::Value(
                yaml_serde::from_str(&found.text).map_err(|e| e.to_string())?,
            ))
        })
        .gives("change", |all, args| {
            let [at, new] = texts(args)?;
            let old = &all[at.parse::<usize>().map_err(|e| e.to_string())?];
            Ok(Part::Value(match change(old, new) {
                Ok(text) => row([("text", text)]),
                Err(all) => {
                    let all = all
                        .iter()
                        .map(|m| row([("at", m.at.clone()), ("cause", m.cause.to_string())]));
                    row([("mistakes", all.collect::<Vec<Value>>())])
                }
            }))
        })
}

fn row(columns: impl IntoIterator<Item = (&'static str, impl Into<Value>)>) -> Value {
    let all = columns.into_iter().map(|(name, value)| (name.into(), value.into()));
    Value::Mapping(all.collect::<Mapping>())
}

fn passes(path: &str, scenario: &str) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let text = std::fs::read_to_string(root.join(path)).unwrap();
    let outcomes = match run_in(&root, &[&changes(), &Data], &text) {
        Ok(outcomes) => outcomes,
        Err(mistakes) => panic!("{}", mistakes.iter().map(|m| format!("\n{m}")).collect::<String>()),
    };
    let stopped = outcomes.iter().filter(|o| o.stopped.is_some());
    let stopped: String = stopped.map(|o| format!("\n{o}")).collect();
    assert!(stopped.is_empty(), "{stopped}");
    // A run that leaves out scenarios would pass too, so they are counted in another way.
    let headings = text.lines().filter(|l| l.starts_with(scenario)).count();
    assert!(headings > 0);
    assert_eq!(outcomes.len(), headings);
}

#[test]
fn it_runs_the_specification_of_changes() {
    passes("dialekt/spec/changes/changes.feature", "    Scenario: ");
}

// Until openspec/ is gone, both are run.
#[test]
fn it_runs_what_it_came_from() {
    passes("openspec/specs/changes-in-a-task/spec.md", "#### Scenario: ");
}

#[test]
fn a_change_that_mentions_nothing_changes_nothing() {
    let all = [
        "\n# a\r\nFeature: a\r\n  Scenario: b  \r\n\r\n",
        "Feature: a",
        "Feature: a\n\n\n",
        "Feature: a\n\tRule: b\n# c\n\n",
    ];
    for text in all {
        assert_eq!(change(text, "Feature: a").unwrap(), text);
    }
}

#[test]
fn what_is_added_and_taken_away_leaves_no_trace() {
    let before = "Feature: a\n  Rule: b\n    Scenario: c\n      Given d\n";
    let scenario = "    + Scenario: e\n      Given f";
    for (new, gone) in [
        (format!("  Rule: b\n{scenario}"), "  Rule: b\n    x Scenario: e"),
        (format!("  + Rule: g\n{scenario}"), "  x Rule: g"),
    ] {
        let after = change(before, &format!("Feature: a\n{new}")).unwrap();
        assert!(after.ends_with("\n\n    Scenario: e\n      Given f\n") || after.contains("\n\n  Rule: g\n"));
        assert_eq!(change(&after, &format!("Feature: a\n{gone}")).unwrap(), before);
    }
}

#[test]
fn a_specification_that_cant_be_read_is_told_as_such() {
    let mistakes = change("Feature: a\n  Scenario: b\n    Givn c", "Feature: a").unwrap_err();
    assert_eq!((mistakes.len(), mistakes[0].line), (1, 3));
    assert!(mistakes[0].why.starts_with("the specification itself can't be read"));
}
