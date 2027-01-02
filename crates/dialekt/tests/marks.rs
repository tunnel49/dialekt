//! What the scenarios of dialekt/spec/changes/changes.feature don't say about a change.

use dialekt::change;

/// The text after a change without an error. A refused change gives the original text, which could hide that it was.
fn changed(before: &str, new: &str) -> String {
    let (after, errors) = change(before, new);
    assert!(errors.is_empty(), "{errors:?}");
    after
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
        assert_eq!(changed(text, "Feature: a"), text);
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
        let after = changed(before, &format!("Feature: a\n{new}"));
        assert!(after.ends_with("\n\n    Scenario: e\n      Given f\n") || after.contains("\n\n  Rule: g\n"));
        assert_eq!(changed(&after, &format!("Feature: a\n{gone}")), before);
    }
}

#[test]
fn a_specification_that_cant_be_read_is_told_as_such() {
    let (text, errors) = change("Feature: a\n  Scenario: b\n    Givn c", "Feature: a");
    assert_eq!(text, "Feature: a\n  Scenario: b\n    Givn c");
    assert_eq!((errors.len(), errors[0].line), (1, 3));
    assert!(errors[0].why.starts_with("the specification itself can't be read"));
}

#[test]
fn another_top_goes_with_other_marks() {
    let before = "Feature: a\n  Old.\n\n  Background:\n    Given d\n\n  Scenario: b\n    Given c\n";
    let new = "~ Feature: a\n  New.\n\n  Background:\n    Given e\n\n  + Scenario: f\n    Given g";
    let after = "Feature: a\n  New.\n\n  Background:\n    Given e\n\n  Scenario: b\n    Given c\n\n  Scenario: f\n    Given g\n";
    assert_eq!(changed(before, new), after);
}

#[test]
fn some_marks_above_the_scenarios_are_refused() {
    for (new, why) in [
        ("x Feature: a", "can't go away"),
        ("Feature: a\n  ~ Background:\n    Given e", "with its feature"),
    ] {
        let errors = change("Feature: a\n  Background:\n    Given d\n", new).1;
        assert!(errors[0].why.contains(why), "{errors:?}");
    }
}
