//! dialekt runs its own specification, the features in dialekt/spec/dialekt.
//! The code behind the words of `dialekt v0` is here.
//! What dialekt can't notice about itself is in outside.rs.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use dialekt::{
    Code, Data, Flaw, Mistake, Module, Outcome, Part, Scene, Stop, Vocabulary, check, check_in, root, run, run_in,
    texts,
};
use yaml_serde::{Mapping, Value};

mod lamps;
use lamps::lamps;

const PAGE: &str = include_str!("../../../dialekt/dsl/dialekt.yaml");

/// The functions that `dialekt v0` calls: about specifications, vocabularies, mistakes and results.
fn itself() -> Code<Desk> {
    Code::new(PAGE, Desk::default)
        .introduces("add_vocabulary", |desk, args| {
            desk.add(&["text", "entries", "functions", "flaws"], args)
        })
        .reads("read_vocabulary", Desk::read_vocabulary)
        .introduces("add_specification", |desk, args| {
            desk.add(
                &[
                    "text",
                    "scenarios",
                    "openspec_text",
                    "mistakes",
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
            Ok(desk.paper(&args[0])?.mistakes()?.is_empty() != args[1].so()?)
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
    mistakes: Option<Vec<Mistake>>,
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

/// Papers and folders are known by their numbers.
#[derive(Default)]
struct Desk(Vec<Paper>, Vec<Folder>);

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
        self.0.push(Paper {
            given,
            ..Default::default()
        });
        Ok((self.0.len() - 1).to_string())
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
        self.1.push(all);
        Ok((self.1.len() - 1).to_string())
    }

    fn folder(&self, thing: &Part) -> Result<&Folder, String> {
        let at = thing.text()?.parse::<usize>().ok();
        at.and_then(|i| self.1.get(i))
            .ok_or("there is no such folder".to_string())
    }

    fn paper(&mut self, thing: &Part) -> Result<&mut Paper, String> {
        let at = thing.text()?.parse::<usize>().ok();
        at.and_then(|i| self.0.get_mut(i))
            .ok_or("there is no such thing".to_string())
    }

    /// Those with a name of their own, which stands on a whole page.
    fn introduced(&self) -> Introduced {
        let pages = self.0.iter().filter_map(|p| p.vocabulary().ok());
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
                Ok(outcomes) => (paper.mistakes, paper.outcomes) = (Some(Vec::new()), Some(outcomes)),
                Err(mistakes) => paper.mistakes = Some(mistakes),
            }
        } else {
            let there: Vec<Vocabulary> = modules.iter().flat_map(|m| m.vocabularies()).collect();
            let read = match &root {
                Some(root) => check_in(root, &there, &text),
                None => check(&there, &text),
            };
            paper.mistakes = Some(read.err().unwrap_or_default());
        }
        Ok(())
    }

    fn runs_steps(&mut self, args: &[Part]) -> Result<bool, String> {
        let [thing, Part::Value(wanted)] = args else {
            return Err("a specification and a number belong here".to_string());
        };
        let paper = self.paper(thing)?;
        // One that is refused runs none.
        paper.mistakes()?;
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
            "mistakes" => {
                let columns = |m: &Mistake| {
                    [
                        ("at", text(&m.at)),
                        ("word", text(&m.word)),
                        ("cause", m.cause.to_string().into()),
                    ]
                };
                paper.mistakes()?.iter().map(|m| row(columns(m))).collect()
            }
            "lines" if !paper.mistakes()?.is_empty() => paper.mistakes()?.iter().map(|m| number(m.line)).collect(),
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
    Ok(Part::Value(
        yaml_serde::from_str(&found.text).map_err(|e| e.to_string())?,
    ))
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

    fn mistakes(&self) -> Result<&[Mistake], String> {
        self.mistakes.as_deref().ok_or("nobody has read it".to_string())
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

/// Runs one of its specifications. A run that leaves out scenarios would pass too, so they are counted in another way.
fn passes(path: &Path, scenario: &str) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let text = std::fs::read_to_string(root.join(path)).unwrap();
    let path = path.display();
    let outcomes = match run_in(&root, &[&itself(), &Data], &text) {
        Ok(outcomes) => outcomes,
        Err(mistakes) => panic!(
            "{path}{}",
            mistakes.iter().map(|m| format!("\n{m}")).collect::<String>()
        ),
    };
    let stopped = outcomes.iter().filter(|o| o.stopped.is_some());
    let stopped: String = stopped.map(|o| format!("\n{o}")).collect();
    assert!(stopped.is_empty(), "{path}{stopped}");
    let headings = text.lines().filter(|l| l.starts_with(scenario)).count();
    assert!(headings > 0);
    assert_eq!(outcomes.len(), headings, "{path}");
}

#[test]
fn it_runs_its_own_specification() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../dialekt/spec/dialekt");
    let files = std::fs::read_dir(folder).unwrap().map(|f| f.unwrap().path());
    let features: Vec<PathBuf> = files
        .filter(|f| f.extension().is_some_and(|e| e == "feature"))
        .collect();
    assert!(!features.is_empty());
    for feature in features {
        passes(&feature, "    Scenario: ");
    }
}

// Until openspec/ is gone, both are run.
#[test]
fn it_runs_what_it_came_from() {
    passes(Path::new("openspec/specs/dialekt/spec.md"), "#### Scenario: ");
}
