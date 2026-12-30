//! The code behind the words of `tasks v0`, and a test that dialekt can use them. No specification does yet.

use dialekt::{Code, Data, Outcome, Part, Stop, run};
use yaml_serde::{Mapping, Value};

const PAGE: &str = include_str!("../../../dialekt/dsl/tasks.yaml");

/// The functions that `tasks v0` calls. The files are a value, so nothing is kept between two steps.
fn tasks() -> Code<()> {
    Code::new(PAGE, || ())
        .gives("same", |_, args| Ok(args[0].clone()))
        .gives("nothing", |_, _| Ok(Part::Value(Value::Mapping(Mapping::new()))))
        .gives("put", |_, _| Err("not built yet".to_string()))
}

fn outcome(steps: &str) -> Outcome {
    let text = format!("Feature: tasks\n  Uses:\n    data v0\n    tasks v0\n\n  Scenario: files\n{steps}");
    let mut outcomes = run(&[&tasks(), &Data], &text).unwrap_or_else(|e| panic!("{e:#?}"));
    assert_eq!(outcomes.len(), 1);
    outcomes.remove(0)
}

#[test]
fn the_files_of_a_repository_are_texts_by_their_paths() {
    let steps = r#"    Given a repository with these files: -> $original
      ```
      dialekt/spec/lamps/lamps.feature: |
        Feature: lamps
      dialekt/dsl/lamps.yaml: "language: lamps"
      ```
    Then $original equals:
      ```
      dialekt/dsl/lamps.yaml: "language: lamps"
      dialekt/spec/lamps/lamps.feature: "Feature: lamps\n"
      ```
    Given an empty repository
    Then $result doesn't equal $original
"#;
    assert_eq!(outcome(steps).stopped, None);
}

/// The steps of the example in the Task: names and fields fit, and only the function behind the action is missing.
#[test]
fn a_change_stops_since_nothing_puts_it_yet() {
    let steps = r#"    Given an empty repository -> $original
    When the change of Task 70 is put into $original:
      """
      |
        `dialekt/dsl/lamps.yaml`

        ```yaml
        language: lamps
        ```
      """
    Then $result.files equals $original
    And $result.errors equals:
      | line | cause     |
      | 6    | not there |
"#;
    let stopped = outcome(steps).stopped.expect("it stops");
    assert_eq!(stopped.at, "the change of Task 70 is put into $original:");
    assert_eq!(stopped.why, Stop::Undone("not built yet".to_string()));
}
