//! dialekt runs its own specification, openspec/specs/dialekt/spec.md. The code behind the words of `dialekt v0` is here.
//! What dialekt can't notice about itself is in outside.rs.

use std::collections::BTreeMap;
use std::path::Path;

use dialekt::{Data, Mistake, Module, Outcome, Part, Scene, Stop, Vocabulary, With, check, run};
use yaml_serde::{Mapping, Value};

mod lamps;
use lamps::Lamps;

/// Brings `dialekt v0`: the words for specifications, vocabularies, mistakes and results.
struct Itself;

const TEXT: &str = "\
Kinds
  vocabulary: name <str>, version <str>, text <str>
  specification: text <str>, scenarios <str>, OpenSpec text <str>, mistakes <seq>, results <seq>, shown values <seq>, lines <seq>
Actions
  the vocabulary <str> is read as <new str>
  <specification> is read
  <specification> is run
Checks
  <vocabulary> [is | isn't] sound
  <specification> [is | isn't] refused
  <specification> [passes | doesn't pass]
  <specification> runs <int> steps
";

/// Above the scenarios of a specification that is given only by them.
const FEATURE: &str = "Feature: lamps\n  Uses:\n    data v0\n    lamps v0\n    rooms v0\n\n";

impl Module for Itself {
    fn vocabularies(&self) -> Vec<Vocabulary> {
        vec![Vocabulary::new("dialekt", "v0", TEXT)]
    }

    fn begin(&self) -> Result<Box<dyn Scene>, String> {
        Ok(Box::new(Desk::default()))
    }
}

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
    texts: BTreeMap<String, String>,
    mistakes: Option<Vec<Mistake>>,
    outcomes: Option<Vec<Outcome>>,
}

/// Each paper is known by its number.
#[derive(Default)]
struct Desk(Vec<Paper>);

impl Desk {
    fn paper(&mut self, thing: &str) -> Result<&mut Paper, String> {
        thing
            .parse::<usize>()
            .ok()
            .and_then(|i| self.0.get_mut(i))
            .ok_or("there is no such thing".to_string())
    }

    fn introduced(&self) -> Introduced {
        let vocabulary = |p: &Paper| {
            let [name, version, text] = ["name", "version", "text"].map(|t| p.texts.get(t));
            Some(Vocabulary::new(name?, version?, text?))
        };
        Introduced(self.0.iter().filter_map(vocabulary).collect())
    }

    /// Whether a specification is run or only read, and what came of it.
    fn open(&mut self, thing: &str, runs: bool) -> Result<(), String> {
        let introduced = self.introduced();
        let modules: [&dyn Module; 4] = [&Lamps, &Data, &Itself, &introduced];
        let paper = self.paper(thing)?;
        let text = match (
            paper.texts.get("scenarios"),
            paper.texts.get("text").or(paper.texts.get("OpenSpec text")),
        ) {
            (Some(scenarios), _) => format!("{FEATURE}{scenarios}"),
            (None, Some(text)) => text.clone(),
            (None, None) => return Err("the specification has no text".to_string()),
        };
        if runs {
            match run(&modules, &text) {
                Ok(outcomes) => (paper.mistakes, paper.outcomes) = (Some(Vec::new()), Some(outcomes)),
                Err(mistakes) => paper.mistakes = Some(mistakes),
            }
        } else {
            let there: Vec<Vocabulary> = modules.iter().flat_map(|m| m.vocabularies()).collect();
            paper.mistakes = Some(check(&there, &text).err().unwrap_or_default());
        }
        Ok(())
    }
}

impl Paper {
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

impl Scene for Desk {
    fn introduce(&mut self, _: &str, _: &str, with: &With) -> Result<String, String> {
        let text = |(name, part): (&String, &Part)| match part {
            Part::Value(Value::String(text)) => Ok((name.clone(), text.clone())),
            _ => Err(format!("{name} can't be given")),
        };
        self.0.push(Paper {
            texts: with.iter().map(text).collect::<Result<_, _>>()?,
            ..Default::default()
        });
        Ok((self.0.len() - 1).to_string())
    }

    fn act(&mut self, _: &str, pattern: &str, args: &[Part]) -> Result<Option<Part>, String> {
        match (pattern, args) {
            ("the vocabulary <str> is read as <new str>", [Part::Value(Value::String(name))]) => {
                let all = [Lamps.vocabularies(), Data.vocabularies(), Itself.vocabularies()].concat();
                let found = all
                    .iter()
                    .find(|v| format!("{} {}", v.name, v.version) == *name)
                    .ok_or("it isn't there")?;
                Ok(Some(Part::Value(found.text.trim_end().into())))
            }
            ("<specification> is read", [Part::Thing(thing)]) => self.open(thing, false).map(|()| None),
            ("<specification> is run", [Part::Thing(thing)]) => self.open(thing, true).map(|()| None),
            _ => Err(format!("there is no action {pattern:?} with {args:?}")),
        }
    }

    fn check(&mut self, _: &str, pattern: &str, args: &[Part]) -> Result<bool, String> {
        let Some(Part::Thing(thing)) = args.first() else {
            return Err("no thing is given".to_string());
        };
        let paper = self.paper(thing)?;
        match (pattern, args) {
            ("<vocabulary> [is | isn't] sound", _) => {
                let text = paper.texts.get("text").ok_or("the vocabulary has no text")?;
                Ok(Vocabulary::new("", "", text).check().is_ok())
            }
            ("<specification> [is | isn't] refused", _) => Ok(!paper.mistakes()?.is_empty()),
            ("<specification> [passes | doesn't pass]", _) => Ok(paper.outcomes()?.iter().all(|o| o.stopped.is_none())),
            ("<specification> runs <int> steps", [_, Part::Value(wanted)]) => {
                // One that is refused runs none.
                paper.mistakes()?;
                let steps: usize = paper.outcomes.iter().flatten().map(|o| o.steps).sum();
                Ok(wanted.as_u64() == Some(steps as u64))
            }
            _ => Err(format!("there is no check {pattern:?} with {args:?}")),
        }
    }

    fn read(&mut self, _: &str, _: &str, property: &str, thing: &str) -> Result<Part, String> {
        let paper = self.paper(thing)?;
        let number = |line: usize| Value::from(line as u64);
        let text = |text: &str| if text.is_empty() { Value::Null } else { text.into() };
        let rows: Vec<Value> = match property {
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
            "shown values" => {
                let shown = |o: &Outcome| match &o.stopped.as_ref()?.why {
                    Stop::NotSo(values) => Some(row(values.clone())),
                    _ => None,
                };
                paper.outcomes()?.iter().filter_map(shown).collect()
            }
            _ => {
                return paper
                    .texts
                    .get(property)
                    .map(|t| Part::Value(text(t)))
                    .ok_or("it wasn't given".to_string());
            }
        };
        Ok(Part::Value(rows.into()))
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

#[test]
fn it_runs_its_own_specification() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../openspec/specs/dialekt/spec.md");
    let text = std::fs::read_to_string(path).unwrap();
    let outcomes = match run(&[&Itself, &Data], &text) {
        Ok(outcomes) => outcomes,
        Err(mistakes) => panic!("{}", mistakes.iter().map(|m| format!("\n{m}")).collect::<String>()),
    };
    let stopped: String = outcomes
        .iter()
        .filter(|o| o.stopped.is_some())
        .map(|o| format!("\n{o}"))
        .collect();
    assert!(stopped.is_empty(), "{stopped}");
    // A run that leaves out scenarios would pass too, so they are counted in another way.
    let headings = text.lines().filter(|l| l.starts_with("#### Scenario: ")).count();
    assert!(headings > 0);
    assert_eq!(outcomes.len(), headings);
}
