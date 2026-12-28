//! What dialekt can't notice about itself: one that ignores a failing check would pass its own specification. So these
//! tests aren't written in it.

use std::cell::RefCell;
use std::rc::Rc;

use dialekt::{Cause, Data, Module, Outcome, Part, Scene, Stop, Vocabulary, With, check, run};
use yaml_serde::Value;

/// Answers every question as it is told to, and writes down what it was asked.
#[derive(Clone)]
struct Told {
    name: &'static str,
    text: &'static str,
    so: Result<bool, String>,
    done: Result<Option<Part>, String>,
    found: Result<Vec<String>, String>,
    read: Result<Part, String>,
    end: Result<(), String>,
    asked: Rc<RefCell<Vec<String>>>,
}

const LAMPS: &str = "\
Kinds
  lamp: watts <number>, height <float>, label <str>, room <room>
  room:
Actions
  <lamp> is switched on
  <lamp> gets <number> watts
  <lamp> is measured -> <float>
  <lamp> is put in <new room>
Checks
  <lamp> [is | isn't] lit
  <lamp> [has | doesn't have] <new room>
  <lamp> [burns | doesn't burn] <number> hours
  <value> [fits | doesn't fit] <lamp>
";

fn told() -> Told {
    Told {
        name: "lamps",
        text: LAMPS,
        so: Ok(true),
        done: Ok(None),
        found: Ok(vec!["1".to_string()]),
        read: Ok(Part::Value(40.into())),
        end: Ok(()),
        asked: Rc::default(),
    }
}

fn lost<T>() -> Result<T, String> {
    Err("the lamp is lost".to_string())
}

impl Module for Told {
    fn vocabularies(&self) -> Vec<Vocabulary> {
        vec![Vocabulary::new(self.name, "v0", self.text)]
    }

    fn begin(&self) -> Result<Box<dyn Scene>, String> {
        self.asked.borrow_mut().push("begin".to_string());
        Ok(Box::new(self.clone()))
    }
}

impl Told {
    fn writes(&self, what: &str, args: &[Part]) {
        self.asked.borrow_mut().push(format!("{what} {args:?}"));
    }

    fn asked(&self) -> Vec<String> {
        self.asked.borrow().clone()
    }
}

impl Scene for Told {
    fn introduce(&mut self, vocabulary: &str, kind: &str, _: &With) -> Result<String, String> {
        self.writes(&format!("{vocabulary}: new {kind}"), &[]);
        Ok("0".to_string())
    }

    fn act(&mut self, vocabulary: &str, pattern: &str, args: &[Part]) -> Result<Option<Part>, String> {
        self.writes(&format!("{vocabulary}: {pattern}"), args);
        self.done.clone()
    }

    fn check(&mut self, vocabulary: &str, pattern: &str, args: &[Part]) -> Result<bool, String> {
        self.writes(&format!("{vocabulary}: {pattern}"), args);
        self.so.clone()
    }

    fn find(&mut self, vocabulary: &str, pattern: &str, args: &[Part], _: &With) -> Result<Vec<String>, String> {
        self.writes(&format!("{vocabulary}: {pattern}"), args);
        self.found.clone()
    }

    fn read(&mut self, vocabulary: &str, kind: &str, property: &str, thing: &str) -> Result<Part, String> {
        self.writes(&format!("{vocabulary}: {kind} {property} of {thing}"), &[]);
        self.read.clone()
    }

    fn end(&mut self) -> Result<(), String> {
        self.asked.borrow_mut().push("end".to_string());
        self.end.clone()
    }
}

/// Runs scenarios that use lamps and data.
fn outcomes(module: &Told, scenarios: &str) -> Vec<Outcome> {
    let text = format!("Feature: x\n  Uses:\n    lamps v0\n    data v0\n\n{scenarios}");
    run(&[&Data, module], &text).unwrap_or_else(|mistakes| panic!("{mistakes:?}"))
}

/// Runs these steps after "Given a lamp -> $A", and gives where the scenario stopped and why.
fn stops(module: &Told, steps: &str) -> Option<(String, Stop)> {
    let mut outcomes = outcomes(module, &format!("Scenario: y\nGiven a lamp -> $A\n{steps}"));
    assert_eq!(outcomes.len(), 1);
    outcomes.remove(0).stopped.map(|s| (s.at, s.why))
}

fn not_so(at: &str) -> Option<(String, Stop)> {
    Some((at.to_string(), Stop::NotSo(Vec::new())))
}

fn unanswered(at: &str) -> Option<(String, Stop)> {
    Some((at.to_string(), Stop::Unanswered("the lamp is lost".to_string())))
}

fn undone(at: &str) -> Option<(String, Stop)> {
    Some((at.to_string(), Stop::Undone("the lamp is lost".to_string())))
}

#[test]
fn a_check_that_isnt_so_stops_its_scenario_in_both_wordings() {
    let (yes, no) = (
        told(),
        Told {
            so: Ok(false),
            found: Ok(Vec::new()),
            ..told()
        },
    );
    for (step, opposite) in [
        ("$A is lit", "$A isn't lit"),
        ("$A has a room", "$A doesn't have a room"),
    ] {
        assert_eq!(stops(&yes, &format!("Then {step}")), None);
        assert_eq!(stops(&no, &format!("Then {step}")), not_so(step));
        assert_eq!(stops(&yes, &format!("Then {opposite}")), not_so(opposite));
        assert_eq!(stops(&no, &format!("Then {opposite}")), None);
    }
}

#[test]
fn an_error_stops_the_scenario_in_both_wordings() {
    let module = Told {
        so: lost(),
        found: lost(),
        read: lost(),
        done: lost(),
        ..told()
    };
    for step in [
        "$A is lit",
        "$A isn't lit",
        "$A has a room",
        "$A doesn't have a room",
        "$A.watts equals 40",
        "$A.watts doesn't equal 40",
    ] {
        assert_eq!(stops(&module, &format!("Then {step}")), unanswered(step));
    }
    assert_eq!(
        stops(&module, "When $A is switched on\nThen $A is lit"),
        undone("$A is switched on")
    );
}

#[test]
fn no_step_runs_after_the_first_failure() {
    let module = Told {
        so: Ok(false),
        ..told()
    };
    let all = outcomes(
        &module,
        "Scenario: one\nGiven a lamp -> $A\nThen $A is lit\nAnd $A has a room\n\nScenario: two\nGiven a lamp -> $A\nThen $A isn't lit",
    );
    assert_eq!(
        all.iter().map(|o| (o.steps, o.stopped.is_some())).collect::<Vec<_>>(),
        [(2, true), (2, false)]
    );
    let lit = "lamps v0: <lamp> [is | isn't] lit [Thing(\"0\")]";
    let scenario = ["begin", "lamps v0: new lamp []", lit, "end"];
    assert_eq!(module.asked(), [scenario, scenario].concat());
}

#[test]
fn a_failure_is_told_with_its_values() {
    let all = outcomes(&told(), "Scenario: y\nGiven a lamp -> $A\nThen $A.watts equals 41");
    assert_eq!(
        all[0].to_string(),
        "y: line 8: $A.watts equals 41: isn't so\n  $A.watts: 40"
    );
}

/// A module that leaves out every question.
struct Silent;

impl Module for Silent {
    fn vocabularies(&self) -> Vec<Vocabulary> {
        told().vocabularies()
    }

    fn begin(&self) -> Result<Box<dyn Scene>, String> {
        Ok(Box::new(Silent))
    }
}

impl Scene for Silent {}

struct Broken;

impl Module for Broken {
    fn vocabularies(&self) -> Vec<Vocabulary> {
        told().vocabularies()
    }

    fn begin(&self) -> Result<Box<dyn Scene>, String> {
        lost()
    }
}

/// A module whose lamps have a map in them, which is what every property gives.
fn with_spot() -> Told {
    let spot = "{lenses: [{size: 4}, {size: 5}], cover: null}";
    Told {
        text: "Kinds\n  lamp: spot <map>, twin <lamp>\nChecks\n  <lamp> [is | isn't] lit\n",
        read: Ok(Part::Value(yaml_serde::from_str(spot).unwrap())),
        ..told()
    }
}

#[test]
fn a_module_is_asked_once_for_a_property_and_not_for_what_is_in_it() {
    let module = with_spot();
    assert_eq!(stops(&module, "Then $A.spot.lenses[1].size equals 5"), None);
    assert_eq!(
        module.asked(),
        ["begin", "lamps v0: new lamp []", "lamps v0: lamp spot of 0 []", "end"]
    );
}

#[test]
fn a_module_is_asked_for_each_thing_on_the_way() {
    let module = Told {
        read: Ok(Part::Thing("7".to_string())),
        ..with_spot()
    };
    assert_eq!(stops(&module, "Then $A.twin.twin is lit"), None);
    let asked = module.asked();
    assert_eq!(
        asked[2..4],
        ["lamps v0: lamp twin of 0 []", "lamps v0: lamp twin of 7 []"]
    );
}

#[test]
fn a_failure_shows_the_value_of_each_path() {
    let step = "$A.spot.lenses[0].size equals $A.spot.lenses[1].size";
    let shown = [
        ("$A.spot.lenses[0].size".to_string(), 4.into()),
        ("$A.spot.lenses[1].size".to_string(), 5.into()),
    ];
    let expected = Some((step.to_string(), Stop::NotSo(shown.to_vec())));
    assert_eq!(stops(&with_spot(), &format!("Then {step}")), expected);
}

#[test]
fn a_null_is_a_value_only_at_the_end() {
    let module = with_spot();
    assert_eq!(stops(&module, "Then $A.spot.cover equals null"), None);
    for (path, why) in [
        ("$A.spot.cover.size", "$A.spot.cover has no size"),
        ("$A.spot.lenses[2]", "$A.spot.lenses has no [2]"),
        (
            "$A.spot.lenses[99999999999999999999999]",
            "$A.spot.lenses has no [99999999999999999999999]",
        ),
    ] {
        for step in [format!("{path} equals null"), format!("{path} doesn't equal null")] {
            let expected = Some((step.clone(), Stop::Unanswered(why.to_string())));
            assert_eq!(stops(&module, &format!("Then {step}")), expected);
        }
    }
}

#[test]
fn a_question_that_a_module_leaves_out_is_an_error() {
    let text = "Feature: x\n  Uses:\n    lamps v0\n\nScenario: y\nGiven a lamp -> $A\nThen $A is lit";
    let stopped = |module: &dyn Module| run(&[module], text).unwrap().remove(0).stopped.unwrap().why;
    assert_eq!(
        stopped(&Silent),
        Stop::Undone("nobody introduces a lamp for lamps v0".to_string())
    );
    assert_eq!(stopped(&Broken), Stop::Undone("the lamp is lost".to_string()));
    let mut silent = Silent;
    assert!(silent.act("", "", &[]).is_err());
    assert!(silent.check("", "", &[]).is_err());
    assert!(silent.find("", "", &[], &With::new()).is_err());
    assert!(silent.read("", "", "", "").is_err());
}

// ---- Types

#[test]
fn a_function_gets_the_type_that_its_pattern_names() {
    let module = told();
    let text = "When $A gets 40 watts\nThen $A burns 40.0 hours\nAnd 40 fits $A\nAnd $A.watts fits $A";
    assert_eq!(stops(&module, text), None);
    let asked = module.asked();
    let has = |line: &str| assert!(asked.iter().any(|a| a == line), "{line} isn't in {asked:#?}");
    has("lamps v0: <lamp> gets <number> watts [Thing(\"0\"), Value(Number(40.0))]");
    has("lamps v0: <lamp> [burns | doesn't burn] <number> hours [Thing(\"0\"), Value(Number(40.0))]");
    has("lamps v0: <value> [fits | doesn't fit] <lamp> [Value(Number(40)), Thing(\"0\")]");
}

#[test]
fn a_module_gives_what_its_vocabulary_promises() {
    let value = |v: Value| Ok(Part::Value(v));
    let thing = || Ok(Part::Thing("1".to_string()));
    let done = |read: Result<Part, String>| Told {
        done: read.map(Some),
        ..told()
    };
    let reads = |read: Result<Part, String>| Told { read, ..told() };
    let measured = "When $A is measured -> $m\nThen $m equals 40";
    let put = "When $A is put in a room -> $R\nThen $A is lit";
    let on = "When $A is switched on\nThen $A is lit";
    let watts = "Then $A.watts equals 40";
    let height = "Then $A.height equals 40";
    for (module, steps, fits) in [
        (done(value(40.0.into())), measured, true),
        // An int is taken as that float, since most languages write 40.0 as 40 in JSON.
        (done(value(40.into())), measured, true),
        (done(value("40".into())), measured, false),
        (done(value(Value::Null)), measured, false),
        (done(thing()), measured, false),
        (told(), measured, false),
        (done(thing()), put, true),
        (done(value(40.into())), put, false),
        (told(), put, false),
        (told(), on, true),
        (done(value(Value::Null)), on, false),
        (done(thing()), on, false),
        (reads(value(40.into())), watts, true),
        (reads(value(40.0.into())), watts, true),
        (reads(value("40".into())), "Then $A.watts doesn't equal 40", false),
        (reads(thing()), watts, false),
        (reads(value(40.into())), height, true),
        (reads(value(true.into())), "Then $A.height fits $A", false),
        (reads(value(f64::NAN.into())), height, false),
        (done(value(f64::INFINITY.into())), measured, false),
        (reads(value(1.into())), "Then $A.label fits $A", false),
    ] {
        let stopped = stops(&module, steps);
        let right = match &stopped {
            None => fits,
            Some((_, Stop::Undone(why) | Stop::Unanswered(why))) => !fits && why.contains("the module gave"),
            Some((_, Stop::NotSo(_))) => false,
        };
        assert!(right, "{steps}: {stopped:?}");
    }
    let module = Told {
        done: value(40.into()).map(Some),
        ..told()
    };
    stops(&module, "When $A is measured -> $m\nThen $m fits $A");
    assert!(
        module.asked().iter().any(|a| a.contains("[Value(Number(40.0)), Thing")),
        "{:?}",
        module.asked()
    );
}

#[test]
fn large_ints_are_compared_exactly() {
    let equals = |a: &str, b: &str| stops(&told(), &format!("Then {a} equals {b}")).is_none();
    assert!(equals("9007199254740993", "9007199254740993"));
    assert!(!equals("9007199254740993", "9007199254740992"));
    assert!(equals("40", "40.0"));
}

// ---- The end of a scenario

#[test]
fn a_module_is_told_when_a_scenario_ends() {
    let module = Told {
        end: Err("the wire is stuck".to_string()),
        ..told()
    };
    let stuck = Some((
        "the end of the scenario".to_string(),
        Stop::Undone("the wire is stuck".to_string()),
    ));
    assert_eq!(stops(&module, "Then $A is lit"), stuck);
    assert_eq!(stops(&module, "Then $A isn't lit"), not_so("$A isn't lit"));
    assert_eq!(module.asked().iter().filter(|a| *a == "end").count(), 2);
}

#[test]
fn a_module_that_isnt_on_the_list_isnt_told_anything() {
    let module = told();
    let text = "Feature: x\n  Uses:\n    data v0\n\nScenario: y\nThen 1 equals 1";
    assert!(run(&[&module, &Data], text).unwrap()[0].stopped.is_none());
    assert!(module.asked().is_empty());
}

// ---- Vocabularies

const KINDS: &str = "Kinds\n  lamp: watts <int>, label <str>\n  box: owner <person>\n  person:\n";

#[test]
fn a_vocabulary_that_can_be_read_in_two_ways_is_refused() {
    for entries in [
        // one clause in the same words
        "Checks\n  <box> is ready\n  <lamp> is ready",
        "Checks\n  <str> equals <str>\n  <int> equals <int>",
        "Checks\n  <box> has <int>\n  <box> has <lamp>",
        "Checks\n  <box> has <bool>\n  <box> has <value>",
        "Checks\n  <box> is ready\n  <box> is ready",
        "Checks\n  <box> [is | is] ready",
        "Checks\n  <box> [is ready | is <str>]\n  <box> is <str>",
        // a check and an action
        "Actions\n  <person> drops <lamp>\nChecks\n  <person> drops <lamp>",
        "Actions\n  <box> is weighed -> <int>\nChecks\n  <box> is weighed",
        // a longer pattern
        "Actions\n  <person> drops <new lamp>\n  <person> drops a lamp",
        "Actions\n  <person> drops <new lamp>\n  <person> drops a lamp: <map>",
        "Actions\n  <box> is weighed -> <int>\n  <box> is weighed -> <str>",
        // the introduction of a thing
        "Actions\n  a lamp",
        "Checks\n  <box> is seen\n  a box <int> is seen\n  a box",
        // a number or a text that is also a word
        "Checks\n  <box> has 2 sides\n  <box> has <int> sides",
        "Checks\n  <box> has 2.5 sides\n  <box> has <number> sides",
        "Checks\n  <box> is \"red\"\n  <box> is <str>",
        "Checks\n  <box> is true\n  <box> is <bool>",
        "Checks\n  <box> is null\n  <box> is <value>",
        // two blocks
        "Checks\n  <box> says: <str>\n  <box> says: <value>",
    ] {
        let why = Vocabulary::new("x", "v0", &format!("{KINDS}{entries}")).check();
        assert!(
            why.as_ref().is_err_and(|w| w.contains("two ways")),
            "{entries}: {why:?}"
        );
    }
}

#[test]
fn a_vocabulary_without_a_clash_is_fine() {
    for entries in [
        "Checks\n  <box> [has | doesn't have] <lamp>\n  <box> [has | doesn't have] <new lamp>",
        "Checks\n  <value> equals <value>\n  <value> equals: <seq>\n  <value> equals: <str>",
        "Checks\n  <box> likes the lamp <str>\n  <box> likes <lamp>",
        "Checks\n  <lamp> <str> rolls\n  <lamp> rolls <str>",
        "Checks\n  <lamp> says <str>\n  <lamp> says: <str>",
        "Checks\n  <box> has 2 sides\n  <box> has <str> sides",
        "Checks\n  <box> is #\n  <box> is <value>",
        "Checks\n  on <lamp>: <str>",
        "Checks\n  <box> is open\n  <box> is shut",
        "",
    ] {
        let why = Vocabulary::new("x", "v0", &format!("{KINDS}{entries}")).check();
        assert_eq!(why, Ok(()), "{entries}");
    }
    // Two kinds can have the same property, also of two types.
    assert_eq!(
        Vocabulary::new("x", "v0", "Kinds\n  lamp: size <int>\n  shelf unit: size <str>").check(),
        Ok(())
    );
}

#[test]
fn a_vocabulary_that_isnt_one_is_refused() {
    for (text, why) in [
        ("Kinds\n  lamp:\n  lamp: watts <int>", "twice"),
        ("Kinds\n  lamp: watts <int>, watts <str>", "twice"),
        ("Kinds\n  lamp: watts", "<type>"),
        ("Kinds\n  lamp: watts <int>,", "<type>"),
        ("Kinds\n  str:", "can't be the name"),
        ("Kinds\n  lamp/x:", "can't be the name"),
        ("Kinds\n  lamp: base <room>", "nobody brings"),
        ("Kinds\n  lamp:\nChecks\n  <lamp> is in <room>", "nobody brings"),
        ("Check\n  <str> is long", "isn't Kinds"),
        ("  <str> is long", "stands above"),
        ("Checks\n  <str> says: <str> twice", "colon"),
        ("Checks\n  <str> says:", "colon"),
        ("Checks\n  says: loudly", "colon"),
        ("Kinds\n  lamp:\nChecks\n  <str> has: <lamp>", "colon"),
        ("Actions\n  it is read: <new str>", "colon"),
        ("Checks\n  on stage: <str>", "names its vocabulary"),
        ("Checks\n  <str> [is] long", "opposite"),
        ("Checks\n  <str> [is | isn't | was] long", "opposite"),
        ("Checks\n  <str> [is | isn't long", "opposite"),
        ("Actions\n  <str> [is | isn't] written", "opposite"),
        ("Checks\n  $A is long", "can't stand"),
        ("Checks\n  <new str> is long", "only a thing is new"),
        ("Actions\n  <str> is read as <new int>", "only a thing is new"),
        ("Kinds\n  lamp:\nChecks\n  <new lamp> is there", "at its end"),
        (
            "Kinds\n  lamp:\nActions\n  <new lamp> gives <new lamp>",
            "more than one",
        ),
        (
            "Kinds\n  lamp:\nActions\n  <str> gets <new lamp> -> <str>",
            "introduces one",
        ),
        ("Actions\n  it is read -> str", "arrow"),
        ("Actions\n  it is read -> <str> twice", "arrow"),
        ("Actions\n  it is read -> <room>", "nobody brings"),
        ("Checks\n  it is long -> <bool>", "arrow"),
        ("Checks\n  it has {a: 1}", "can't stand"),
    ] {
        let told = Vocabulary::new("x", "v0", text).check().expect_err(text);
        assert!(told.contains(why), "{text}: {told}");
    }
}

#[test]
fn a_clash_under_a_name_is_told_too() {
    let twice = Told {
        name: "torches",
        text: "Checks\n  <str> is long\n  <str> is long",
        ..told()
    };
    let text = "Feature: x\n  Uses:\n    data v0\n    torches v0 as t\n\nScenario: y\nThen 1 equals 1";
    let mistakes = run(&[&twice, &Data], text).unwrap_err();
    assert_eq!(
        mistakes.iter().map(|m| (m.line, m.cause)).collect::<Vec<_>>(),
        [(2, Cause::Clash)]
    );
}

#[test]
fn two_modules_with_the_same_vocabulary_are_refused() {
    let text = "Feature: x\n  Uses:\n    data v0\n    lamps v0\n\nScenario: y\nThen 1 equals 1";
    let mistakes = run(&[&told(), &told(), &Data], text).unwrap_err();
    assert_eq!(
        mistakes.iter().map(|m| (m.line, m.cause)).collect::<Vec<_>>(),
        [(4, Cause::Clash)]
    );
}

/// All ways to put one or two of these behind each other.
fn up_to_two(of: &[&str]) -> Vec<Vec<String>> {
    let one = of.iter().map(|a| vec![a.to_string()]);
    let two = of
        .iter()
        .flat_map(|a| of.iter().map(|b| vec![a.to_string(), b.to_string()]));
    one.chain(two).collect()
}

/// Whether a piece of a sentence can stand where a part of a pattern is. This is worked out apart from dialekt.
fn fits(part: &str, piece: &str) -> bool {
    match piece {
        "$A" | "$A.watts" => part.starts_with('<') && part != "<new lamp>",
        "a lamp" | "a lamp -> $A" => part == "<new lamp>",
        "40" => ["40", "<int>", "<number>"].contains(&part),
        "1.5" => part == "<number>",
        "true" => part == "<bool>",
        "\"s\"" => part == "<str>",
        word => part == word,
    }
}

#[test]
fn every_pair_of_small_patterns_is_refused_exactly_when_a_sentence_fits_both() {
    let sentences = up_to_two(&["x", "40", "1.5", "true", "\"s\"", "$A", "a lamp", "$A.watts"]);
    let vocabulary =
        |patterns: &str| Vocabulary::new("x", "v0", &format!("Kinds\n  lamp: watts <int>\nActions\n{patterns}"));
    let mut patterns = Vec::new();
    for parts in up_to_two(&[
        "x",
        "40",
        "<str>",
        "<int>",
        "<number>",
        "<bool>",
        "<lamp>",
        "<new lamp>",
    ]) {
        let pattern = format!("  {}\n", parts.join(" "));
        let alone = vocabulary(&pattern);
        // Some clash with the introduction of a lamp, or have two that are new.
        if alone.check().is_err() {
            continue;
        }
        let mut fitting = Vec::new();
        for sentence in &sentences {
            if parts.len() == sentence.len() && parts.iter().zip(sentence).all(|(part, piece)| fits(part, piece)) {
                let sentence = sentence.join(" ");
                let text = format!("Feature: x\nUses:\n  x v0\n\nScenario: y\nWhen {sentence}");
                let mistakes = check(std::slice::from_ref(&alone), &text).unwrap_err();
                assert!(
                    mistakes.iter().all(|m| m.cause != Cause::UnknownWord),
                    "{pattern}{sentence}: {mistakes:?}"
                );
                fitting.push(sentence);
            }
        }
        patterns.push((pattern, fitting));
    }
    let mut clashes = 0;
    for (i, (one, fit_one)) in patterns.iter().enumerate() {
        for (other, fit_other) in &patterns[i + 1..] {
            let both = fit_one.iter().find(|s| fit_other.contains(s));
            let refused = vocabulary(&format!("{one}{other}")).check().is_err();
            assert_eq!(refused, both.is_some(), "{one}{other}{both:?}");
            clashes += usize::from(refused);
        }
    }
    assert!(
        patterns.len() > 50 && clashes > 100,
        "{} patterns, {clashes} clashes",
        patterns.len()
    );
}
