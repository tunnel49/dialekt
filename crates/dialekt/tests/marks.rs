//! What the scenarios of dialekt/spec/changes/changes.feature don't say about a change.

use dialekt::change;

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
