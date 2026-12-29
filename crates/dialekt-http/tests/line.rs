//! What can go wrong on the line to a testbed, beside what the specification shows.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc::{Receiver, channel};

use dialekt::{Answer, Module, Part, Vocabulary, run};
use dialekt_http::{Refused, Testbed};
use yaml_serde::Value;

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
    fields: {watts: number}
    calls: add_lamp(watts)
    reads: read_lamp(lamp, field)
checks:
  - sentence: <lamp> <is> lit
    means: It has been switched on.
    calls: check_lit(lamp, is)
";
const WORDS: &str = r#"{"lamps v0": ["add_lamp", "read_lamp", "check_lit"]}"#;

fn ok(text: &str) -> Vec<u8> {
    format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{text}", text.len()).into_bytes()
}

/// A testbed that gives these answers in order and then stops. It reads once from each connection, and what it got
/// can be received.
fn testbed(answers: Vec<Vec<u8>>) -> (String, Receiver<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let (send, asked) = channel();
    std::thread::spawn(move || {
        for answer in answers {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buffer = [0; 4096];
            let n = stream.read(&mut buffer).unwrap();
            let _ = send.send(String::from_utf8(buffer[..n].to_vec()).unwrap());
            stream.write_all(&answer).unwrap();
        }
    });
    (address, asked)
}

fn lamps() -> Vec<Vocabulary> {
    vec![Vocabulary::new(LAMPS)]
}

/// Asks whether a lamp is lit, when that is the answer.
fn is_lit(answer: impl Into<Vec<u8>>) -> Result<Answer, String> {
    let (address, _asked) = testbed(vec![ok(WORDS), ok(r#"{"scenario": "1"}"#), answer.into()]);
    let mut scene = Testbed::connect(&address, lamps()).unwrap().begin().unwrap();
    scene.call(
        "lamps v0",
        "check_lit",
        &[Part::Thing("0".to_string()), Part::Value(true.into())],
    )
}

#[test]
fn an_answer_that_broke_off() {
    assert_eq!(is_lit(ok(r#"{"so": false}"#)), Ok(Answer::So(false)));
    assert_eq!(is_lit("HTTP/1.0 200 OK\r\n\r\n{\"so\": false}"), Ok(Answer::So(false)));
    assert_eq!(
        is_lit("HTTP/1.1 200 OK\r\ncontent-length:13\r\n\r\n{\"so\": false}"),
        Ok(Answer::So(false))
    );
    for broken in [
        "",
        "HTTP/1.1 200 OK\r\n",
        "HTTP/1.1 200 OK\r\nContent-Length: 14\r\n\r\n{\"so\": false}",
        "HTTP/1.1 200 OK\r\nContent-Length: 12\r\n\r\n{\"so\": false}",
        "HTTP/1.1 200 OK\r\nContent-Length: x\r\n\r\n{\"so\": false}",
    ] {
        assert_eq!(is_lit(broken), Err("the testbed broke off".to_string()), "{broken}");
    }
    let mut not_text = ok(r#"{"so": false}"#);
    not_text.push(0xff);
    assert_eq!(is_lit(not_text), Err("the testbed's answer isn't text".to_string()));
}

#[test]
fn an_error_is_shown_with_its_own_text() {
    let status = |status: &str, text: &str| is_lit(format!("HTTP/1.1 {status}\r\n\r\n{text}")).unwrap_err();
    assert_eq!(status("200 OK", r#"{"error": "the wire is cut"}"#), "the wire is cut");
    assert_eq!(status("500 No", r#"{"error": "the wire is cut"}"#), "the wire is cut");
    assert_eq!(status("200 OK", r#"{"error": ""}"#), r#"the testbed says {"error":""}"#);
    assert_eq!(
        status("200 OK", r#"{"error": ["a"]}"#),
        r#"the testbed says {"error":["a"]}"#
    );
    assert_eq!(status("404 No", "no page\n"), "the testbed says 404: no page");
    assert_eq!(
        status("302 Found", r#"{"so": false}"#),
        r#"the testbed says 302: {"so": false}"#
    );
    assert!(status("200 OK", "<html>").starts_with("the testbed's answer can't be read: "));
}

#[test]
fn no_module_without_the_testbeds_functions() {
    let refused = |answer: &str| {
        let (address, _asked) = testbed(vec![ok(answer)]);
        Testbed::connect(&address, lamps()).unwrap_err()
    };
    for answer in [
        "",
        "[]",
        r#"{"error": "not today"}"#,
        r#"{"lamps v0": "check_lit"}"#,
        r#"{"lamps v0": ["check_lit", 1]}"#,
    ] {
        assert!(matches!(refused(answer), Refused::Unanswered(_)), "{answer}");
    }
    let one = r#"{"lamps v0": ["add_lamp", "read_lamp", "add_lamp", "check_lit"]}"#;
    let shown = "the testbed has other functions than the pages call\n  lamps v0: only in the testbed: add_lamp";
    assert_eq!(refused(one).to_string(), shown);
    assert!(matches!(refused("{}"), Refused::Different(all) if all.len() == 3));
    // Nobody listens at a port that was just given back.
    let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
    let nobody = Testbed::connect(&port.to_string(), lamps()).unwrap_err().to_string();
    assert!(nobody.starts_with("the testbed doesn't answer: "), "{nobody}");
}

#[test]
fn a_request_arrives_in_one_piece() {
    let answers = [
        WORDS,
        r#"{"scenario": "a-1"}"#,
        r#"{"thing": "0"}"#,
        r#"{"done": true}"#,
    ];
    let (address, asked) = testbed(answers.map(ok).to_vec());
    let mut scene = Testbed::connect(&address, lamps()).unwrap().begin().unwrap();
    let watts = Part::Value(Value::from(40.5));
    scene.call("lamps v0", "add_lamp", &[watts]).unwrap();
    scene.end().unwrap();
    let request = |first: &str, body: &str| {
        let length = body.len();
        format!(
            "{first} HTTP/1.0\r\nHost: {address}\r\nContent-Type: application/json\r\nContent-Length: {length}\r\n\r\n{body}"
        )
    };
    let body = r#"{"args":[{"value":40.5}],"call":"add_lamp","vocabulary":"lamps v0"}"#;
    assert_eq!(asked.recv().unwrap(), request("GET /", ""));
    assert_eq!(asked.recv().unwrap(), request("POST /scenario", ""));
    assert_eq!(asked.recv().unwrap(), request("POST /scenario/a-1", body));
    assert_eq!(asked.recv().unwrap(), request("DELETE /scenario/a-1", ""));
}

#[test]
fn a_scenario_that_cant_stand_in_a_path() {
    for id in [r#""""#, r#""a b""#, r#""a\nb""#, r#""ö""#, "1", "null"] {
        let (address, _asked) = testbed(vec![ok(WORDS), ok(&format!(r#"{{"scenario": {id}}}"#))]);
        assert!(Testbed::connect(&address, lamps()).unwrap().begin().is_err(), "{id}");
    }
}

#[test]
fn a_float_comes_back_as_it_was() {
    // Read quickly instead of exactly, some of these come out as the float next to them.
    let mut number = 0.1_f64;
    for _ in 0..200 {
        number = (number * 1.7 + 0.013) % 1000.0;
        let answer = ok(&format!(r#"{{"value": {number:?}}}"#));
        let (address, _asked) = testbed(vec![ok(WORDS), ok(r#"{"scenario": "1"}"#), answer]);
        let mut scene = Testbed::connect(&address, lamps()).unwrap().begin().unwrap();
        let read = scene.call("lamps v0", "read_lamp", &[]).unwrap();
        assert_eq!(read, Answer::Given(Part::Value(number.into())));
    }
}

#[test]
fn a_testbed_that_goes_away_stops_the_scenario() {
    let (address, _asked) = testbed(vec![ok(WORDS)]);
    let testbed = Testbed::connect(&address, lamps()).unwrap();
    let text = "Feature: x\n  Uses:\n    lamps v0\n\n  Scenario: y\n    Given a lamp -> $A\n    Then $A isn't lit";
    let outcomes = run(&[&testbed], text).unwrap();
    assert!(
        outcomes[0].to_string().contains("the testbed doesn't answer"),
        "{}",
        outcomes[0]
    );
}

#[test]
fn an_answer_says_one_thing() {
    for answer in [
        "{}",
        r#"{"so": false, "done": true}"#,
        r#"{"so": "no"}"#,
        r#"{"done": false}"#,
        r#"{"thing": 1}"#,
        r#"{"things": "1"}"#,
        r#"{"sure": true}"#,
    ] {
        assert!(is_lit(ok(answer)).is_err(), "{answer}");
    }
}
