//! Lets dialekt ask a program in any language over HTTP. That program is a testbed: it stands beside the code that a
//! specification is about, and answers for the words of its domain.
//!
//! What it is asked, and what counts as an answer, is written in `openspec/specs/dialekt-http/spec.md`. Nothing is
//! decided here: whatever isn't a clear answer is an error.

mod client;

use client::ask;
use dialekt::{Module, Part, Scene, Vocabulary, With};
use serde_json::{Value as Json, json};

/// A module that asks a testbed. It has the vocabularies that a person approved, and never the testbed's own.
#[derive(Debug)]
pub struct Testbed {
    address: String,
    vocabularies: Vec<Vocabulary>,
}

/// Why nothing can be asked of a testbed.
#[derive(Debug, PartialEq, Eq)]
pub enum Refused {
    /// It didn't say which words it has.
    Unanswered(String),
    /// It has other words than those that were approved.
    Different(Vec<Difference>),
}

/// A word that only one side has: a kind, a property after its kind, or a pattern.
#[derive(Debug, PartialEq, Eq)]
pub struct Difference {
    /// With its version, such as "lamps v0".
    pub vocabulary: String,
    pub word: String,
    /// "the vocabulary" or "the testbed".
    pub only_in: &'static str,
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Refused::Unanswered(why) => f.write_str(why),
            Refused::Different(all) => {
                f.write_str("the testbed has other words than the vocabularies")?;
                all.iter()
                    .try_for_each(|d| write!(f, "\n  {}: only in {}: {}", d.vocabulary, d.only_in, d.word))
            }
        }
    }
}

impl Testbed {
    /// The only way to get one, so nothing is asked of a testbed whose words weren't compared. The address is a host
    /// and a port, such as "127.0.0.1:8080".
    pub fn connect(address: &str, vocabularies: Vec<Vocabulary>) -> Result<Testbed, Refused> {
        let answer = ask(address, "GET", "/", None).map_err(Refused::Unanswered)?;
        let mut different = Vec::new();
        for vocabulary in &vocabularies {
            let name = format!("{} {}", vocabulary.name, vocabulary.version);
            let mut there = match answer.get(&name) {
                Some(words) => texts(words).ok_or_else(|| {
                    Refused::Unanswered(format!(
                        "the testbed's words for {name} aren't a list of texts: {words}"
                    ))
                })?,
                None => Vec::new(),
            };
            let mut differs = |word: String, only_in| {
                different.push(Difference {
                    vocabulary: name.clone(),
                    word,
                    only_in,
                });
            };
            for word in vocabulary.words() {
                match there.iter().position(|w| *w == word) {
                    Some(at) => drop(there.remove(at)),
                    None => differs(word, "the vocabulary"),
                }
            }
            for word in there {
                differs(word, "the testbed");
            }
        }
        if different.is_empty() {
            Ok(Testbed {
                address: address.to_string(),
                vocabularies,
            })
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
        let answer = ask(&self.address, "POST", "/scenario", None)?;
        let id = text(only(&answer, "scenario")?)?;
        // It becomes a part of the path.
        if id.is_empty() || !id.chars().all(|c| c.is_ascii_graphic()) {
            return Err(format!("the testbed's scenario can't stand in a path: {id:?}"));
        }
        Ok(Box::new(Asked {
            address: self.address.clone(),
            path: format!("/scenario/{id}"),
        }))
    }
}

/// One scenario at a testbed.
struct Asked {
    address: String,
    path: String,
}

impl Asked {
    fn ask(&self, vocabulary: &str, mut body: Json) -> Result<Json, String> {
        body["vocabulary"] = vocabulary.into();
        ask(&self.address, "POST", &self.path, Some(&body))
    }
}

impl Scene for Asked {
    fn introduce(&mut self, vocabulary: &str, kind: &str, with: &With) -> Result<String, String> {
        let answer = self.ask(vocabulary, json!({ "new": kind, "with": properties(with) }))?;
        text(only(&answer, "thing")?)
    }

    fn act(&mut self, vocabulary: &str, pattern: &str, args: &[Part]) -> Result<Option<Part>, String> {
        let answer = self.ask(vocabulary, json!({ "do": pattern, "args": places(args) }))?;
        if answer.get("done").is_some() {
            done(&answer).map(|()| None)
        } else {
            given(&answer).map(Some)
        }
    }

    fn check(&mut self, vocabulary: &str, pattern: &str, args: &[Part]) -> Result<bool, String> {
        let answer = self.ask(vocabulary, json!({ "check": pattern, "args": places(args) }))?;
        let so = only(&answer, "so")?;
        so.as_bool()
            .ok_or_else(|| format!("the testbed answered neither yes nor no: {answer}"))
    }

    fn find(&mut self, vocabulary: &str, pattern: &str, args: &[Part], with: &With) -> Result<Vec<String>, String> {
        let body = json!({ "find": pattern, "args": places(args), "with": properties(with) });
        let answer = self.ask(vocabulary, body)?;
        texts(only(&answer, "things")?).ok_or_else(|| format!("the testbed gave no list of things: {answer}"))
    }

    fn read(&mut self, vocabulary: &str, kind: &str, property: &str, thing: &str) -> Result<Part, String> {
        given(&self.ask(vocabulary, json!({ "read": format!("{kind} {property}"), "of": thing }))?)
    }

    fn end(&mut self) -> Result<(), String> {
        done(&ask(&self.address, "DELETE", &self.path, None)?)
    }
}

// ---- What a testbed is told

fn places(args: &[Part]) -> Json {
    args.iter().map(place).collect()
}

fn place(part: &Part) -> Json {
    match part {
        Part::Value(value) => json!({ "value": value }),
        Part::Thing(thing) => json!({ "thing": thing }),
        Part::New(with) => json!({ "new": properties(with) }),
    }
}

fn properties(with: &With) -> Json {
    with.iter().map(|(name, part)| (name.clone(), place(part))).collect()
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

fn given(answer: &Json) -> Result<Part, String> {
    if answer.get("thing").is_some() {
        return text(only(answer, "thing")?).map(Part::Thing);
    }
    let value = yaml_serde::to_value(only(answer, "value")?);
    value.map(Part::Value).map_err(|e| e.to_string())
}

fn done(answer: &Json) -> Result<(), String> {
    match only(answer, "done")? {
        Json::Bool(true) => Ok(()),
        _ => Err(format!("the testbed isn't done: {answer}")),
    }
}
