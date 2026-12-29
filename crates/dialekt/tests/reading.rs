//! Small ways to go wrong when a specification is read, beside those in dialekt's own specification.

use dialekt::{Cause, Data, Mistake, Module, Vocabulary, check, run};

mod short;

fn lamps() -> Vocabulary {
    let page = short::page(
        &["lamp: label <str>, texts <seq>, twin <lamp>"],
        &["<lamp> gets <value>", "<lamp> gets: <value>", "<lamp> gets <int> sides"],
        &["<lamp> [is | isn't] lit"],
    );
    Vocabulary {
        name: "lamps".to_string(),
        ..Vocabulary::new(&page)
    }
}

fn mistakes(text: &str) -> Vec<Mistake> {
    let there = [Data.vocabularies(), vec![lamps()]].concat();
    check(&there, text).err().unwrap_or_default()
}

fn told(text: &str) -> Vec<(usize, Cause)> {
    mistakes(text).iter().map(|m| (m.line, m.cause)).collect()
}

/// The mistakes in these steps, which begin on line 6.
fn steps(steps: &str) -> Vec<(usize, Cause)> {
    told(&format!(
        "Feature: x\nUses:\n  data v0\n  lamps v0\n\nScenario: y\n{steps}"
    ))
    .into_iter()
    .map(|(line, cause)| (line - 6, cause))
    .collect()
}

#[test]
fn words_that_yaml_would_read_as_nothing() {
    for word in ["#", "#5", "---", "-", "~", "!x", "&a", "[1]", "{a}"] {
        let told = steps(&format!("Given a lamp -> $A\nWhen $A gets {word}\nThen $A is lit"));
        assert_eq!(told, [(2, Cause::UnknownWord)], "{word}");
    }
    for value in ["null", "true", "-4", "4.5", "\"#\"", "\"a \\\" b, c: d\"", "$A"] {
        let told = steps(&format!("Given a lamp -> $A\nWhen $A gets {value}\nThen $A is lit"));
        let expected: &[_] = if value == "$A" { &[(2, Cause::WrongKind)] } else { &[] };
        assert_eq!(told, expected, "{value}");
    }
}

#[test]
fn what_json_cant_hold() {
    let block = |yaml: &str| {
        steps(&format!(
            "Given a lamp with {{texts: []}} -> $A\nWhen $A gets:\n```\n{yaml}\n```\nThen $A is lit"
        ))
    };
    assert_eq!(block("- {a: [1, null]}"), []);
    for yaml in ["- !x 1", "- .nan", "- {a: .inf}", "- {1: a}", "- {a: {b: !x c}}"] {
        assert_eq!(block(yaml), [(2, Cause::UnreadableBlock)], "{yaml}");
    }
}

/// The word and the reason of the only mistake in this step.
fn why(step: &str) -> (String, String) {
    let text = format!(
        "Feature: x\nUses:\n  data v0\n  lamps v0\n\nScenario: y\nGiven a lamp -> $A\nWhen {step}\nThen $A is lit"
    );
    let mut mistakes = mistakes(&text);
    assert_eq!(mistakes.len(), 1, "{step}: {mistakes:?}");
    let mistake = mistakes.remove(0);
    (mistake.word, mistake.why)
}

#[test]
fn a_mistake_names_its_word_and_says_what_could_stand_there() {
    let told = |word: &str, why: &str| (word.to_string(), why.to_string());
    assert_eq!(why("$A is litt"), told("litt", "after \"$A is\" expected empty or lit"));
    assert_eq!(
        why("$A isn't"),
        told("the end", "after \"$A isn't\" expected empty or lit")
    );
    let anything = "after \"$A\" expected doesn't or equal or equals or gets or is or isn't";
    assert_eq!(why("$A was lit"), told("was", &anything.replace(" or equal or", " or")));
    assert_eq!(why("a lamp with {label: 40}").0, "40");
    assert_eq!(why("a lamp with {label: null}").0, "null");
    assert_eq!(why("a lamp with {label: true}").0, "true");
    assert_eq!(why("a lamp with {colour: red}"), told("colour", "a lamp has no colour"));
    assert_eq!(why("a lamp with label \"a\"").0, "label");
    assert_eq!(
        why("$A gets 4.5 sides"),
        told("4.5", "this is a float, and a int belongs here")
    );
}

#[test]
fn a_mistake_is_shown_on_one_line() {
    let mistake = mistakes("Feature: x\nUses:\n  data v9").remove(0);
    let shown = "line 3: data v9: unknown vocabulary: there is no vocabulary data v9";
    assert_eq!(mistake.to_string(), shown);
}

#[test]
fn a_block_belongs_to_the_end_of_its_step() {
    let block = "\n```\ntexts: [1]\n```\nThen 1 equals 1";
    for step in ["Given a lamp:", "Given a lamp: -> $A"] {
        assert_eq!(steps(&format!("{step}{block}")), [], "{step}");
    }
    for step in [
        "Given a lamp with texts:",
        "Given a lamp with {label: a}:",
        "Given a lamp with {label: a}: -> $A",
    ] {
        assert_eq!(steps(&format!("{step}{block}")), [(1, Cause::UnknownWord)], "{step}");
    }
    // A step without a colon has no block, and the colon stands before the arrow.
    for step in ["Given a lamp -> $A", "Given a lamp -> $A:"] {
        let told = steps(&format!("{step}{block}"));
        assert_eq!(told, [(1, Cause::UnreadableBlock)], "{step}");
    }
}

#[test]
fn a_rule_has_the_background_of_its_feature_too() {
    let lit = "Scenario: y\nThen $A is lit";
    let text = |lit: &str| format!("Feature: x\nUses:\n  lamps v0\nBackground:\nGiven a lamp -> $A\n{lit}");
    assert_eq!(told(&text(lit)), []);
    assert_eq!(told(&text(&format!("Rule: r\n{lit}"))), []);
    assert_eq!(
        told(&text(&format!(
            "Rule: r\nBackground:\nGiven a lamp with {{twin: $A}} -> $B\n{lit}"
        ))),
        []
    );
}

#[test]
fn a_name_is_letters_and_digits() {
    assert_eq!(steps("Given a lamp -> $A1\nThen $A1 is lit"), []);
    assert_eq!(steps("Given a lamp -> $Ö\nThen $Ö is lit"), []);
    for name in ["$", "$a-b", "$a_b", "$$a"] {
        assert_eq!(
            steps(&format!("Given a lamp {name}\nThen 1 equals 1")),
            [(1, Cause::UnknownWord)],
            "{name}"
        );
    }
}

#[test]
fn a_property_that_is_a_thing() {
    assert_eq!(
        steps("Given a lamp -> $A\nAnd a lamp with {twin: $A} -> $B\nThen $B.twin is lit"),
        []
    );
    assert_eq!(
        steps("Given a lamp -> $A\nThen $A.label is lit"),
        [(2, Cause::WrongKind)]
    );
    assert_eq!(
        steps("Given a lamp -> $A\nThen $A.twin equals 1"),
        [(2, Cause::WrongKind)]
    );
}

#[test]
fn a_comment_in_a_cell() {
    let cell = |cell: &str| {
        steps(&format!(
            "Given a lamp -> $A\nWhen $A gets:\n| a |\n| {cell} |\nThen $A is lit"
        ))
    };
    for comment in ["b # c", "# c", "$A isn't lit # it's off", "\"b\" # c", "[1] # c"] {
        assert_eq!(cell(comment), [(2, Cause::UnreadableBlock)], "{comment}");
    }
    assert_eq!(cell("b\\nc: 1"), [(2, Cause::UnreadableBlock)]);
    for value in ["b#c", "\"b # c\"", "'# c'", "[\"b # c\"]", ""] {
        assert_eq!(cell(value), [], "{value}");
    }
}

#[test]
fn a_line_of_dashes_stands_only_under_the_names() {
    let table = |rows: &str| steps(&format!("Then \"a\" equals:\n{rows}"));
    // A list isn't a text, which is how these can tell a table that was read from one that wasn't.
    assert_eq!(table("| a |\n| --- |\n| b |"), [(1, Cause::WrongKind)]);
    assert_eq!(table("| a | a |\n| 1 | 2 |"), [(1, Cause::UnreadableBlock)]);
    let run = |rows: &str| {
        let text = format!("Feature: x\nUses:\n  data v0\n\nScenario: y\nGiven 1 equals 1\nThen $t equals:\n{rows}");
        run(&[&Data], &text)
    };
    assert_eq!(run("| a |\n| b |").unwrap_err()[0].cause, Cause::UnknownName);
}

#[test]
fn versions() {
    let version = |v: &str| {
        told(&format!(
            "Feature: x\nUses:\n  data {v}\n\nScenario: y\nThen 1 equals 1"
        ))
    };
    assert_eq!(version("v0"), []);
    for unknown in ["v1", "v1alpha1", "v2beta10"] {
        assert_eq!(version(unknown), [(3, Cause::UnknownVocabulary)], "{unknown}");
    }
    for wrong in [
        "0",
        "v",
        "v1.0",
        "v1alpha",
        "valpha1",
        "v1gamma1",
        "v0 as",
        "v0 as 1x",
        "v0 like x",
        "v0 as x y",
    ] {
        assert_eq!(version(wrong), [(3, Cause::StrayLine)], "{wrong}");
    }
}

#[test]
fn names_of_vocabularies() {
    let name = |name: &str| {
        told(&format!(
            "Feature: x\nUses:\n  {name} v0\n\nScenario: y\nThen 1 equals 1"
        ))
    };
    for unknown in ["my-lamps", "my_lamps", "l4mps"] {
        assert_eq!(name(unknown), [(3, Cause::UnknownVocabulary)], "{unknown}");
    }
    for wrong in ["4lamps", "-", "my.lamps", "_lamps"] {
        assert_eq!(name(wrong), [(3, Cause::StrayLine)], "{wrong}");
    }
}

// ---- OpenSpec

const SPEC: &str =
    "# x\n\n## Purpose\nOf x.\n\nUses:\n  data v0\n\n## Requirements\n\n### Requirement: r\nIt SHALL.\n\n";

fn spec(rest: &str) -> Vec<(usize, Cause)> {
    let above = SPEC.lines().count();
    told(&format!("{SPEC}{rest}"))
        .into_iter()
        .map(|(line, cause)| (line - above, cause))
        .collect()
}

const SCENARIO: &str = "#### Scenario: s\n- **THEN** 1 equals 1\n";

#[test]
fn what_stands_outside_the_scenarios_is_free_text() {
    for text in [
        "```\nScenario: in an example\n  Givn a\n```\n",
        "Scenario: no heading in OpenSpec\n",
        "- **Scenario**: no step either\n",
        "| a | b |\n@x\n",
        "Example: this\n",
    ] {
        assert_eq!(spec(&format!("{text}\n{SCENARIO}")), [], "{text}");
    }
}

#[test]
fn what_is_refused_in_an_openspec_specification() {
    for (text, line) in [
        ("- **WHEN** 1 equals 1\n", 1),
        ("Uses:\n  lamps v0\n", 1),
        ("### Another heading\n", 1),
        (" #### Scenario: indented\n", 1),
        ("#### scenario: small\n", 1),
        ("##### Deeper\n", 1),
    ] {
        assert_eq!(
            spec(&format!("{text}\n{SCENARIO}")),
            [(line, Cause::StrayLine)],
            "{text}"
        );
    }
    for (text, line) in [
        ("  - **AND** 1 equals 1\n", 3),
        ("- **And** 1 equals 1\n", 3),
        ("- **NOTE** 1 equals 1\n", 3),
        ("and more text\n", 3),
        ("```\n1\n", 3),
    ] {
        assert_eq!(spec(&format!("{SCENARIO}{text}")), [(line, Cause::StrayLine)], "{text}");
    }
    assert_eq!(
        spec("```\nScenario: a block that doesn't end\n"),
        [(1, Cause::StrayLine)]
    );
    assert_eq!(told(SPEC), [(1, Cause::MissingCheck)]);
}

#[test]
fn a_comment_above_a_feature_doesnt_make_it_openspec() {
    assert_eq!(
        told("# language: en\n# About x.\nFeature: x\nUses:\n  data v0\n\nScenario: y\nThen 1 equals 1"),
        []
    );
}

#[test]
fn quotes_and_brackets_inside_a_map() {
    let given = |map: &str| steps(&format!("Given a lamp with {map} -> $A\nThen $A is lit"));
    for map in [
        "{label: \"a } b\", texts: [{at: 18:00}]}",
        "{label: the lamp's}",
        "{label: 'it''s } -> $B'}",
        "{label: \"$5\"}",
        "{}",
    ] {
        assert_eq!(given(map), [], "{map}");
    }
    for map in ["{label: a", "{label: [}", "{texts: [$A]}", "{label: a $A}"] {
        assert_ne!(given(map), [], "{map}");
    }
}

#[test]
fn a_mistake_doesnt_make_the_result_unknown() {
    let after = |step: &str| steps(&format!("Given 1 equals 1\n{step}\nThen $result is lit"));
    assert_eq!(after("And 2 equals 2"), [(3, Cause::UnknownName)]);
    assert_eq!(after("And a lamp with {colour: red}"), [(2, Cause::UnknownWord)]);
}

#[test]
fn a_path_that_ends_too_early_or_has_another_sign() {
    for path in [
        "$A.label.",
        "$A.",
        "$A.2",
        "$A.texts[",
        "$A.texts[01]",
        "$A.texts[-1]",
        "$A.texts[*]",
    ] {
        let told = steps(&format!("Given a lamp -> $A\nThen {path} equals 1"));
        assert_eq!(told, [(2, Cause::UnknownWord)], "{path}");
    }
}
