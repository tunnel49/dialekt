//! The scenarios of dialekt/spec/gherkin/gherkin.feature, but for those about Cucumber's own files.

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

fn steps(all: &[Step]) -> Vec<(usize, &str)> {
    all.iter().map(|s| (s.line, s.text.as_str())).collect()
}

/// The steps of a feature's only scenario, whose first line is line 3.
fn only(text: &str) -> Vec<Step> {
    feature(&format!("Feature: x\nScenario: y\n{text}"))
        .outside
        .scenarios
        .remove(0)
        .steps
}

// Scenario: A feature with a background and a rule
#[test]
fn a_feature_with_a_background_and_a_rule() {
    let f = feature(
        "Feature: lamps
  Lamps give light.

  Background:
    Given a room

  Scenario: a dark room
    # nobody is home
    Then the room is dark

  Rule: a lamp gives light

    Background:
      Given a lamp

    Scenario: a lit room
      When the lamp is switched on
      Then the room is lit
",
    );
    assert_eq!((f.line, f.first), (1, Some(4)));
    assert_eq!(steps(f.outside.background.as_ref().unwrap()), [(5, "a room")]);
    let [dark] = &f.outside.scenarios[..] else {
        panic!("{f:?}")
    };
    assert_eq!((dark.line, dark.name.as_str()), (7, "a dark room"));
    assert_eq!(steps(&dark.steps), [(9, "the room is dark")]);
    let [rule] = &f.rules[..] else { panic!("{f:?}") };
    assert_eq!(steps(rule.background.as_ref().unwrap()), [(14, "a lamp")]);
    let [lit] = &rule.scenarios[..] else { panic!("{f:?}") };
    assert_eq!((lit.line, lit.name.as_str()), (16, "a lit room"));
    assert_eq!(
        steps(&lit.steps),
        [(17, "the lamp is switched on"), (18, "the room is lit")]
    );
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

// The keyword above is one of the same scenario.
#[test]
fn and_doesnt_go_on_from_another_scenario() {
    let f = feature("Feature: x\nScenario: y\nThen a\nScenario: z\nAnd b");
    assert_eq!(f.outside.scenarios[1].steps[0].keyword, Keyword::Given);
}

// Scenario: A block keeps its own spaces
#[test]
fn a_block_keeps_its_own_spaces() {
    let f = feature(
        "Feature: signs
  Scenario: a sign
    Given a sign that says:
      \"\"\"
      Open
        from nine

      # to five
      \"\"\"
",
    );
    let block = f.outside.scenarios[0].steps[0].block.as_deref();
    assert_eq!(block, Some("Open\n  from nine\n\n# to five"));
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

// Scenario: Two misspelled keywords and a short row
#[test]
fn two_misspelled_keywords_and_a_short_row() {
    let m = mistakes(
        "Feature: lamps
  Scenario: a lamp
    Givn a lamp
    When the lamp gets these times:
      | from  | to    |
      | 18:00 |
    Thn the lamp is lit
",
    );
    assert_eq!(lines(&m), [3, 6, 7]);
    assert!(m[1].why.contains("too few cells"), "{m:?}");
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

// Scenario: A text without a feature
#[test]
fn a_text_without_a_feature() {
    for text in ["", "# nothing here", "\n\n"] {
        assert_eq!(lines(&mistakes(text)), [1], "{text:?}");
    }
}

// Scenario: Tags on a feature, a rule and a scenario
#[test]
fn tags_on_a_feature_a_rule_and_a_scenario() {
    let f = feature(
        "@home
Feature: lamps
  @current @slow
  # the first one
  @indoors
  Scenario: a dark lamp
    Then the lamp is dark

  @new
  Rule: a lamp gives light

    Scenario: a lit lamp
      Then the lamp is lit

    @slow
    Scenario: a lamp that is lit for a year
      Then the lamp is lit
",
    );
    assert_eq!((f.line, f.first), (2, Some(6)));
    assert_eq!(f.outside.scenarios[0].tags, ["home", "current", "slow", "indoors"]);
    assert_eq!(f.rules[0].scenarios[0].tags, ["home", "new"]);
    assert_eq!(f.rules[0].scenarios[1].tags, ["home", "new", "slow"]);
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

// Scenario: Tags that can't be read
#[test]
fn tags_that_cant_be_read() {
    for (what, text, line) in [
        ("a space", "@a tag\nScenario: y", 2),
        ("no word", "@\nScenario: y", 2),
        ("a background", "@a\nBackground:\nGiven b\nScenario: y", 2),
        ("a step", "Scenario: y\n@a\nGiven b", 3),
        ("free text", "@a\ntext\nScenario: y", 2),
        ("nothing", "Scenario: y\n@a", 3),
    ] {
        assert_eq!(lines(&mistakes(&format!("Feature: x\n{text}"))), [line], "{what}");
    }
}

// Scenario: An outline and another language
#[test]
fn an_outline_and_another_language() {
    let m = mistakes(
        "# language: no
Feature: lamps
  @slow
  Scenario Outline: some lamps
    * a lamp of <watts> watts
    Examples:
      | watts |
",
    );
    assert_eq!(lines(&m), [1, 4, 5, 6]);
    for (mistake, part) in m.iter().zip(["language", "outline", "*", "examples"]) {
        assert!(mistake.why.contains(part), "{mistake:?}");
    }
}

// The same, for each other word that Gherkin has in English, and a media type.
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

// Scenario: English is named
#[test]
fn english_is_named() {
    let read = feature("# language: en\nFeature: x\nScenario: y\nGiven a");
    assert_eq!((read.line, read.first), (2, Some(3)));
    assert_eq!(steps(&read.outside.scenarios[0].steps), [(4, "a")]);
}
