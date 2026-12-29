//! What goes further than the scenarios in dialekt/spec/gherkin/gherkin.feature.

use gherkin::{Feature, Keyword, Mistake, Step, parse};

fn feature(text: &str) -> Feature {
    parse(text).unwrap_or_else(|mistakes| panic!("{mistakes:?}\n{text}"))
}

fn mistakes(text: &str) -> Vec<Mistake> {
    parse(text).expect_err(text)
}

fn lines(mistakes: &[Mistake]) -> Vec<usize> {
    mistakes.iter().map(|m| m.line).collect()
}

/// The steps of a feature's only scenario, whose first line is line 3.
fn only(text: &str) -> Vec<Step> {
    feature(&format!("Feature: x\nScenario: y\n{text}"))
        .outside
        .scenarios
        .remove(0)
        .steps
}

// Scenario: What And and But stand for
#[test]
fn what_and_and_but_stand_for() {
    use Keyword::{Given, Then, When};
    let keywords = |text| only(text).iter().map(|s| s.keyword).collect::<Vec<_>>();
    assert_eq!(
        keywords("Given a\nAnd b\nWhen c\nThen d\nBut e\nAnd f"),
        [Given, Given, When, Then, Then, Then]
    );
    assert_eq!(keywords("And a\nThen b"), [Given, Then]);
    assert_eq!(keywords("But a"), [Given]);
}

#[test]
fn the_text_of_a_block() {
    let block = |text| only(text)[0].block.clone().unwrap();
    assert_eq!(block("Given a:\n```\n@b\n  | c\n\"\"\"\n```"), "@b\n  | c\n\"\"\"");
    assert_eq!(
        block("Given a:\n  ```\n b\n\u{3000}\u{3000}\u{3000}c\n  ```"),
        "b\n\u{3000}c"
    );
    assert_eq!(block("Given a:\n```\n```"), "");
    assert_eq!(block("Given a:\n\"\"\"\n\\\"\\\"\\\"\n\"\"\""), "\"\"\"");
    assert_eq!(block("Given a:\n```\n\\`\\`\\`\n```"), "```");
}

// Scenario: What a cell can hold
#[test]
fn what_a_cell_can_hold() {
    let row = |row| only(&format!("Given a:\n{row}"))[0].table[0].clone();
    assert_eq!(
        row(r"| a \| b | \\ | two\nlines |  |"),
        ["a | b", "\\", "two\nlines", ""]
    );
    assert_eq!(row(r"|\a|\\n|"), [r"\a", r"\n"]);
}

// Scenario: Lines in the wrong place
#[test]
fn lines_in_the_wrong_place() {
    for (what, text, line, why) in [
        ("free text under a scenario", "text", 3, "neither a step nor a heading"),
        (
            "free text that has a colon",
            "Senario: z",
            3,
            "neither a step nor a heading",
        ),
        (
            "a second feature",
            "Feature: z\nScenario: z\nGiven a",
            3,
            "second feature",
        ),
        (
            "a background below a scenario",
            "Given a\nBackground:\nGiven b",
            4,
            "above the scenarios",
        ),
        (
            "a second background",
            "Rule: z\nBackground:\nBackground:\nGiven b",
            5,
            "second background",
        ),
        ("a table without a step", "| a |", 3, "no step above"),
        ("a block without a step", "```\na\n```\nGiven a", 3, "no step above"),
        (
            "a second block",
            "Given a:\n```\nb\n```\n```\nc\n```\nThen d",
            7,
            "already",
        ),
        ("a table under a block", "Given a:\n```\nb\n```\n| c |", 7, "already"),
        ("a block under a table", "Given a:\n| b |\n```\nc\n```", 5, "already"),
        (
            "a row without its last bar",
            "Given a:\n| b |\n| c",
            5,
            "doesn't end with |",
        ),
        (
            "a row that ends with an escaped bar",
            "Given a:\n| b \\|",
            4,
            "doesn't end with |",
        ),
        (
            "a row that ends with a backslash",
            "Given a:\n| b \\",
            4,
            "doesn't end with |",
        ),
        ("a row that is only a bar", "Given a:\n|", 4, "doesn't end with |"),
        (
            "a row with too many cells",
            "Given a:\n| b |\n| c | d |",
            5,
            "too many cells",
        ),
        (
            "a block that doesn't end",
            "Given a:\n```\nThn b\nGivn c",
            4,
            "doesn't end",
        ),
        (
            "text behind the end of a block",
            "Given a:\n```\nb\n```c\nThen d",
            6,
            "behind the mark",
        ),
    ] {
        let m = mistakes(&format!("Feature: x\nScenario: y\n{text}"));
        assert_eq!(lines(&m), [line], "{what}: {m:?}");
        assert!(m[0].why.contains(why), "{what}: {m:?}");
    }
    let m = mistakes("Scenario: y\nGiven a\nThn b");
    assert_eq!(lines(&m), [1], "a scenario without a feature: {m:?}");
    let m = mistakes("lamps\nFeature: x");
    assert_eq!(lines(&m), [1], "text above the feature: {m:?}");
}

// As Cucumber reads its own file tags.feature, which has outlines and can't be read whole.
#[test]
fn tags_beside_each_other_and_a_comment() {
    let tags = |line: &str| {
        feature(&format!("Feature: x\n{line}\nScenario: y")).outside.scenarios[0]
            .tags
            .clone()
    };
    assert_eq!(tags("@a@b"), ["a", "b"]);
    assert_eq!(tags("@a#2 #a comment"), ["a#2"]);
}

// The tags of a rule end with it.
#[test]
fn the_next_rule_has_tags_of_its_own() {
    let f = feature("Feature: x\n@a\nRule: y\nScenario: y\nRule: z\nScenario: z");
    assert!(f.rules[1].scenarios[0].tags.is_empty());
}

// As the scenario "An outline and another language", for each other word that Gherkin has in English, and a media type.
#[test]
fn other_words_are_refused_by_name() {
    for (text, line, part) in [
        ("Feature: x\nScenario Template: y", 2, "outline"),
        ("Feature: x\nScenarios:", 2, "examples"),
        ("Feature: x\nExample: y", 2, "Example"),
        ("Ability: x", 1, "Feature"),
        ("Business Need: x", 1, "Feature"),
        ("#language:de\nFeature: x", 1, "language"),
        ("Feature: x\nScenario: y\nGiven a:\n```json\n{}\n```", 4, "media type"),
    ] {
        let m = mistakes(text);
        assert_eq!(m[0].line, line, "{text}");
        assert!(m[0].why.contains(part), "{m:?}");
    }
}

// Without a colon, the same words are free text.
#[test]
fn a_word_alone_is_free_text() {
    feature("Feature: x\n  Examples\n  Ability to read");
}
