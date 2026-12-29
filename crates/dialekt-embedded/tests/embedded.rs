//! The scenarios of dialekt/spec/embedded/embedded.feature, and what else can go wrong between dialekt and its caller.

use dialekt_embedded::Dialekt;
use serde_json::{Value as Json, json};

const LAMPS: &str = "\
language: lamps
version: v0
about: Lamps that can be switched on.
values:
  - name: is
    means: Whether it is so.
    choice: {is: true, isn't: false}
kinds:
  - name: lamp
    means: Something that shines when it is switched on.
    fields: {watts: number, label: str}
    calls: add_lamp(watts, label)
    reads: read_lamp(lamp, field)
actions:
  - sentence: <lamp> is switched on
    means: It is lit from then on.
    calls: switch_on(lamp)
checks:
  - sentence: <lamp> <is> lit
    means: It has been switched on.
    calls: check_lit(lamp, is)
";

const LIT: &str = "\
Feature: lamps
  Uses:
    /words/lamps.yaml

  Scenario: a lit lamp
    Given a lamp -> $A
    When $A is switched on
    Then $A is lit
";

/// Answers a question as a program with lamps does. A lamp is lit, and has the watts 40.
fn lamps(question: &Json) -> Json {
    if question.get("read").is_some() {
        return json!({ "text": LAMPS });
    }
    let ask = &question["ask"];
    match (ask["method"].as_str().unwrap(), ask["body"]["call"].as_str()) {
        ("GET", _) => json!({ "lamps v0": ["add_lamp", "read_lamp", "switch_on", "check_lit"] }),
        ("DELETE", _) | (_, Some("switch_on")) => json!({ "done": true }),
        (_, None) => json!({ "scenario": "1" }),
        (_, Some("add_lamp")) => json!({ "thing": "0" }),
        (_, Some("read_lamp")) => json!({ "value": 40 }),
        (_, Some("check_lit")) => json!({ "so": true }),
        other => panic!("{other:?}"),
    }
}

/// What a question is for, in a word.
fn what(question: &Json) -> String {
    let ask = &question["ask"];
    let call = ask["body"]["call"].as_str().map(str::to_string);
    let path = question["read"].as_str().map(str::to_string);
    path.or(call)
        .unwrap_or_else(|| format!("{} {}", ask["method"].as_str().unwrap(), ask["path"].as_str().unwrap()))
}

/// Runs the scenario on this line, and gives what each question was for and the result.
fn run(feature: &str, line: usize, answer: impl Fn(&Json) -> Json) -> (Vec<String>, Json) {
    let (mut dialekt, mut questions) = (Dialekt::default(), Vec::new());
    let mut told = dialekt.tell(&json!({ "run": feature, "scenario": line }));
    while let Some(run) = told.get("run").cloned() {
        questions.push(what(&told));
        told = dialekt.tell(&json!({ "continue": run, "answer": answer(&told) }));
    }
    (questions, told)
}

/// The same, with another answer to one of the questions.
fn with(to: &str, other: Json) -> (Vec<String>, Json) {
    run(LIT, 5, |q| if what(q) == to { other.clone() } else { lamps(q) })
}

#[test]
fn the_specifications_of_this_and_the_go_package_can_be_read() {
    // No test runs them, so nobody else would tell.
    for (feature, scenarios) in [
        (include_str!("../../../dialekt/spec/embedded/embedded.feature"), 6),
        (include_str!("../../../dialekt/spec/go/go.feature"), 10),
    ] {
        let told = Dialekt::default().tell(&json!({ "scenarios": feature }));
        assert_eq!(told["scenarios"].as_array().map(Vec::len), Some(scenarios), "{told}");
    }
}

// Scenario: A feature with a rule and tags
#[test]
fn a_feature_with_a_rule_and_tags() {
    let feature = "\
Feature: lamps
  Scenario: a dark lamp
    Given a lamp

  @task_7
  Rule: light
    Scenario: a lit lamp
      Given a lamp
";
    assert_eq!(
        Dialekt::default().tell(&json!({ "scenarios": feature })),
        json!({ "scenarios": [
            { "name": "a dark lamp", "line": 2, "tags": [] },
            { "name": "a lit lamp", "line": 7, "tags": ["task_7"] },
        ] })
    );
}

// Scenario: A feature that can't be read
#[test]
fn a_feature_that_cant_be_read() {
    let feature = "Feature: lamps\n  Scenario: a lamp\n    Given a lamp\n    nonsense\n";
    let told = Dialekt::default().tell(&json!({ "scenarios": feature }));
    let mistakes = told["mistakes"].as_array().unwrap();
    assert_eq!(mistakes.len(), 1, "{told}");
    assert_eq!(mistakes[0]["line"], 4);
    assert!(
        mistakes[0]["why"]
            .as_str()
            .unwrap()
            .starts_with("nonsense: stray line: ")
    );
    assert_eq!(told.get("scenarios"), None);
    assert_eq!(run(feature, 2, lamps), (vec![], told));
}

// Scenario: A scenario from its first question to its end
#[test]
fn a_scenario_from_its_first_question_to_its_end() {
    let (questions, result) = run(LIT, 5, lamps);
    assert_eq!(
        questions,
        [
            "/words/lamps.yaml",
            "GET /",
            "POST /scenario",
            "add_lamp",
            "switch_on",
            "check_lit",
            "DELETE /scenario/1"
        ]
    );
    assert_eq!(result, json!({ "passed": true }));
}

// Scenario: An answer that isn't so
#[test]
fn an_answer_that_isnt_so() {
    let (questions, result) = with("check_lit", json!({ "so": false }));
    assert_eq!(
        result,
        json!({ "stopped": { "line": 8, "why": "$A is lit: isn't so" } })
    );
    assert_eq!(questions.last().unwrap(), "DELETE /scenario/1");
}

// Scenario: The code fails
#[test]
fn the_code_fails() {
    let (questions, result) = with("switch_on", json!({ "error": "no power" }));
    let why = "$A is switched on: couldn't be done: no power";
    assert_eq!(result, json!({ "stopped": { "line": 7, "why": why } }));
    assert!(!questions.contains(&"check_lit".to_string()));
}

// Scenario: A file that isn't there
#[test]
fn a_file_that_isnt_there() {
    let (questions, result) = with("/words/lamps.yaml", json!({ "error": "no such file" }));
    let why = "/words/lamps.yaml: unknown vocabulary: no such file";
    assert_eq!(result, json!({ "mistakes": [{ "line": 3, "why": why }] }));
    assert_eq!(questions, ["/words/lamps.yaml"]);
}

#[test]
fn a_step_with_several_questions_asks_each_once() {
    let feature = "\
Feature: lamps
  Uses:
    /words/lamps.yaml

  Scenario: watts
    Given a lamp -> $A
    And a lamp with {watts: $A.watts, label: $A.label} -> $B
    Then $B is lit
";
    let answer = |q: &Json| match q["ask"]["body"]["args"][1]["value"].as_str() {
        Some("label") => json!({ "value": "Desk" }),
        _ => lamps(q),
    };
    let (questions, result) = run(feature, 5, |q| {
        if q["ask"]["body"]["call"] == "add_lamp" && q["ask"]["body"]["args"][0]["value"] != Json::Null {
            assert_eq!(
                q["ask"]["body"]["args"],
                json!([{ "value": 40.0 }, { "value": "Desk" }])
            );
        }
        answer(q)
    });
    assert_eq!(result, json!({ "passed": true }));
    let steps = ["add_lamp", "read_lamp", "read_lamp", "add_lamp", "check_lit"];
    assert_eq!(questions[3..8], steps);
    assert_eq!(questions.len(), 9);
}

#[test]
fn dialekts_own_language_is_asked_for_nowhere_but_in_its_file() {
    let feature = "Feature: x\n  Uses:\n    /data.yaml\n    /words/lamps.yaml\n\n  Scenario: y\n    Then 1 equals 1\n";
    let data = include_str!("../../../dialekt/dsl/data.yaml");
    let (questions, result) = run(feature, 6, |q| match q["read"].as_str() {
        Some("/data.yaml") => json!({ "text": data }),
        _ => lamps(q),
    });
    assert_eq!(result, json!({ "passed": true }));
    let asked = [
        "/data.yaml",
        "/words/lamps.yaml",
        "GET /",
        "POST /scenario",
        "DELETE /scenario/1",
    ];
    assert_eq!(questions, asked);
}

#[test]
fn a_function_that_the_code_doesnt_have() {
    let (questions, result) = with("GET /", json!({ "lamps v0": ["add_lamp", "read_lamp", "check_lit"] }));
    assert_eq!(result["stopped"]["line"], 5);
    let why = result["stopped"]["why"].as_str().unwrap();
    assert!(why.ends_with("lamps v0: only in the page: switch_on"), "{why}");
    assert_eq!(questions, ["/words/lamps.yaml", "GET /"]);
}

#[test]
fn errors_at_the_beginning_and_the_end_stop_the_scenario() {
    for (to, line) in [("GET /", 5), ("POST /scenario", 6), ("DELETE /scenario/1", 5)] {
        let (_, result) = with(to, json!({ "error": "no power" }));
        assert_eq!(result["stopped"]["line"], line, "{to}: {result}");
        assert!(
            result["stopped"]["why"].as_str().unwrap().ends_with("no power"),
            "{result}"
        );
    }
}

#[test]
fn an_answer_that_is_none_stops_the_scenario() {
    for answer in [
        json!(null),
        json!({}),
        json!([]),
        json!({ "error": "" }),
        json!({ "so": 1 }),
    ] {
        let (_, result) = with("check_lit", answer);
        assert_eq!(result["stopped"]["line"], 8, "{result}");
        let (_, result) = with("/words/lamps.yaml", json!({ "text": 1 }));
        assert_eq!(result["mistakes"][0]["line"], 3, "{result}");
    }
}

#[test]
fn two_scenarios_on_their_way_at_once() {
    let mut dialekt = Dialekt::default();
    let begin = json!({ "run": LIT, "scenario": 5 });
    let mut both = [dialekt.tell(&begin), dialekt.tell(&begin)];
    assert_ne!(both[0]["run"], both[1]["run"]);
    while both[0].get("run").is_some() {
        both = both.map(|told| dialekt.tell(&json!({ "continue": told["run"], "answer": lamps(&told) })));
    }
    assert_eq!(both, [json!({ "passed": true }), json!({ "passed": true })]);
}

#[test]
fn what_dialekt_cant_do_is_an_error() {
    let mut dialekt = Dialekt::default();
    let mut error = |told: Json| dialekt.tell(&told)["error"].as_str().unwrap_or_default().to_string();
    assert_eq!(
        error(json!({ "run": LIT, "scenario": 6 })),
        "there is no scenario on line 6"
    );
    assert_eq!(
        error(json!({ "continue": 1, "answer": {} })),
        "run 1 waits for no answer"
    );
    for told in [json!({}), json!(1), json!({ "run": LIT }), json!({ "continue": 1 })] {
        assert_eq!(
            error(told.clone()),
            format!("dialekt can't do anything with this: {told}")
        );
    }
}

#[test]
fn a_feature_without_a_scenario_isnt_an_empty_list() {
    let told = Dialekt::default().tell(&json!({ "scenarios": "Feature: lamps\n" }));
    assert_eq!(told["mistakes"][0]["line"], 1, "{told}");
}
