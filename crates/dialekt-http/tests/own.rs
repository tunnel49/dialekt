//! Runs the specification of dialekt-http, with a testbed for lamps and rooms that listens for real.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};

use dialekt::{Data, Module, Outcome, Part, Scene, Stop, Vocabulary, With, run};
use dialekt_http::{Refused, Testbed};
use lamps::{Lamps, Things};
use serde_json::{Value as Json, json};
use yaml_serde::Value;

#[path = "../../dialekt/tests/lamps/mod.rs"]
mod lamps;

const TESTBEDS: &str = "\
Kinds
  testbed: words <map>, calls <seq>, results <seq>, differences <seq>
Actions
  the vocabulary <str> is read -> <str>
  <testbed> answers for: <str>
  each reply is tried: <seq> -> <seq>
";

const USES: &str = "Feature: x\n  Uses:\n    data v0\n    lamps v0\n    rooms v0\n\n  Scenario: x\n";

// ---- The testbed

/// One reply that isn't the right one, to a step or to the end of the scenario.
struct Reply {
    to_the_end: bool,
    /// The status and the text. Without them it closes the connection and says nothing.
    says: Option<(i64, String)>,
}

struct Server {
    words: Json,
    calls: Vec<Json>,
    scenes: HashMap<String, Things>,
    begun: usize,
    reply: Option<Reply>,
}

/// The vocabularies that a person approved, for this testbed.
fn approved() -> Vec<Vocabulary> {
    let all = Lamps.vocabularies().into_iter();
    all.filter(|v| v.name == "lamps" || v.name == "rooms").collect()
}

/// What this testbed says that it has, written out, since dialekt would otherwise be compared with itself.
fn words() -> Json {
    json!({
        "lamps v0": [
            "lamp", "lamp watts", "lamp label", "lamp timer",
            "<lamp> is switched on", "<lamp> gets lost", "the label of <lamp> is read -> <str>",
            "<lamp> [is | isn't] lit",
        ],
        "rooms v0": ["room", "room label", "<room> gets <new lamp>", "<room> [has | doesn't have] <new lamp>"],
    })
}

fn part(json: &Json) -> Part {
    match json.as_object().unwrap().iter().next().unwrap() {
        (what, value) if what == "value" => Part::Value(yaml_serde::to_value(value).unwrap()),
        (what, with) if what == "new" => Part::New(properties(with)),
        (_, thing) => Part::Thing(thing.as_str().unwrap().to_string()),
    }
}

fn properties(json: &Json) -> With {
    let all = json.as_object().unwrap().iter();
    all.map(|(name, value)| (name.clone(), part(value))).collect()
}

fn told(part: Part) -> Json {
    match part {
        Part::Thing(thing) => json!({ "thing": thing }),
        Part::Value(value) => json!({ "value": value }),
        Part::New(_) => panic!("a module gives no new thing"),
    }
}

impl Server {
    fn new(words: Json) -> Server {
        Server {
            words,
            calls: Vec::new(),
            scenes: HashMap::new(),
            begun: 0,
            reply: None,
        }
    }

    fn answer(&mut self, asked: &str, body: &Json) -> Json {
        if asked == "GET /" {
            return self.words.clone();
        }
        if asked == "POST /scenario" {
            self.begun += 1;
            self.scenes.insert(self.begun.to_string(), Things::default());
            return json!({ "scenario": self.begun.to_string() });
        }
        if let Some(id) = asked.strip_prefix("DELETE /scenario/") {
            return json!({ "done": self.scenes.remove(id).is_some() });
        }
        let id = asked.strip_prefix("POST /scenario/").unwrap();
        let scene = self.scenes.get_mut(id).unwrap();
        let vocabulary = body["vocabulary"].as_str().unwrap();
        let args: Vec<Part> = body["args"].as_array().into_iter().flatten().map(part).collect();
        let answer = if let Some(kind) = body["new"].as_str() {
            let thing = scene.introduce(vocabulary, kind, &properties(&body["with"]));
            thing.map(|t| json!({ "thing": t }))
        } else if let Some(pattern) = body["do"].as_str() {
            let given = scene.act(vocabulary, pattern, &args);
            given.map(|g| g.map_or(json!({ "done": true }), told))
        } else if let Some(pattern) = body["check"].as_str() {
            scene.check(vocabulary, pattern, &args).map(|so| json!({ "so": so }))
        } else if let Some(pattern) = body["find"].as_str() {
            let things = scene.find(vocabulary, pattern, &args, &properties(&body["with"]));
            things.map(|t| json!({ "things": t }))
        } else {
            let (kind, property) = body["read"].as_str().unwrap().split_once(' ').unwrap();
            let read = scene.read(vocabulary, kind, property, body["of"].as_str().unwrap());
            read.map(told)
        };
        answer.unwrap_or_else(|why| json!({ "error": why }))
    }

    fn serve(&mut self, mut stream: TcpStream) {
        let (asked, body) = request(&stream);
        let answer = self.answer(&asked, &body);
        let mut call = json!({ "asked": asked, "answer": answer });
        if !body.is_null() {
            call["body"] = body.clone();
        }
        self.calls.push(call);
        let to_the_end = asked.starts_with("DELETE");
        let to_a_step = body.get("vocabulary").is_some() && body.get("new").is_none();
        let due = |r: &mut Reply| if r.to_the_end { to_the_end } else { to_a_step };
        let (status, text) = match self.reply.take_if(due) {
            Some(Reply { says: Some(says), .. }) => says,
            Some(_) => return,
            None => (200, answer.to_string()),
        };
        let answer = format!("HTTP/1.1 {status} x\r\nContent-Length: {}\r\n\r\n{text}", text.len());
        stream.write_all(answer.as_bytes()).unwrap();
    }
}

/// The method and the path, and the body.
fn request(stream: &TcpStream) -> (String, Json) {
    let mut from = BufReader::new(stream);
    let mut line = || {
        let mut line = String::new();
        from.read_line(&mut line).unwrap();
        line.trim_end().to_string()
    };
    let first = line();
    let mut length = 0;
    loop {
        let line = line();
        match line.split_once(": ") {
            Some(("Content-Length", n)) => length = n.parse().unwrap(),
            Some(_) => {}
            None => break,
        }
    }
    let mut body = vec![0; length];
    from.read_exact(&mut body).unwrap();
    let asked = first.rsplit_once(' ').unwrap().0.to_string();
    let body = if body.is_empty() {
        Json::Null
    } else {
        serde_json::from_slice(&body).unwrap()
    };
    (asked, body)
}

/// Starts a testbed, runs the specification with it, and gives what it was asked and what came of it.
fn answers_for(server: Server, text: &str) -> Ran {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let server = Arc::new(Mutex::new(server));
    let there = server.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            there.lock().unwrap().serve(stream.unwrap());
        }
    });
    let outcomes = Testbed::connect(&address, approved())
        .map(|t| run(&[&t, &Data], text).unwrap_or_else(|mistakes| panic!("{mistakes:?}")));
    Ran {
        calls: server.lock().unwrap().calls.clone(),
        outcomes,
    }
}

// ---- The vocabulary of testbeds

struct Ran {
    calls: Vec<Json>,
    outcomes: Result<Vec<Outcome>, Refused>,
}

/// Brings the words of this specification.
struct Testbeds;

/// The testbeds of a scenario, each with its words and with what it answered for last.
#[derive(Default)]
struct Beds(Vec<(Json, Option<Ran>)>);

impl Module for Testbeds {
    fn vocabularies(&self) -> Vec<Vocabulary> {
        vec![Vocabulary::new("testbeds", "v0", TESTBEDS)]
    }

    fn begin(&self) -> Result<Box<dyn Scene>, String> {
        Ok(Box::new(Beds::default()))
    }
}

/// Runs a small specification in which the testbed gives this reply, and tells what came of it.
fn tried(row: &Value) -> Value {
    let to = row["to"].as_str().unwrap();
    let step = match to {
        "the end" => "Then $A isn't lit".to_string(),
        "$A is switched on" | "the label of $A is read" => format!("When {to}\n    Then $A is lit"),
        _ => format!("Then {to}"),
    };
    let text = format!("{USES}    Given a lamp -> $A\n    And a room -> $R\n    {step}\n");
    let mut server = Server::new(words());
    server.reply = Some(Reply {
        to_the_end: to == "the end",
        says: row["status"]
            .as_i64()
            .map(|status| (status, row["text"].as_str().unwrap().to_string())),
    });
    let outcome = answers_for(server, &text).outcomes.unwrap().remove(0);
    let result = match outcome.stopped.map(|s| s.why) {
        None => "passes",
        Some(Stop::NotSo(_)) => "isn't so",
        Some(Stop::Unanswered(_)) => "couldn't be answered",
        Some(Stop::Undone(_)) => "couldn't be done",
    };
    result.into()
}

impl Beds {
    fn get(&mut self, thing: &str) -> &mut (Json, Option<Ran>) {
        &mut self.0[thing.parse::<usize>().unwrap()]
    }
}

impl Scene for Beds {
    fn introduce(&mut self, _: &str, _: &str, with: &With) -> Result<String, String> {
        let words = match with.get("words") {
            Some(Part::Value(value)) => serde_json::to_value(value).unwrap(),
            _ => words(),
        };
        self.0.push((words, None));
        Ok((self.0.len() - 1).to_string())
    }

    fn act(&mut self, _: &str, pattern: &str, args: &[Part]) -> Result<Option<Part>, String> {
        match (pattern, args) {
            ("the vocabulary <str> is read -> <str>", [Part::Value(name)]) if name == "testbeds v0" => {
                Ok(Some(Part::Value(TESTBEDS.trim_end().into())))
            }
            ("<testbed> answers for: <str>", [Part::Thing(thing), Part::Value(Value::String(text))]) => {
                let (words, ran) = self.get(thing);
                *ran = Some(answers_for(Server::new(words.clone()), text));
                Ok(None)
            }
            ("each reply is tried: <seq> -> <seq>", [Part::Value(Value::Sequence(replies))]) => {
                Ok(Some(Part::Value(replies.iter().map(tried).collect::<Vec<_>>().into())))
            }
            _ => Err(format!("there is no action {pattern:?} with {args:?}")),
        }
    }

    fn read(&mut self, _: &str, _: &str, property: &str, thing: &str) -> Result<Part, String> {
        let ran = self.get(thing).1.as_ref().ok_or("it answered for nothing")?;
        let rows: Vec<Json> = match (property, &ran.outcomes) {
            ("calls", _) => ran.calls.clone(),
            ("results", Ok(outcomes)) => outcomes
                .iter()
                .map(|o| {
                    let result = o.stopped.as_ref().map_or("passes".to_string(), |s| s.why.to_string());
                    let at = o.stopped.as_ref().map(|s| &s.at);
                    json!({ "scenario": o.scenario, "result": result, "at": at })
                })
                .collect(),
            ("differences", Err(Refused::Different(all))) => all
                .iter()
                .map(|d| json!({ "vocabulary": d.vocabulary, "word": d.word, "only in": d.only_in }))
                .collect(),
            _ => return Err(format!("there are no {property}")),
        };
        Ok(Part::Value(yaml_serde::to_value(rows).unwrap()))
    }
}

fn specification() -> String {
    std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../openspec/specs/dialekt-http/spec.md"
    ))
    .unwrap()
}

#[test]
fn it_runs_its_own_specification() {
    let text = specification();
    let outcomes = run(&[&Testbeds, &Data], &text)
        .unwrap_or_else(|mistakes| panic!("{}", mistakes.iter().map(|m| format!("\n{m}")).collect::<String>()));
    let stopped = outcomes.iter().filter(|o| o.stopped.is_some());
    let stopped: String = stopped.map(|o| format!("\n{o}")).collect();
    assert!(stopped.is_empty(), "{stopped}");
    let headings = text.lines().filter(|l| l.starts_with("#### Scenario: ")).count();
    assert!(headings > 0);
    assert_eq!(outcomes.len(), headings);
}

#[test]
fn a_false_sentence_in_the_specification_fails() {
    let text = specification();
    let wrong = text.replacen("{so: true}", "{so: false}", 1);
    assert_ne!(wrong, text);
    let outcomes = run(&[&Testbeds, &Data], &wrong).unwrap();
    let stopped: Vec<_> = outcomes.iter().filter(|o| o.stopped.is_some()).collect();
    assert_eq!(stopped.len(), 1, "{stopped:?}");
    assert_eq!(stopped[0].scenario, "The five questions");
}
