//! Runs a specification that has been read. What its sentences do is up to the modules.

use std::collections::BTreeMap;
use std::path::Path;

use yaml_serde::Value;

use crate::inside::Shape;
use crate::specification::{self, Root, Scenario, Specification};
use crate::step::{Form, Node};
use crate::vocabulary::{Kinds, MARK, article, bare, parts_of_path};
use crate::{Mistake, Vocabulary, value};

/// What goes to a module and comes back from it.
#[derive(Clone, Debug, PartialEq)]
pub enum Part {
    /// A value of YAML's types that JSON can hold too.
    Value(Value),
    /// A thing, by the text that its module chose for it.
    Thing(String),
    /// A thing that isn't there yet, with the properties that the step gives. A module only gets these.
    New(With),
}

impl Part {
    /// The text of a value, or the one that a thing is known by.
    pub fn text(&self) -> Result<&str, String> {
        match self {
            Part::Thing(text) | Part::Value(Value::String(text)) => Ok(text),
            other => Err(format!("a text belongs here, and not {other:?}")),
        }
    }

    /// The true or false that a choice such as `{is: true, isn't: false}` stands for.
    pub fn so(&self) -> Result<bool, String> {
        match self {
            Part::Value(Value::Bool(so)) => Ok(*so),
            other => Err(format!("true or false belongs here, and not {other:?}")),
        }
    }
}

/// The properties that a step gives. Those that it leaves out aren't here.
pub type With = BTreeMap<String, Part>;

/// Brings the vocabularies of a domain and answers for them. They know each other's things.
pub trait Module {
    fn vocabularies(&self) -> Vec<Vocabulary>;

    /// Begins a scenario, in which nothing is left from another one.
    fn begin(&self) -> Result<Box<dyn Scene>, String>;
}

/// Answers for a module in one scenario.
pub trait Scene {
    /// Calls a function of the vocabulary, such as "lamps v0", with its arguments in the order that the page gives. An
    /// error is never an answer: it stops the scenario.
    fn call(&mut self, vocabulary: &str, function: &str, args: &[Part]) -> Result<Answer, String>;

    /// Comes last, also after a step that stopped the scenario.
    fn end(&mut self) -> Result<(), String> {
        Ok(())
    }
}

/// What a function answers.
#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    /// It did something, and gives nothing.
    Done,
    /// What it gives or read, or the thing that it introduced.
    Given(Part),
    /// Whether the first wording of a check is so.
    So(bool),
    /// All the things that fit.
    Things(Vec<String>),
}

/// Why a scenario stopped.
#[derive(Clone, Debug, PartialEq)]
pub enum Stop {
    /// A check isn't so. With it comes the value of every name and property in the step.
    NotSo(Vec<(String, Value)>),
    /// A check couldn't be answered.
    Unanswered(String),
    /// Something couldn't be done.
    Undone(String),
}

impl std::fmt::Display for Stop {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Stop::NotSo(_) => f.write_str("isn't so"),
            Stop::Unanswered(why) => write!(f, "couldn't be answered: {why}"),
            Stop::Undone(why) => write!(f, "couldn't be done: {why}"),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stopped {
    pub line: usize,
    /// The text of the step without its keyword.
    pub at: String,
    pub why: Stop,
}

/// What came of a scenario. It passes if nothing stopped it.
#[derive(Clone, Debug, PartialEq)]
pub struct Outcome {
    pub scenario: String,
    pub line: usize,
    /// How many steps ran, the one that stopped it among them.
    pub steps: usize,
    pub stopped: Option<Stopped>,
}

impl std::fmt::Display for Outcome {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let Some(stopped) = &self.stopped else {
            return write!(f, "{}: passes", self.scenario);
        };
        write!(
            f,
            "{}: line {}: {}: {}",
            self.scenario, stopped.line, stopped.at, stopped.why
        )?;
        let Stop::NotSo(values) = &stopped.why else {
            return Ok(());
        };
        for (word, value) in values {
            let value = yaml_serde::to_string(value).map_err(|_| std::fmt::Error)?;
            let gap = if value.trim_end().contains('\n') { "\n" } else { " " };
            write!(f, "\n  {word}:{gap}{}", value.trim_end())?;
        }
        Ok(())
    }
}

/// Runs every scenario of a specification, or tells its mistakes and runs none.
/// The paths on its list begin at the git root of the current folder.
pub fn run(modules: &[&dyn Module], text: &str) -> Result<Vec<Outcome>, Vec<Mistake>> {
    run_from(&specification::here(), modules, text, |_, _| true)
}

/// The same, with the root that is given.
pub fn run_in(root: &Path, modules: &[&dyn Module], text: &str) -> Result<Vec<Outcome>, Vec<Mistake>> {
    run_only(root, modules, text, |_, _| true)
}

/// Runs only the scenarios that are wanted, by their name and their tags. A mistake in any of them is told all the same.
pub fn run_only(
    root: &Path,
    modules: &[&dyn Module],
    text: &str,
    wanted: impl FnMut(&str, &[String]) -> bool,
) -> Result<Vec<Outcome>, Vec<Mistake>> {
    run_from(&Ok(root.to_path_buf()), modules, text, wanted)
}

fn run_from(
    root: &Root,
    modules: &[&dyn Module],
    text: &str,
    mut wanted: impl FnMut(&str, &[String]) -> bool,
) -> Result<Vec<Outcome>, Vec<Mistake>> {
    let brought = modules
        .iter()
        .enumerate()
        .flat_map(|(i, m)| m.vocabularies().into_iter().map(move |v| (i, v)));
    let (mut owners, mut vocabularies): (Vec<usize>, Vec<Vocabulary>) = brought.unzip();
    let specification = specification::read(root, &vocabularies, true, text)?;
    for (code, page) in &specification.files {
        owners.push(owners[*code]);
        vocabularies.push(page.clone());
    }
    let stage = Stage {
        modules,
        owners,
        vocabularies,
        specification: &specification,
    };
    let all = specification.scenarios.iter().filter(|s| wanted(&s.name, &s.tags));
    Ok(all.map(|s| stage.run(s)).collect())
}

/// What all scenarios have in common.
struct Stage<'a> {
    modules: &'a [&'a dyn Module],
    /// For each vocabulary, the number of the module that brings it.
    owners: Vec<usize>,
    vocabularies: Vec<Vocabulary>,
    specification: &'a Specification,
}

impl Stage<'_> {
    fn run(&self, scenario: &Scenario) -> Outcome {
        let mut scenes = BTreeMap::new();
        for owner in self.specification.uses.iter().map(|v| self.owners[*v]) {
            scenes.entry(owner).or_insert_with(|| self.modules[owner].begin());
        }
        let mut running = Running {
            stage: self,
            kinds: &self.specification.kinds,
            scenes,
            names: BTreeMap::new(),
            shown: Vec::new(),
        };
        let (mut steps, mut stopped) = (0, None);
        for step in &scenario.steps {
            steps += 1;
            running.shown.clear();
            if let Err(why) = running.step(&step.node) {
                stopped = Some(Stopped {
                    line: step.line,
                    at: step.text.clone(),
                    why,
                });
                break;
            }
        }
        // Every scene ends, and the first reason why a scenario stopped is the one that is told.
        for why in running
            .scenes
            .values_mut()
            .flatten()
            .filter_map(|scene| scene.end().err())
        {
            let (line, at) = (scenario.line, "the end of the scenario".to_string());
            stopped.get_or_insert(Stopped {
                line,
                at,
                why: Stop::Undone(why),
            });
        }
        Outcome {
            scenario: scenario.name.clone(),
            line: scenario.line,
            steps,
            stopped,
        }
    }
}

/// What a name stands for.
#[derive(Clone, Debug)]
enum Held {
    Value(Value),
    Thing { kind: String, thing: String },
}

/// One scenario on its way.
struct Running<'a> {
    stage: &'a Stage<'a>,
    kinds: &'a Kinds,
    scenes: BTreeMap<usize, Result<Box<dyn Scene>, String>>,
    names: BTreeMap<String, Held>,
    /// The value of every name and property in the step.
    shown: Vec<(String, Value)>,
}

impl Running<'_> {
    fn step(&mut self, step: &Node) -> Result<(), Stop> {
        match step.form {
            Form::New => self.introduce(step).map_err(Stop::Undone),
            Form::Do => self.act(step).map_err(Stop::Undone),
            _ if self.is_so(step).map_err(Stop::Unanswered)? => Ok(()),
            _ => Err(Stop::NotSo(std::mem::take(&mut self.shown))),
        }
    }

    fn call(&mut self, vocabulary: usize, function: &str, args: &[Part]) -> Result<Answer, String> {
        let called = self.stage.vocabularies[vocabulary].called();
        match self.scenes.get_mut(&self.stage.owners[vocabulary]) {
            Some(Ok(scene)) => scene.call(&called, function, args),
            Some(Err(why)) => Err(why.clone()),
            None => Err(format!("{called} isn't on the list")),
        }
    }

    fn introduce(&mut self, step: &Node) -> Result<(), String> {
        let kinds = self.kinds;
        let call = kinds.get(&step.kind).and_then(|k| k.calls.as_ref());
        let call = call.ok_or_else(|| format!("nothing introduces a {}", bare(&step.kind)))?;
        let mut with = self.with(step)?;
        let given = |name| with.remove(name).unwrap_or(Part::Value(Value::Null));
        let args: Vec<Part> = call.args.iter().map(given).collect();
        match self.call(step.vocabulary, &call.function, &args)? {
            Answer::Given(Part::Thing(thing)) => {
                let kind = step.kind.clone();
                self.keep(step, Held::Thing { kind, thing });
                Ok(())
            }
            other => Err(format!("the module gave {other:?}, and not a thing")),
        }
    }

    fn act(&mut self, step: &Node) -> Result<(), String> {
        let args = self.args(&step.args)?;
        match (&step.gives, self.call(step.vocabulary, &step.name, &args)?) {
            (Some(gives), Answer::Given(given)) => self.keep(step, promised(gives, step.inside.as_ref(), given)?),
            (None, Answer::Done) => {}
            (Some(gives), other) => return Err(format!("the module gave {other:?}, and not a {}", bare(gives))),
            (None, other) => return Err(format!("the module gave {other:?}, and the page promises nothing")),
        }
        Ok(())
    }

    fn is_so(&mut self, step: &Node) -> Result<bool, String> {
        let args = self.args(&step.args)?;
        let answer = self.call(step.vocabulary, &step.name, &args)?;
        let (Form::Find | Form::FindNot, Some(new)) = (step.form, step.args.last()) else {
            return match answer {
                Answer::So(so) => Ok(so),
                other => Err(format!("the module gave {other:?}, and neither yes nor no")),
            };
        };
        let Answer::Things(found) = answer else {
            return Err(format!("the module gave {answer:?}, and not a list of things"));
        };
        if !step.named.is_empty() && found.len() > 1 {
            return Err(format!("{} things fit {MARK}{}", found.len(), step.named));
        }
        let some = !found.is_empty();
        if let Some(thing) = found.into_iter().next() {
            self.keep(
                step,
                Held::Thing {
                    kind: new.kind.clone(),
                    thing,
                },
            );
        }
        Ok(some == (step.form == Form::Find))
    }

    /// Keeps what a step gives or finds under its name, and what it gives as the result too.
    fn keep(&mut self, step: &Node, held: Held) {
        if step.gives.is_some() {
            self.names.insert(specification::RESULT.to_string(), held.clone());
        }
        if !step.named.is_empty() {
            self.names.insert(step.named.clone(), held);
        }
    }

    /// The arguments in the order of the function, which can be another one than the sentence has.
    fn args(&mut self, args: &[Node]) -> Result<Vec<Part>, String> {
        let mut all = Vec::new();
        for arg in args {
            all.push((arg.to, self.part(arg)?));
        }
        all.sort_by_key(|(to, _)| *to);
        Ok(all.into_iter().map(|(_, part)| part).collect())
    }

    fn with(&mut self, new: &Node) -> Result<With, String> {
        let mut with = With::new();
        for property in &new.args {
            for given in &property.args {
                with.insert(property.name.clone(), self.part(given)?);
            }
        }
        Ok(with)
    }

    fn part(&mut self, node: &Node) -> Result<Part, String> {
        let nobody = || format!("nobody gave the name {MARK}{}", node.name);
        let (held, word) = match node.form {
            Form::New => return Ok(Part::New(self.with(node)?)),
            Form::Of => {
                let name = &node.args.first().ok_or("a property without a name")?.name;
                let mut held = self.names.get(name).cloned().ok_or_else(nobody)?;
                let mut word = format!("{MARK}{name}");
                for property in parts_of_path(&node.name) {
                    held = self.property(&word, held, property)?;
                    let dot = if property.starts_with('[') { "" } else { "." };
                    word = format!("{word}{dot}{property}");
                }
                (held, word)
            }
            _ => match &node.value {
                Some(value) => return Ok(Part::Value(as_place_wants(&node.kind, value.clone()))),
                None => (
                    self.names.get(&node.name).cloned().ok_or_else(nobody)?,
                    format!("{MARK}{}", node.name),
                ),
            },
        };
        match held {
            Held::Thing { thing, .. } => Ok(Part::Thing(thing)),
            Held::Value(value) => {
                // The type of what a map holds wasn't known before.
                let given = value::type_of(&value);
                if !value::takes(&node.kind, given) {
                    let wanted = bare(&node.kind);
                    return Err(format!(
                        "{word} is {} {given}, and {} {wanted} belongs here",
                        article(given),
                        article(wanted)
                    ));
                }
                if let Some(shape) = &node.inside {
                    shape
                        .check(&value, "")
                        .map_err(|(_, _, why)| format!("{word} doesn't fit: {why}"))?;
                }
                if !self.shown.iter().any(|(w, _)| *w == word) {
                    self.shown.push((word, value.clone()));
                }
                Ok(Part::Value(as_place_wants(&node.kind, value)))
            }
        }
    }

    fn property(&mut self, word: &str, of: Held, property: &str) -> Result<Held, String> {
        let (kind, thing) = match of {
            Held::Thing { kind, thing } => (kind, thing),
            Held::Value(value) => {
                let position = property.strip_prefix('[').and_then(|p| p.strip_suffix(']'));
                let inside = match position {
                    Some(at) => at.parse::<usize>().ok().and_then(|at| value.as_sequence()?.get(at)),
                    None => value.as_mapping().and_then(|m| m.get(property)),
                };
                return inside
                    .cloned()
                    .map(Held::Value)
                    .ok_or_else(|| format!("{word} has no {property}"));
            }
        };
        let kinds = self.kinds;
        let known = kinds.get(&kind).and_then(|k| Some((k, k.properties.get(property)?)));
        let (k, wanted) = known.ok_or_else(|| format!("a {} has no {property}", bare(&kind)))?;
        let reads = || format!("nothing reads the {property} of a {}", bare(&kind));
        let call = k.reads.as_ref().ok_or_else(reads)?;
        let arg = |name: &String| match name.as_str() {
            "field" => Part::Value(property.into()),
            _ => Part::Thing(thing.clone()),
        };
        let args: Vec<Part> = call.args.iter().map(arg).collect();
        match self.call(k.vocabulary, &call.function, &args)? {
            Answer::Given(given) => promised(wanted, k.inside.get(property), given),
            other => Err(format!("the module gave {other:?}, and not a {}", bare(wanted))),
        }
    }
}

/// A `<number>` is one type to the function behind it, whether an int or a float was written.
fn as_place_wants(kind: &str, value: Value) -> Value {
    match value.as_f64() {
        Some(number) if kind == "number" => number.into(),
        _ => value,
    }
}

/// What a module gave, if it is of the type or the kind that its vocabulary promises.
fn promised(wanted: &str, inside: Option<&Shape>, given: Part) -> Result<Held, String> {
    if let Part::Value(value) = &given {
        value::fits_json(value).map_err(|why| format!("the module gave {why}"))?;
        if let Some(shape) = inside {
            shape
                .check(value, "")
                .map_err(|(_, _, why)| format!("the module gave something else than the page says: {why}"))?;
        }
    }
    match given {
        Part::Thing(thing) if !value::is_type(wanted) => Ok(Held::Thing {
            kind: wanted.to_string(),
            thing,
        }),
        // Most languages write 40.0 as 40 in JSON.
        Part::Value(Value::Number(n)) if wanted == "float" => Ok(Held::Value(
            n.as_f64().ok_or_else(|| format!("{n} isn't a float"))?.into(),
        )),
        Part::Value(value) if value::takes(wanted, value::type_of(&value)) => Ok(Held::Value(value)),
        other => Err(format!(
            "the module gave {other:?}, and the vocabulary promises a {}",
            bare(wanted)
        )),
    }
}
