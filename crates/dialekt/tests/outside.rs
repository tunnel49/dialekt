//! What dialekt can't notice about itself: one that ignores a failing check would pass its own specification. So these
//! tests aren't written in it.

use std::cell::RefCell;
use std::rc::Rc;

use dialekt::{
    Answer, Cause, Code, Data, Mistake, Module, Outcome, Part, Scene, Stop, Vocabulary, Wrong, check, check_in, run,
    run_in, texts,
};
use yaml_serde::Value;

mod short;

/// Answers every question as it is told to, and writes down what it was asked.
#[derive(Clone)]
struct Told {
    page: &'static str,
    so: Result<bool, String>,
    done: Result<Answer, String>,
    found: Result<Vec<String>, String>,
    read: Result<Part, String>,
    end: Result<(), String>,
    asked: Rc<RefCell<Vec<String>>>,
}

const LAMPS: &str = "\
language: lamps
version: v0
about: Lamps in rooms.
values:
  - name: is
    means: Whether it is so.
    choice: {is: true, isn't: false}
  - name: has
    means: Whether it is there.
    choice: {has: true, doesn't have: false}
  - name: burns
    means: Whether it burns that long.
    choice: {burns: true, doesn't burn: false}
  - name: fits
    means: Whether it fits.
    choice: {fits: true, doesn't fit: false}
kinds:
  - name: lamp
    means: Something that shines when it is switched on.
    fields: {watts: number, height: float, label: str, room: room}
    calls: add_lamp(watts, height, label, room)
    reads: read_lamp(lamp, field)
  - name: room
    means: A place for lamps.
    calls: add_room()
actions:
  - sentence: <lamp> is switched on
    means: It is lit from then on.
    calls: switch_on(lamp)
  - sentence: <lamp> gets <number> watts
    means: It needs that much from then on.
    calls: set_watts(lamp, number)
  - sentence: <lamp> is measured
    gives: float
    means: Gives its height.
    calls: measure(lamp)
  - sentence: <lamp> is put in <new room>
    means: It is there from then on.
    calls: put(lamp, room)
checks:
  - sentence: <lamp> <is> lit
    means: It has been switched on.
    calls: check_lit(lamp, is)
  - sentence: <lamp> <has> <new room>
    means: It is in a room.
    calls: find_rooms(lamp, room)
  - sentence: <lamp> <burns> <number> hours
    means: It lasts that long.
    calls: check_hours(lamp, number, burns)
  - sentence: <value> <fits> <lamp>
    means: It has to do with the lamp.
    calls: check_fit(value, lamp, fits)
";

fn told() -> Told {
    Told {
        page: LAMPS,
        so: Ok(true),
        done: Ok(Answer::Done),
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
        vec![Vocabulary::new(self.page)]
    }

    fn begin(&self) -> Result<Box<dyn Scene>, String> {
        self.asked.borrow_mut().push("begin".to_string());
        Ok(Box::new(self.clone()))
    }
}

impl Told {
    fn asked(&self) -> Vec<String> {
        self.asked.borrow().clone()
    }
}

impl Scene for Told {
    fn call(&mut self, vocabulary: &str, function: &str, args: &[Part]) -> Result<Answer, String> {
        self.asked
            .borrow_mut()
            .push(format!("{vocabulary}: {function} {args:?}"));
        match function {
            "add_lamp" | "add_room" => Ok(Answer::Given(Part::Thing("0".to_string()))),
            "read_lamp" => self.read.clone().map(Answer::Given),
            "find_rooms" => self.found.clone().map(Answer::Things),
            // The last argument says whether the sentence says that it is so.
            "check_lit" | "check_hours" | "check_fit" => {
                let so = args.last().unwrap().so();
                self.so.clone().and_then(|is| Ok(Answer::So(is == so?)))
            }
            _ => self.done.clone(),
        }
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
    let begin = [
        "begin",
        "lamps v0: add_lamp [Value(Null), Value(Null), Value(Null), Value(Null)]",
    ];
    let lit = "lamps v0: check_lit [Thing(\"0\"), Value(Bool(true))]";
    let not_lit = "lamps v0: check_lit [Thing(\"0\"), Value(Bool(false))]";
    let all = [&begin[..], &[lit, "end"], &begin, &[not_lit, "end"]].concat();
    assert_eq!(module.asked(), all);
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
        page: "\
language: lamps
version: v0
about: Lamps on a stage.
values:
  - name: is
    means: Whether it is so.
    choice: {is: true, isn't: false}
kinds:
  - name: lamp
    means: Something that shines when it is switched on.
    fields: {spot: map(any), twin: lamp}
    calls: add_lamp(twin, spot)
    reads: read_lamp(field, lamp)
checks:
  - sentence: <lamp> <is> lit
    means: It has been switched on.
    calls: check_lit(lamp, is)
",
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
        [
            "begin",
            "lamps v0: add_lamp [Value(Null), Value(Null)]",
            "lamps v0: read_lamp [Value(String(\"spot\")), Thing(\"0\")]",
            "end"
        ]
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
        [
            "lamps v0: read_lamp [Value(String(\"twin\")), Thing(\"0\")]",
            "lamps v0: read_lamp [Value(String(\"twin\")), Thing(\"7\")]"
        ]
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
fn a_module_that_cant_begin_stops_each_scenario() {
    let text = "Feature: x\n  Uses:\n    lamps v0\n\nScenario: y\nGiven a lamp -> $A\nThen $A is lit";
    let stopped = run(&[&Broken], text).unwrap().remove(0).stopped.unwrap().why;
    assert_eq!(stopped, Stop::Undone("the lamp is lost".to_string()));
}

// ---- Types

#[test]
fn a_function_gets_the_type_that_its_pattern_names() {
    let module = told();
    let text = "When $A gets 40 watts\nThen $A burns 40.0 hours\nAnd 40 fits $A\nAnd $A.watts fits $A";
    assert_eq!(stops(&module, text), None);
    let asked = module.asked();
    let has = |line: &str| assert!(asked.iter().any(|a| a == line), "{line} isn't in {asked:#?}");
    has("lamps v0: set_watts [Thing(\"0\"), Value(Number(40.0))]");
    has("lamps v0: check_hours [Thing(\"0\"), Value(Number(40.0)), Value(Bool(true))]");
    has("lamps v0: check_fit [Value(Number(40)), Thing(\"0\"), Value(Bool(true))]");
}

#[test]
fn a_module_gives_what_its_vocabulary_promises() {
    let value = |v: Value| Ok(Part::Value(v));
    let thing = || Ok(Part::Thing("1".to_string()));
    let done = |read: Result<Part, String>| Told {
        done: read.map(Answer::Given),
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
        done: value(40.into()).map(Answer::Given),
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

// ---- What is in a value

const SPOTS: &str = "\
language: spots
version: v0
about: Lamps with a spot.
values:
  - name: spot
    means: The part that gives the light.
    fields: {size: float, colour: str}
kinds:
  - name: lamp
    means: Something that shines when it is switched on.
    fields: {spot: spot, spare: map(any)}
    calls: add_lamp(spot, spare)
    reads: read_lamp(lamp, field)
actions:
  - sentence: <lamp> gets <spot>
    means: It has that one from then on.
    calls: put(lamp, spot)
";

fn spots(read: &str) -> Told {
    Told {
        page: SPOTS,
        read: Ok(Part::Value(yaml_serde::from_str(read).unwrap())),
        ..told()
    }
}

/// Runs steps that come after a lamp, or gives the cause of the only mistake in them.
fn with_spots(read: &str, steps: &str) -> Result<Option<Stop>, (Cause, String)> {
    let text = format!("Feature: x\n  Uses:\n    spots v0\n    data v0\n\nScenario: y\nGiven a lamp -> $A\n{steps}");
    match run(&[&Data, &spots(read)], &text) {
        Ok(mut outcomes) => Ok(outcomes.remove(0).stopped.map(|s| s.why)),
        Err(mistakes) => {
            assert_eq!(mistakes.len(), 1, "{mistakes:?}");
            Err((mistakes[0].cause, mistakes[0].word.clone()))
        }
    }
}

#[test]
fn a_field_of_a_kind_can_say_what_is_in_it() {
    let checked = "Then 1 equals 1";
    let given = |spot: &str| with_spots("{}", &format!("When a lamp with {{spot: {{{spot}}}}}\n{checked}"));
    assert_eq!(given("size: 4.5"), Ok(None));
    assert_eq!(given("seize: 4.5"), Err((Cause::UnknownWord, "seize".to_string())));
    assert_eq!(given("size: large"), Err((Cause::WrongKind, "large".to_string())));

    let red = "Then $A.spot.colour equals \"red\"";
    assert_eq!(with_spots("{colour: red}", red), Ok(None));
    let wrong = (Cause::WrongKind, "$A.spot.color".to_string());
    assert_eq!(with_spots("{colour: red}", &red.replace("colour", "color")), Err(wrong));
    let stop = with_spots("{colour: red, color: red}", red).unwrap();
    assert!(
        matches!(&stop, Some(Stop::Unanswered(why)) if why.contains("a spot has no color")),
        "{stop:?}"
    );
}

#[test]
fn a_map_that_goes_where_a_value_has_fields_is_checked_in_the_run() {
    let steps = "When $A gets $A.spare\nThen 1 equals 1";
    assert_eq!(with_spots("{size: 4.5}", steps), Ok(None));
    let stop = with_spots("{seize: 4.5}", steps).unwrap();
    let why = "$A.spare doesn't fit: a spot has no seize";
    assert_eq!(stop, Some(Stop::Undone(why.to_string())));
}

#[test]
fn a_field_that_is_a_float_takes_an_int() {
    assert_eq!(with_spots("{size: 40}", "Then $A.spot.size equals 40.0"), Ok(None));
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

const KINDS: [&str; 3] = ["lamp: watts <int>, label <str>", "box: owner <person>", "person:"];

/// Whether a page with these sentences is sound. Those behind "Actions" are actions, and the others are checks.
fn sound(entries: &[&str]) -> Result<(), String> {
    let (actions, checks): (Vec<&str>, Vec<&str>) = entries.iter().partition(|e| e.starts_with("Actions "));
    let actions: Vec<&str> = actions.iter().filter_map(|a| a.strip_prefix("Actions ")).collect();
    let vocabulary = Vocabulary::new(&short::page(&KINDS, &actions, &checks));
    assert_eq!(vocabulary.flaws(), [], "{entries:?}");
    vocabulary.check()
}

#[test]
fn a_vocabulary_that_can_be_read_in_two_ways_is_refused() {
    let all: &[&[&str]] = &[
        // one clause in the same words
        &["<box> is ready", "<lamp> is ready"],
        &["<str> equals <str>", "<int> equals <int>"],
        &["<box> has <int>", "<box> has <lamp>"],
        &["<box> has <bool>", "<box> has <value>"],
        &["<box> [is ready | is open]", "<box> is <str>", "<lamp> is open"],
        // a check and an action
        &["Actions <person> drops <lamp>", "<person> drops <lamp>"],
        &["Actions <box> is weighed -> <int>", "<box> is weighed"],
        // a longer pattern
        &["Actions <person> drops <new lamp>", "Actions <person> drops a lamp"],
        &[
            "Actions <person> drops <new lamp>",
            "Actions <person> drops a lamp: <map>",
        ],
        &[
            "Actions <box> is weighed -> <int>",
            "Actions <lamp> is weighed -> <str>",
        ],
        // the introduction of a thing
        &["Actions a lamp"],
        &["<box> is seen", "a box <int> is seen", "a box"],
        // a number or a text that is also a word
        &["<box> has 2 sides", "<box> has <int> sides"],
        &["<box> has 2.5 sides", "<box> has <number> sides"],
        &["<box> is \"red\"", "<box> is <str>"],
        &["<box> is true", "<box> is <bool>"],
        &["<box> is null", "<box> is <value>"],
        // two types of lists
        &["<seq(str)> is long", "<seq(any)> is long"],
        // two blocks
        &["<box> says: <str>", "<lamp> says: <value>"],
    ];
    for entries in all {
        let why = sound(entries);
        assert!(
            why.as_ref().is_err_and(|w| w.contains("two ways")),
            "{entries:?}: {why:?}"
        );
    }
}

#[test]
fn a_vocabulary_without_a_clash_is_fine() {
    let all: &[&[&str]] = &[
        &[
            "<box> [has | doesn't have] <lamp>",
            "<box> [has | doesn't have] <new lamp>",
        ],
        &["<value> equals <value>", "<value> equals: <seq>", "<int> equals: <str>"],
        &["<box> likes the lamp <str>", "<box> likes <lamp>"],
        &["<lamp> <str> rolls", "<lamp> rolls <str>"],
        &["<lamp> says <str>", "<lamp> says: <str>"],
        &["<box> has 2 sides", "<box> has <str> sides"],
        &["<box> is #", "<box> is <value>"],
        &["on <lamp>: <str>"],
        &["<box> is open", "<box> is shut"],
        &[],
    ];
    for entries in all {
        assert_eq!(sound(entries), Ok(()), "{entries:?}");
    }
    // Two kinds can have the same property, also of two types.
    let page = short::page(&["lamp: size <int>", "shelf unit: size <str>"], &[], &[]);
    assert_eq!(Vocabulary::new(&page).check(), Ok(()));
}

#[test]
fn a_page_with_a_flaw_tells_where() {
    let head = "language: x\nversion: v0\nabout: x\n";
    let lamp = "kinds: [{name: lamp, means: x}]\n";
    let quoted = |text: &str| format!("\"{}\"", text.trim_matches('\''));
    let check = |text: &str, more: &str| {
        format!(
            "{head}{lamp}checks:\n- {{sentence: {}, means: x, {more}}}",
            quoted(text)
        )
    };
    let choice = |words: &str, calls: &str| {
        let is = format!("values: [{{name: is, means: x, choice: {words}}}]");
        let sentence = check("<lamp> <is> lit", &format!("calls: {calls}"));
        format!("{is}\n{sentence}")
    };
    let action = |text: &str, more: &str| {
        format!(
            "{head}{lamp}actions:\n- {{sentence: {}, means: x, {more}}}",
            quoted(text)
        )
    };
    for (page, word, wrong) in [
        ("version: v0\nabout: x".to_string(), "language", Wrong::Missing),
        ("language: x\nversion: v0".to_string(), "about", Wrong::Missing),
        (format!("{head}colours: {{}}"), "colours", Wrong::UnknownKey),
        (
            format!("{head}kinds: {{lamp: {{means: x}}}}"),
            "kinds",
            Wrong::UnreadablePage,
        ),
        (
            format!("{head}{lamp}checks: {{<lamp> is lit: {{means: x, calls: f(lamp)}}}}"),
            "checks",
            Wrong::UnreadablePage,
        ),
        (
            format!("{head}{lamp}checks: [{{means: x, calls: f(lamp)}}]"),
            "sentence",
            Wrong::Missing,
        ),
        (format!("{head}kinds: [lamp]"), "name", Wrong::Missing),
        (
            check("<str> has", "block: int, takes: int, calls: 'f(str, int)'"),
            "block",
            Wrong::UnknownKey,
        ),
        (
            format!("{head}kinds: [{{name: str, means: x}}]"),
            "str",
            Wrong::TakenName,
        ),
        (
            format!("{head}kinds: [{{name: lamp/x, means: x}}]"),
            "lamp/x",
            Wrong::UnreadableName,
        ),
        (
            format!("{head}kinds: [{{name: lamp, means: x, fields: {{watts: int}}, calls: add()}}]"),
            "watts",
            Wrong::WrongArguments,
        ),
        (
            format!("{head}kinds: [{{name: lamp, means: x, reads: read(lamp)}}]"),
            "field",
            Wrong::WrongArguments,
        ),
        (
            check("<lamp> is in <room>", "calls: 'f(lamp, room)'"),
            "room",
            Wrong::UnknownType,
        ),
        (check("<lamp> is lit", "calls: f"), "f", Wrong::WrongArguments),
        (
            check("<lamp> is lit", "calls: 'f(lamp, lamp)'"),
            "lamp",
            Wrong::WrongArguments,
        ),
        (choice("[is, isn't]", "f(lamp)"), "is", Wrong::WrongArguments),
        (choice("[]", "'f(lamp, is)'"), "choice", Wrong::Missing),
        (choice("so", "'f(lamp, is)'"), "choice", Wrong::UnreadablePage),
        (choice("[is, is]", "'f(lamp, is)'"), "is", Wrong::TakenName),
        (choice("[is, 'is: ']", "'f(lamp, is)'"), "is: ", Wrong::UnreadableName),
        (choice("[is, <lamp>]", "'f(lamp, is)'"), "<lamp>", Wrong::UnreadableName),
        (choice("[is], type: str", "'f(lamp, is)'"), "type", Wrong::UnknownKey),
        (
            check("<lamp> is lit", "gives: int, calls: f(lamp)"),
            "gives",
            Wrong::UnknownKey,
        ),
        (
            check("'<lamp> says: loudly'", "calls: f(lamp)"),
            ":",
            Wrong::UnreadableSentence,
        ),
        (
            check("<str> has", "takes: lamp, calls: 'f(str, lamp)'"),
            "lamp",
            Wrong::UnreadableSentence,
        ),
        (
            check("'on stage: <str>'", "calls: f(str)"),
            "",
            Wrong::UnreadableSentence,
        ),
        (
            check("<str> [is | isn't] long", "calls: f(str)"),
            "[is",
            Wrong::UnreadableSentence,
        ),
        (check("$A is long", "calls: f()"), "$A", Wrong::UnreadableSentence),
        (
            check("'it has {a: 1}'", "calls: f()"),
            "{a: 1}",
            Wrong::UnreadableSentence,
        ),
        (
            action("it is read -> <str>", "calls: f(str)"),
            "->",
            Wrong::UnreadableSentence,
        ),
        (
            check("<new str> is long", "calls: f(str)"),
            "str",
            Wrong::UnreadableSentence,
        ),
        (
            action("<str> is read as <new int>", "calls: 'f(str, int)'"),
            "int",
            Wrong::UnreadableSentence,
        ),
        (
            check("<new lamp> is there", "calls: f(lamp)"),
            "lamp",
            Wrong::UnreadableSentence,
        ),
        (
            action("<new a:lamp> gives <new b:lamp>", "calls: 'f(a, b)'"),
            "a",
            Wrong::UnreadableSentence,
        ),
        (
            action("<str> gets <new lamp>", "gives: str, calls: 'f(str, lamp)'"),
            "lamp",
            Wrong::UnreadableSentence,
        ),
        (
            action("it is read", "gives: room, calls: f()"),
            "room",
            Wrong::UnknownType,
        ),
    ] {
        let vocabulary = Vocabulary::new(&page);
        let flaws: Vec<_> = vocabulary.flaws().into_iter().map(|f| (f.word, f.wrong)).collect();
        assert_eq!(flaws, [(word.to_string(), wrong)], "{page}");
        assert!(vocabulary.check().is_err(), "{page}");
    }
}

#[test]
fn a_word_without_a_value_stands_for_itself() {
    for (choice, steps) in [
        ("{yes: true, no: false}", [("yes", "true"), ("no", "false")]),
        ("{cat: , dog: }", [("cat", "\"cat\""), ("dog", "\"dog\"")]),
        ("[cat, dog]", [("cat", "\"cat\""), ("dog", "\"dog\"")]),
        ("[yes, 2]", [("yes", "\"yes\""), ("2", "2")]),
    ] {
        let page = format!(
            "language: x\nversion: v0\nabout: x\nvalues:\n- {{name: said, means: x, choice: {choice}}}\n\
             actions:\n- {{sentence: it says <said>, gives: value, means: x, calls: say(said)}}"
        );
        let code = Code::new(page.leak(), || ()).gives("say", |(), args| Ok(args[0].clone()));
        let steps = steps.map(|(word, gives)| format!("When it says {word}\nThen $result equals {gives}\n"));
        let text = format!(
            "Feature: x\n  Uses:\n    data v0\n    x v0\n\nScenario: y\n{}",
            steps.concat()
        );
        assert_eq!(run(&[&code, &Data], &text).unwrap()[0].stopped, None, "{choice}");
    }
}

#[test]
fn two_places_with_one_name_are_told_how_to_name_them() {
    let page = "language: x\nversion: v0\nabout: x\nkinds: [{name: thing, means: x}]\nchecks:\n\
                - {sentence: join <thing> with <thing>, means: x, calls: 'join(thing, thing)'}";
    let told = Vocabulary::new(page).check().unwrap_err();
    assert!(told.contains("<first:thing>"), "{told}");
}

// ---- A page and its code

/// Says which arguments its functions got.
fn joined(page: &'static str) -> Code<String> {
    Code::new(page, String::new)
        .introduces("add_thing", |_, args| Ok(texts::<1>(args)?[0].to_string()))
        .gives("join", |_, args| {
            Ok(Part::Value(texts::<2>(args)?.join(" then ").into()))
        })
}

const JOINED: &str = "\
language: joins
version: v0
about: Things that can be joined.
kinds:
  - name: thing
    means: Something with a name.
    fields: {name: str}
    calls: add_thing(name)
actions:
  - sentence: join <first:thing> with <second:thing>
    gives: str
    means: Gives both names, the second one first.
    calls: join(second, first)
";

#[test]
fn arguments_arrive_in_the_order_of_the_call() {
    let text = "Feature: x\n  Uses:\n    data v0\n    joins v0\n\nScenario: y\nGiven a thing with {name: a} -> $A\n\
                And a thing with {name: b} -> $B\nWhen join $A with $B\nThen $result equals \"b then a\"";
    let outcomes = run(&[&joined(JOINED), &Data], text).unwrap();
    assert_eq!(outcomes[0].to_string(), "y: passes");
}

#[test]
fn a_function_of_another_sort_is_a_flaw() {
    let code = Code::new(JOINED, String::new)
        .introduces("add_thing", |_, _| Ok(String::new()))
        .acts("join", |_, _| Ok(()));
    let vocabulary = code.vocabularies().remove(0);
    let flaws: Vec<_> = vocabulary.flaws().into_iter().map(|f| (f.word, f.wrong)).collect();
    assert_eq!(flaws, [("join".to_string(), Wrong::WrongFunction)]);
    let text = "Feature: x\n  Uses:\n    joins v0\n\nScenario: y\nWhen join $A with $B";
    let mistakes = run(&[&code], text).unwrap_err();
    assert_eq!(mistakes.len(), 1);
    assert!(mistakes[0].why.contains("wrong function"), "{}", mistakes[0]);
}

#[test]
fn a_page_that_cant_be_read_is_told_with_the_list() {
    let text = "Feature: x\n  Uses:\n    joins v0\n\nScenario: y\nWhen join $A with $B";
    let mistakes = run(&[&joined("a: [")], text).unwrap_err();
    assert_eq!(mistakes[0].cause, Cause::UnknownVocabulary);
    assert!(mistakes[0].why.contains("unreadable page"), "{}", mistakes[0]);
}

#[test]
fn a_clash_under_a_name_is_told_too() {
    let page = short::page(&[], &[], &["<str> is long", "<int> is x", "<value> is long"]);
    let twice = Told {
        page: page.leak(),
        ..told()
    };
    let text = "Feature: x\n  Uses:\n    data v0\n    x v0 as t\n\nScenario: y\nThen 1 equals 1";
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
    let vocabulary = |patterns: &[&str]| Vocabulary::new(&short::page(&["lamp: watts <int>"], patterns, &[]));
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
        let pattern = parts.join(" ");
        let alone = vocabulary(&[&pattern]);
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
                    "{pattern}: {sentence}: {mistakes:?}"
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
            let refused = vocabulary(&[one, other]).check().is_err();
            assert_eq!(refused, both.is_some(), "{one}, {other}: {both:?}");
            clashes += usize::from(refused);
        }
    }
    assert!(
        patterns.len() > 50 && clashes > 100,
        "{} patterns, {clashes} clashes",
        patterns.len()
    );
}

// ---- Pages that are named by their path

/// A folder with a page of torches in it, which goes away with the test.
struct Folder(std::path::PathBuf);

impl Folder {
    fn new(name: &str, page: &str) -> Folder {
        let folder = Folder(std::env::temp_dir().join(format!("dialekt-{name}-{}", std::process::id())));
        std::fs::create_dir_all(&folder.0).unwrap();
        std::fs::write(folder.0.join("torches.yaml"), page).unwrap();
        folder
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const TORCHES: &str = "language: torches\nabout: Lights to carry.\n\
                       actions: [{sentence: a match is lit, means: It burns., calls: light()}]";
const LIT: &str = "Feature: x\n  Uses:\n    data v0\n    /torches.yaml\n\n\
                   Scenario: y\nWhen a match is lit\nThen 1 equals 1";

fn torches() -> Code<()> {
    Code::of("torches", || ()).acts("light", |(), _| Ok(()))
}

/// The one mistake: its line, its word, its cause and why.
fn mistake(ran: Result<Vec<Outcome>, Vec<Mistake>>) -> (usize, String, Cause, String) {
    let mut mistakes = ran.unwrap_err();
    assert_eq!(mistakes.len(), 1, "{mistakes:?}");
    let m = mistakes.remove(0);
    (m.line, m.word, m.cause, m.why)
}

#[test]
fn a_page_and_its_code_are_compared() {
    let folder = Folder::new("compared", TORCHES);
    assert_eq!(run_in(&folder.0, &[&torches(), &Data], LIT).unwrap()[0].stopped, None);
    let other = Code::of("torches", || ()).acts("throw", |(), _| Ok(()));
    let (_, _, cause, why) = mistake(run_in(&folder.0, &[&other, &Data], LIT));
    assert_eq!(cause, Cause::Clash);
    assert!(
        why.contains("torches") && why.contains("light") && why.contains("throw"),
        "{why}"
    );
}

#[test]
fn only_a_run_needs_the_code_of_a_page() {
    let folder = Folder::new("only-a-run", TORCHES);
    assert_eq!(check_in(&folder.0, &Data.vocabularies(), LIT), Ok(()));
    let (line, word, cause, why) = mistake(run_in(&folder.0, &[&Data], LIT));
    assert_eq!(
        (line, word.as_str(), cause),
        (4, "/torches.yaml", Cause::UnknownVocabulary)
    );
    assert!(why.contains("nobody has the code for torches"), "{why}");
}

#[test]
fn two_modules_with_code_for_one_page_are_refused() {
    let folder = Folder::new("two-modules", TORCHES);
    let (line, _, cause, _) = mistake(run_in(&folder.0, &[&torches(), &torches(), &Data], LIT));
    assert_eq!((line, cause), (4, Cause::Clash));
}

#[test]
fn a_root_that_isnt_there_is_told_only_for_a_path() {
    let nowhere = std::path::Path::new("/there/is/no/such/folder");
    let (line, _, cause, why) = mistake(run_in(nowhere, &[&torches(), &Data], LIT));
    assert_eq!((line, cause), (4, Cause::UnknownVocabulary));
    assert!(why.contains("/there/is/no/such/folder"), "{why}");
    let without = "Feature: x\n  Uses:\n    data v0\n\nScenario: y\nThen 1 equals 1";
    assert!(run_in(nowhere, &[&Data], without).is_ok());
}
