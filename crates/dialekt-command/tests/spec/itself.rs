//! The code behind the words of `dialekt v0`, which all specifications here are written in. This file has those about
//! specifications and vocabularies, and the other files beside it have the rest. What dialekt can't notice about itself
//! is in the tests of the crate `dialekt`.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use dialekt::{
    Code, Data, Error, Flaw, Module, Outcome, Part, Scene, Stop, Vocabulary, check, check_in, root, run, run_in, texts,
};
use yaml_serde::{Mapping, Value};

use crate::changes::changes;
use crate::features::features;
use crate::lamps::lamps;
use crate::tasks::{Repositories, tasks};
use crate::testbeds::{Beds, testbeds};

const PAGE: &str = include_str!("../../../../dialekt/dsl/dialekt.yaml");

/// All the functions that `dialekt v0` calls.
pub fn itself() -> Code<Desk> {
    testbeds(tasks(changes(features(specifications(Code::new(PAGE, Desk::default))))))
}

fn specifications(code: Code<Desk>) -> Code<Desk> {
    code.introduces("add_vocabulary", |desk, args| {
        desk.add(&["text", "entries", "functions", "flaws"], args)
    })
    .reads("read_vocabulary", Desk::read_vocabulary)
    .introduces("add_specification", |desk, args| {
        desk.add(
            &[
                "text",
                "scenarios",
                "openspec_text",
                "errors",
                "results",
                "shown_values",
                "lines",
            ],
            args,
        )
    })
    .reads("read_specification", Desk::read_specification)
    .gives("read_page", |_, args| read_page(args))
    .gives("read_pages", |_, args| read_pages(args))
    .acts("check", |desk, args| desk.open(&args[0], false, None))
    .acts("run", |desk, args| desk.open(&args[0], true, None))
    .introduces("add_folder", Desk::add_folder)
    .acts("check_in", |desk, args| desk.open(&args[0], false, Some(&args[1])))
    .acts("run_in", |desk, args| desk.open(&args[0], true, Some(&args[1])))
    .gives("find_root", |desk, args| {
        let folder = desk.folder(&args[1])?;
        folder.root_from(None, args[0].text()?)
    })
    .gives("give_root", |desk, args| {
        let folder = desk.folder(&args[2])?;
        folder.root_from(Some(args[0].text()?), args[1].text()?)
    })
    .checks("check_sound", |desk, args| {
        Ok(desk.paper(&args[0])?.vocabulary()?.check().is_ok() == args[1].so()?)
    })
    .checks("check_refused", |desk, args| {
        Ok(desk.paper(&args[0])?.errors()?.is_empty() != args[1].so()?)
    })
    .checks("check_passing", |desk, args| {
        let outcomes = desk.paper(&args[0])?.outcomes()?;
        Ok(outcomes.iter().all(|o| o.stopped.is_none()) == args[1].so()?)
    })
    .checks("runs_steps", Desk::runs_steps)
}

/// Above the scenarios of a specification that is given only by them.
const FEATURE: &str = "Feature: lamps\n  Uses:\n    data v0\n    lamps v0\n    rooms v0\n\n";

/// The vocabularies that a scenario has introduced. They can be read, and nobody answers for them.
struct Introduced(Vec<Vocabulary>);

impl Module for Introduced {
    fn vocabularies(&self) -> Vec<Vocabulary> {
        self.0.clone()
    }

    fn begin(&self) -> Result<Box<dyn Scene>, String> {
        Err("nobody answers for this vocabulary".to_string())
    }
}

/// A vocabulary or a specification, with the texts that it was given, and what came of it.
#[derive(Default)]
struct Paper {
    given: BTreeMap<&'static str, Value>,
    errors: Option<Vec<Error>>,
    outcomes: Option<Vec<Outcome>>,
}

/// A folder on the disk, which goes away with the scenario.
struct Folder {
    all: PathBuf,
    /// Where paths begin in it, or an empty text for the folder itself.
    root: String,
}

impl Folder {
    fn root(&self) -> PathBuf {
        self.all.join(&self.root)
    }

    fn root_from(&self, given: Option<&str>, at: &str) -> Result<Part, String> {
        let given = given.map(|g| self.all.join(g));
        let found = match root(given.as_deref(), &self.all.join(at)) {
            Ok(path) => {
                let inside = path.strip_prefix(&self.all).map_err(|e| e.to_string())?;
                ("path", Value::from(inside.display().to_string()))
            }
            Err(why) => ("reason", why.into()),
        };
        Ok(Part::Value(row([found])))
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.all);
    }
}

/// What a scenario has introduced. Everything is known by its number.
#[derive(Default)]
pub struct Desk {
    papers: Vec<Paper>,
    folders: Vec<Folder>,
    pub beds: Beds,
    pub repositories: Repositories,
}

impl Desk {
    fn add(&mut self, fields: &[&'static str], args: &[Part]) -> Result<String, String> {
        let mut given = BTreeMap::new();
        for (field, arg) in fields.iter().zip(args) {
            match arg {
                Part::Value(Value::Null) => {}
                Part::Value(value) => drop(given.insert(*field, value.clone())),
                _ => return Err(format!("{field} can't be given")),
            }
        }
        self.papers.push(Paper {
            given,
            ..Default::default()
        });
        Ok((self.papers.len() - 1).to_string())
    }

    fn add_folder(&mut self, args: &[Part]) -> Result<String, String> {
        static COUNT: AtomicUsize = AtomicUsize::new(0);
        let name = format!(
            "dialekt-{}-{}",
            std::process::id(),
            COUNT.fetch_add(1, Ordering::Relaxed)
        );
        let all = std::env::temp_dir().join(name);
        let told = |e: std::io::Error| e.to_string();
        std::fs::create_dir_all(&all).map_err(told)?;
        let all = Folder {
            all: all.canonicalize().map_err(told)?,
            root: args[2].text().unwrap_or_default().to_string(),
        };
        for (n, arg) in args.iter().take(2).enumerate() {
            let Part::Value(Value::Mapping(entries)) = arg else {
                continue;
            };
            for (path, text) in entries {
                let (Some(path), Some(text)) = (path.as_str(), text.as_str()) else {
                    return Err("a path and a text belong here".to_string());
                };
                let path = all.all.join(path);
                std::fs::create_dir_all(path.parent().unwrap()).map_err(told)?;
                if n == 0 {
                    std::fs::write(path, text).map_err(told)?;
                } else {
                    std::os::unix::fs::symlink(text, path).map_err(told)?;
                }
            }
        }
        self.folders.push(all);
        Ok((self.folders.len() - 1).to_string())
    }

    fn folder(&self, thing: &Part) -> Result<&Folder, String> {
        let at = thing.text()?.parse::<usize>().ok();
        at.and_then(|i| self.folders.get(i))
            .ok_or("there is no such folder".to_string())
    }

    fn paper(&mut self, thing: &Part) -> Result<&mut Paper, String> {
        let at = thing.text()?.parse::<usize>().ok();
        at.and_then(|i| self.papers.get_mut(i))
            .ok_or("there is no such thing".to_string())
    }

    /// Those with a name of their own, which stands on a whole page.
    fn introduced(&self) -> Introduced {
        let pages = self.papers.iter().filter_map(|p| p.vocabulary().ok());
        Introduced(pages.filter(|v| v.name != NAMELESS).collect())
    }

    /// Whether a specification is run or only read, and what came of it.
    fn open(&mut self, thing: &Part, runs: bool, folder: Option<&Part>) -> Result<(), String> {
        let root = folder.map(|f| self.folder(f).map(Folder::root)).transpose()?;
        let introduced = self.introduced();
        let (lamps, itself) = (lamps(), itself());
        let modules: [&dyn Module; 4] = [&lamps, &Data, &itself, &introduced];
        let paper = self.paper(thing)?;
        let text = match (
            paper.text("scenarios"),
            paper.text("text").or(paper.text("openspec_text")),
        ) {
            (Some(scenarios), _) => format!("{FEATURE}{scenarios}"),
            (None, Some(text)) => text.to_string(),
            (None, None) => return Err("the specification has no text".to_string()),
        };
        if runs {
            let ran = match &root {
                Some(root) => run_in(root, &modules, &text),
                None => run(&modules, &text),
            };
            match ran {
                Ok(outcomes) => (paper.errors, paper.outcomes) = (Some(Vec::new()), Some(outcomes)),
                Err(errors) => paper.errors = Some(errors),
            }
        } else {
            let there: Vec<Vocabulary> = modules.iter().flat_map(|m| m.vocabularies()).collect();
            let read = match &root {
                Some(root) => check_in(root, &there, &text),
                None => check(&there, &text),
            };
            paper.errors = Some(read.err().unwrap_or_default());
        }
        Ok(())
    }

    fn runs_steps(&mut self, args: &[Part]) -> Result<bool, String> {
        let [thing, Part::Value(wanted)] = args else {
            return Err("a specification and a number belong here".to_string());
        };
        let paper = self.paper(thing)?;
        // One that is refused runs none.
        paper.errors()?;
        let steps: usize = paper.outcomes.iter().flatten().map(|o| o.steps).sum();
        Ok(wanted.as_u64() == Some(steps as u64))
    }

    fn read_vocabulary(&mut self, args: &[Part]) -> Result<Part, String> {
        let [_, field] = texts(args)?;
        let paper = self.paper(&args[0])?;
        if field != "flaws" {
            return paper.read(field);
        }
        Ok(Part::Value(
            paper.vocabulary()?.flaws().iter().map(flaw).collect::<Vec<_>>().into(),
        ))
    }

    fn read_specification(&mut self, args: &[Part]) -> Result<Part, String> {
        let [_, field] = texts(args)?;
        let paper = self.paper(&args[0])?;
        let number = |line: usize| Value::from(line as u64);
        let rows: Vec<Value> = match field {
            "errors" => {
                let columns = |m: &Error| {
                    [
                        ("at", text(&m.at)),
                        ("word", text(&m.word)),
                        ("cause", m.cause.to_string().into()),
                    ]
                };
                paper.errors()?.iter().map(|m| row(columns(m))).collect()
            }
            "lines" if !paper.errors()?.is_empty() => paper.errors()?.iter().map(|m| number(m.line)).collect(),
            "lines" => paper
                .outcomes()?
                .iter()
                .filter_map(|o| Some(number(o.stopped.as_ref()?.line)))
                .collect(),
            "results" => {
                let columns = |o: &Outcome| {
                    let result = o.stopped.as_ref().map_or("passes".to_string(), |s| s.why.to_string());
                    let at = o.stopped.as_ref().map_or(Value::Null, |s| text(&s.at));
                    [("scenario", text(&o.scenario)), ("result", result.into()), ("at", at)]
                };
                paper.outcomes()?.iter().map(|o| row(columns(o))).collect()
            }
            "shown_values" => {
                let shown = |o: &Outcome| match &o.stopped.as_ref()?.why {
                    Stop::NotSo(values) => Some(row(values.clone())),
                    _ => None,
                };
                paper.outcomes()?.iter().filter_map(shown).collect()
            }
            _ => return paper.read(field),
        };
        Ok(Part::Value(rows.into()))
    }
}

/// Stands on a page of which a scenario only gives the entries.
const NAMELESS: &str = "x";

/// The page with these entries. If they can't be read, they are the page.
fn page(entries: &str) -> String {
    let Ok(Value::Mapping(mut page)) = yaml_serde::from_str(entries) else {
        return entries.to_string();
    };
    for (key, text) in [("language", NAMELESS), ("version", "v0"), ("about", "An example.")] {
        page.insert(key.into(), text.into());
    }
    yaml_serde::to_string(&page).unwrap()
}

fn read_page(args: &[Part]) -> Result<Part, String> {
    let [name] = texts(args)?;
    let all = [lamps().vocabularies(), Data.vocabularies(), itself().vocabularies()].concat();
    let found = all.iter().find(|v| v.called() == name).ok_or("it isn't there")?;
    Ok(Part::Value(found.text.trim_end().into()))
}

fn read_pages(args: &[Part]) -> Result<Part, String> {
    let [Part::Value(Value::Sequence(rows))] = args else {
        return Err("a list of pages belongs here".to_string());
    };
    let first = |row: &Value| {
        let entries = row["entries"].as_str().ok_or("a page has no entries")?;
        let flaws = Vocabulary::new(&page(entries)).flaws();
        Ok(flaw(flaws.first().ok_or_else(|| format!("{entries} has no flaw"))?))
    };
    let all: Result<Vec<Value>, String> = rows.iter().map(first).collect();
    all.map(|a| Part::Value(a.into()))
}

fn flaw(flaw: &Flaw) -> Value {
    row([
        ("at", text(&flaw.at)),
        ("word", text(&flaw.word)),
        ("flaw", flaw.wrong.to_string().into()),
    ])
}

fn text(text: &str) -> Value {
    if text.is_empty() { Value::Null } else { text.into() }
}

impl Paper {
    fn text(&self, field: &str) -> Option<&str> {
        self.given.get(field)?.as_str()
    }

    fn read(&self, field: &str) -> Result<Part, String> {
        let value = self.given.get(field).cloned();
        value.map(Part::Value).ok_or("it wasn't given".to_string())
    }

    fn vocabulary(&self) -> Result<Vocabulary, String> {
        let entries = self.text("entries").map(page);
        let page = entries.or(self
            .text("text")
            .filter(|t| t.contains("language:"))
            .map(str::to_string));
        let mut vocabulary = Vocabulary::new(&page.ok_or("it is no vocabulary")?);
        if let Some(functions) = self.given.get("functions").and_then(Value::as_sequence) {
            let names = functions.iter().filter_map(Value::as_str);
            vocabulary.functions = Some(names.map(|n| (n.to_string(), None)).collect());
        }
        Ok(vocabulary)
    }

    fn errors(&self) -> Result<&[Error], String> {
        self.errors.as_deref().ok_or("nobody has read it".to_string())
    }

    fn outcomes(&self) -> Result<&[Outcome], String> {
        self.outcomes
            .as_deref()
            .filter(|o| !o.is_empty())
            .ok_or("nothing ran".to_string())
    }
}

fn row(columns: impl IntoIterator<Item = (impl Into<String>, Value)>) -> Value {
    Value::Mapping(
        columns
            .into_iter()
            .map(|(name, value)| (name.into().into(), value))
            .collect::<Mapping>(),
    )
}
