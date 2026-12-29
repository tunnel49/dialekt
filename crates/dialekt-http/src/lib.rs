//! Lets dialekt ask a program in any language over HTTP. That program is a testbed: it stands beside the code that a
//! specification is about, and answers for the words of its domain.
//!
//! What it is asked, and what counts as an answer, is written in `dialekt/spec/testbeds/testbeds.feature`. Nothing is
//! decided here: whatever isn't a clear answer is an error. The same questions can travel in another way, on a [`Line`]
//! of its own.

mod client;

use std::rc::Rc;

pub use client::without_error;
use dialekt::{Answer, Module, Part, Scene, Vocabulary, With};
use serde_json::{Value as Json, json};

/// How a question gets to a testbed, and its answer back.
pub trait Line: std::fmt::Debug {
    /// Asks once. What the testbed tells as an error is one here.
    fn ask(&self, method: &str, path: &str, body: Option<&Json>) -> Result<Json, String>;
}

/// A host and a port, which are asked over HTTP.
#[derive(Debug)]
struct Address(String);

impl Line for Address {
    fn ask(&self, method: &str, path: &str, body: Option<&Json>) -> Result<Json, String> {
        client::ask(&self.0, method, path, body)
    }
}

/// A module that asks a testbed. It has the vocabularies that a person approved, and never the testbed's own.
#[derive(Debug)]
pub struct Testbed {
    line: Rc<dyn Line>,
    vocabularies: Vec<Vocabulary>,
}

/// Why nothing can be asked of a testbed.
#[derive(Debug, PartialEq, Eq)]
pub enum Refused {
    /// It didn't say which functions it has.
    Unanswered(String),
    /// It has other functions than the approved pages call.
    Different(Vec<Difference>),
}

/// A function that only one side has.
#[derive(Debug, PartialEq, Eq)]
pub struct Difference {
    /// With its version, such as "lamps v0".
    pub vocabulary: String,
    pub function: String,
    /// "the page" or "the testbed".
    pub only_in: &'static str,
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Refused::Unanswered(why) => f.write_str(why),
            Refused::Different(all) => {
                f.write_str("the testbed has other functions than the pages call")?;
                all.iter()
                    .try_for_each(|d| write!(f, "\n  {}: only in {}: {}", d.vocabulary, d.only_in, d.function))
            }
        }
    }
}

impl Testbed {
    /// The address is a host and a port, such as "127.0.0.1:8080".
    pub fn connect(address: &str, vocabularies: Vec<Vocabulary>) -> Result<Testbed, Refused> {
        Testbed::on(Rc::new(Address(address.to_string())), vocabularies)
    }

    /// The only way to get one, so nothing is asked of a testbed whose functions weren't compared.
    pub fn on(line: Rc<dyn Line>, vocabularies: Vec<Vocabulary>) -> Result<Testbed, Refused> {
        let answer = line.ask("GET", "/", None).map_err(Refused::Unanswered)?;
        let mut different = Vec::new();
        for vocabulary in &vocabularies {
            let name = vocabulary.called();
            let mut there = match answer.get(&name) {
                Some(functions) => texts(functions).ok_or_else(|| {
                    Refused::Unanswered(format!(
                        "the testbed's functions for {name} aren't a list of texts: {functions}"
                    ))
                })?,
                None => Vec::new(),
            };
            let mut differs = |function: String, only_in| {
                different.push(Difference {
                    vocabulary: name.clone(),
                    function,
                    only_in,
                });
            };
            for function in vocabulary.calls() {
                match there.iter().position(|f| *f == function) {
                    Some(at) => drop(there.remove(at)),
                    None => differs(function, "the page"),
                }
            }
            for function in there {
                differs(function, "the testbed");
            }
        }
        if different.is_empty() {
            Ok(Testbed { line, vocabularies })
        } else {
            Err(Refused::Different(different))
        }
    }
}

impl Module for Testbed {
    fn vocabularies(&self) -> Vec<Vocabulary> {
        self.vocabularies.clone()
    }

    fn begin(&self) -> Result<Box<dyn Scene>, String> {
        let answer = self.line.ask("POST", "/scenario", None)?;
        let id = text(only(&answer, "scenario")?)?;
        // It becomes a part of the path.
        if id.is_empty() || !id.chars().all(|c| c.is_ascii_graphic()) {
            return Err(format!("the testbed's scenario can't stand in a path: {id:?}"));
        }
        Ok(Box::new(Asked {
            line: Rc::clone(&self.line),
            path: format!("/scenario/{id}"),
        }))
    }
}

/// One scenario at a testbed.
struct Asked {
    line: Rc<dyn Line>,
    path: String,
}

impl Scene for Asked {
    fn call(&mut self, vocabulary: &str, function: &str, args: &[Part]) -> Result<Answer, String> {
        let args: Vec<Json> = args.iter().map(told).collect();
        let body = json!({ "vocabulary": vocabulary, "call": function, "args": args });
        let answer = self.line.ask("POST", &self.path, Some(&body))?;
        let kind = answer.as_object().and_then(|a| a.keys().next()).map(String::as_str);
        match kind {
            Some("done") => done(&answer).map(|()| Answer::Done),
            Some("thing") => text(only(&answer, "thing")?).map(|t| Answer::Given(Part::Thing(t))),
            Some("value") => {
                let value = yaml_serde::to_value(only(&answer, "value")?).map_err(|e| e.to_string())?;
                Ok(Answer::Given(Part::Value(value)))
            }
            Some("so") => match only(&answer, "so")?.as_bool() {
                Some(so) => Ok(Answer::So(so)),
                None => Err(format!("the testbed answered neither yes nor no: {answer}")),
            },
            Some("things") => texts(only(&answer, "things")?)
                .map(Answer::Things)
                .ok_or_else(|| format!("the testbed gave no list of things: {answer}")),
            _ => Err(format!("this is no answer: {answer}")),
        }
    }

    fn end(&mut self) -> Result<(), String> {
        done(&self.line.ask("DELETE", &self.path, None)?)
    }
}

// ---- What a testbed is told

fn told(part: &Part) -> Json {
    match part {
        Part::Value(value) => json!({ "value": value }),
        Part::Thing(thing) => json!({ "thing": thing }),
        Part::New(with) => json!({ "new": properties(with) }),
    }
}

fn properties(with: &With) -> Json {
    with.iter().map(|(name, part)| (name.clone(), told(part))).collect()
}

// ---- What it answers

/// What the question asks for, if the answer holds nothing beside it.
fn only<'a>(answer: &'a Json, what: &str) -> Result<&'a Json, String> {
    answer
        .as_object()
        .filter(|a| a.len() == 1)
        .and_then(|a| a.get(what))
        .ok_or_else(|| format!("the testbed should answer with {what:?} alone, and not with {answer}"))
}

fn text(answer: &Json) -> Result<String, String> {
    let text = answer.as_str().map(str::to_string);
    text.ok_or_else(|| format!("the testbed gave {answer}, which isn't a text"))
}

fn texts(answer: &Json) -> Option<Vec<String>> {
    answer
        .as_array()?
        .iter()
        .map(|t| t.as_str().map(str::to_string))
        .collect()
}

fn done(answer: &Json) -> Result<(), String> {
    match only(answer, "done")? {
        Json::Bool(true) => Ok(()),
        _ => Err(format!("the testbed isn't done: {answer}")),
    }
}
