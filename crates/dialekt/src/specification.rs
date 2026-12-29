//! Reads a whole specification, and tells all its mistakes before anything runs.

use std::collections::BTreeMap;

use gherkin::Keyword;
use yaml_serde::{Mapping, Value};

use crate::openspec;
use crate::step::{self, Form, Names, Node};
use crate::vocabulary::{Kinds, Language, Listed, MARK, Refused, is_identifier, learn_all, topic, words};
use crate::{Cause, Mistake, Vocabulary, value};

pub struct Step {
    pub line: usize,
    pub text: String,
    pub node: Node,
}

pub struct Scenario {
    pub line: usize,
    pub name: String,
    pub steps: Vec<Step>,
}

pub struct Specification {
    pub scenarios: Vec<Scenario>,
    /// The kinds of all the vocabularies on its list.
    pub kinds: Kinds,
    /// The numbers of the vocabularies on its list.
    pub uses: Vec<usize>,
}

/// Reads a specification and runs nothing. The vocabularies are those there are, and it lists the ones that it uses.
/// None of their functions are needed for this.
pub fn check(there: &[Vocabulary], text: &str) -> Result<(), Vec<Mistake>> {
    read(there, text).map(|_| ())
}

pub fn read(there: &[Vocabulary], text: &str) -> Result<Specification, Vec<Mistake>> {
    let feature = if openspec::is_openspec(text) {
        openspec::to_gherkin(text)
    } else {
        Ok(text.to_string())
    };
    feature.and_then(|f| read_feature(there, &f)).map_err(|mut mistakes| {
        mistakes.sort_by_key(|m| m.line);
        mistakes.dedup_by_key(|m| m.line);
        for m in mistakes.iter_mut().filter(|m| m.at.is_empty()) {
            m.at = text
                .lines()
                .nth(m.line.saturating_sub(1))
                .unwrap_or_default()
                .trim()
                .to_string();
        }
        mistakes
    })
}

fn read_feature(there: &[Vocabulary], text: &str) -> Result<Specification, Vec<Mistake>> {
    let feature = gherkin::parse(text).map_err(|mistakes| {
        let stray = |m: gherkin::Mistake| Mistake::new(Cause::StrayLine, "", m.why).on(m.line);
        mistakes.into_iter().map(stray).collect::<Vec<_>>()
    })?;
    let above = feature.first.map_or(usize::MAX, |first| first - 1);
    let (languages, uses) = languages(there, text.lines().take(above))?;

    let (mut scenarios, mut mistakes) = (Vec::new(), Vec::new());
    for (i, group) in std::iter::once(&feature.outside).chain(&feature.rules).enumerate() {
        let outer = feature.outside.background.iter().filter(|_| i > 0);
        let shared: Vec<&gherkin::Step> = outer.chain(&group.background).flatten().collect();
        for s in &group.scenarios {
            scenarios.push(scenario(
                &languages,
                s,
                shared.iter().copied().chain(&s.steps),
                &mut mistakes,
            ));
        }
    }
    if scenarios.is_empty() {
        mistakes.push(Mistake::new(Cause::MissingCheck, "", "there is no scenario").on(feature.line));
    }
    if mistakes.is_empty() {
        Ok(Specification {
            scenarios,
            kinds: languages[""].seen.clone(),
            uses,
        })
    } else {
        Err(mistakes)
    }
}

// ---- The list of vocabularies

/// A line of the list, such as `stage v0 as theatre`.
struct Use<'a> {
    line: usize,
    name: &'a str,
    version: &'a str,
    /// The name behind "as", or an empty text.
    listed_as: &'a str,
}

impl Use<'_> {
    /// The name that no other line of the list can have.
    fn called(&self) -> &str {
        if self.listed_as.is_empty() {
            self.name
        } else {
            self.listed_as
        }
    }
}

/// Finds the vocabularies on the list and reads them, each language by the name it is listed under.
#[expect(clippy::type_complexity)]
fn languages<'a>(
    there: &[Vocabulary],
    above: impl Iterator<Item = &'a str>,
) -> Result<(BTreeMap<String, Language>, Vec<usize>), Vec<Mistake>> {
    let (heading, list, mut mistakes) = uses(above);
    let mut listed = Vec::new();
    for u in &list {
        let mut same = (0..there.len()).filter(|i| there[*i].name == u.name && there[*i].version == u.version);
        match (same.next(), same.next()) {
            (Some(vocabulary), None) => {
                listed.push(Listed {
                    vocabulary,
                    of: &there[vocabulary],
                    listed_as: u.listed_as,
                });
            }
            (Some(_), Some(_)) => {
                let why = format!("two modules bring the vocabulary {} {}", u.name, u.version);
                mistakes.push(Mistake::new(Cause::Clash, "", why).on(u.line));
            }
            (None, _) => {
                let word = if there.iter().any(|v| v.name == u.name) {
                    u.version
                } else {
                    u.name
                };
                let mut why = format!("there is no vocabulary {} {}", u.name, u.version);
                for flaw in there.iter().filter(|v| v.name.is_empty()).flat_map(Vocabulary::flaws) {
                    why += &format!("; one that is there has no name: {flaw}");
                }
                mistakes.push(Mistake::new(Cause::UnknownVocabulary, word, why).on(u.line));
            }
        }
    }
    if !mistakes.is_empty() {
        return Err(mistakes);
    }
    let languages = learn_all(&listed).map_err(|refused| {
        let why = refused.to_string();
        let mistake = match refused {
            Refused::UnknownKind(kind) => Mistake::new(Cause::UnknownKind, &kind, why),
            Refused::Clash(_) => Mistake::new(Cause::Clash, "", why),
        };
        vec![mistake.on(heading)]
    })?;
    Ok((languages, listed.iter().map(|l| l.vocabulary).collect()))
}

/// Reads the lines under "Uses:" up to an empty one, and gives the line of "Uses:" too.
fn uses<'a>(above: impl Iterator<Item = &'a str>) -> (usize, Vec<Use<'a>>, Vec<Mistake>) {
    let (mut heading, mut on) = (0, false);
    let (mut list, mut mistakes) = (Vec::<Use>::new(), Vec::new());
    for (i, line) in above.map(str::trim).enumerate() {
        let line_number = i + 1;
        let mut mistake = |cause, word: &str, why: &str| mistakes.push(Mistake::new(cause, word, why).on(line_number));
        if let Some(rest) = line.strip_prefix("Uses:") {
            if heading > 0 || !rest.is_empty() {
                mistake(Cause::StrayLine, "", "\"Uses:\" stands once, and alone on its line");
            }
            (heading, on) = (line_number, true);
            continue;
        }
        on &= !line.is_empty();
        if !on {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        let (name, version, listed_as) = match parts[..] {
            [name, version] => (name, version, ""),
            [name, version, "as", listed_as] if is_identifier(listed_as) => (name, version, listed_as),
            _ => ("", "", ""),
        };
        if !is_identifier(name) || !is_version(version) {
            mistake(
                Cause::StrayLine,
                "",
                "a vocabulary stands here with its version, as in \"lamps v0\"",
            );
            continue;
        }
        let new = Use {
            line: line_number,
            name,
            version,
            listed_as,
        };
        if list.iter().any(|u| u.called() == new.called()) {
            mistake(Cause::TakenName, new.called(), "this name is on the list already");
            continue;
        }
        list.push(new);
    }
    (heading, list, mistakes)
}

/// Whether a word is a version as Kubernetes writes its own: v0, v1alpha1, v1beta1, v1.
fn is_version(word: &str) -> bool {
    let number = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    let Some(rest) = word.strip_prefix('v') else {
        return false;
    };
    match rest.split_once("alpha").or_else(|| rest.split_once("beta")) {
        Some((major, minor)) => number(major) && number(minor),
        None => number(rest),
    }
}

// ---- Scenarios and steps

fn scenario<'a>(
    languages: &BTreeMap<String, Language>,
    scenario: &gherkin::Scenario,
    steps: impl Iterator<Item = &'a gherkin::Step>,
    mistakes: &mut Vec<Mistake>,
) -> Scenario {
    let before = mistakes.len();
    let mut names = Names::new();
    // What a step with a mistake may have given: a later step that points at it isn't told.
    let mut unsure: Vec<&str> = Vec::new();
    let mut read = Vec::new();
    for s in steps {
        match step(languages, s, &mut names) {
            Ok(node) => read.push(Step {
                line: s.line,
                text: s.text.clone(),
                node,
            }),
            Err(m) => {
                if m.cause != Cause::UnknownName || !unsure.contains(&m.word.as_str()) {
                    mistakes.push(Mistake {
                        line: s.line,
                        at: s.text.clone(),
                        ..m
                    });
                }
                unsure.extend(words(&s.text));
                // It may have given a result.
                unsure.push("$result");
                names.remove(RESULT);
            }
        }
    }
    let checks = read.iter().any(|s| !does_something(&s.node));
    if !checks && mistakes.len() == before {
        mistakes.push(Mistake::new(Cause::MissingCheck, "", "this scenario checks nothing").on(scenario.line));
    }
    Scenario {
        line: scenario.line,
        name: scenario.name.clone(),
        steps: read,
    }
}

/// The name that the latest result has.
pub const RESULT: &str = "result";

fn does_something(step: &Node) -> bool {
    matches!(step.form, Form::New | Form::Do)
}

fn step(languages: &BTreeMap<String, Language>, s: &gherkin::Step, names: &mut Names) -> Result<Node, Mistake> {
    let unreadable = |why: String| Mistake::new(Cause::UnreadableBlock, "", why);
    let block = match &s.block {
        Some(text) => Some(value::parse(text)),
        None if !s.table.is_empty() => Some(list(&s.table)),
        None => None,
    };
    let words = words(&s.text);
    if let [.., "->", name, ":"] = words[..] {
        return Err(unreadable(format!(
            "the name stands after the colon, as in `: -> {name}`"
        )));
    }
    let sentence = match &words[..] {
        [sentence @ .., "->", _] => sentence,
        all => all,
    };
    if block.is_some() != (sentence.last() == Some(&":")) {
        return Err(unreadable(
            "a step has a colon after its sentence exactly when a block or a table is under it".to_string(),
        ));
    }
    let block = block.transpose().map_err(unreadable)?;
    let (listed_as, text) = topic(&s.text).unwrap_or(("", &s.text));
    let Some(language) = languages.get(listed_as) else {
        let why = format!("no vocabulary is listed as {listed_as}");
        return Err(Mistake::new(Cause::UnknownVocabulary, listed_as, why));
    };
    let node = step::read(language, text, block.as_ref(), names)?;
    if s.keyword == Keyword::Then && does_something(&node) {
        return Err(Mistake::new(
            Cause::StrayLine,
            "",
            "a step under Then checks something, and this one does something",
        ));
    }
    if !node.named.is_empty() {
        let word = format!("{MARK}{}", node.named);
        if node.named == RESULT || names.contains_key(&node.named) {
            return Err(Mistake::new(
                Cause::TakenName,
                &word,
                format!("the name {word} is given already"),
            ));
        }
        let found = node
            .args
            .last()
            .filter(|_| node.form == Form::Find)
            .map(|a| (&a.kind, None));
        let given = node.gives.as_ref().map(|g| (g, node.inside.clone()));
        names.extend(
            given
                .or(found)
                .map(|(kind, inside)| (node.named.clone(), (kind.clone(), inside))),
        );
    }
    if let Some(gives) = &node.gives {
        names.insert(RESULT.to_string(), (gives.clone(), node.inside.clone()));
    }
    Ok(node)
}

/// The YAML list that a table stands for. A line of dashes can stand under the names, and nowhere else.
fn list(rows: &[Vec<String>]) -> Result<Value, String> {
    let Some((names, rows)) = rows.split_first() else {
        return Ok(Value::Sequence(Vec::new()));
    };
    let is_dashes = |cell: &String| {
        let dashes = cell.strip_prefix(':').unwrap_or(cell);
        let dashes = dashes.strip_suffix(':').unwrap_or(dashes);
        dashes.len() >= 3 && dashes.bytes().all(|b| b == b'-')
    };
    let rows = rows
        .split_first()
        .filter(|(first, _)| first.iter().all(is_dashes))
        .map_or(rows, |(_, rest)| rest);
    let mut list = Vec::new();
    for row in rows {
        let mut map = Mapping::new();
        for (name, cell) in names.iter().zip(row) {
            let value = value::cell(cell).map_err(|why| format!("the cell {cell:?}: {why}"))?;
            if map.insert(name.as_str().into(), value).is_some() {
                return Err(format!("the table has {name:?} twice"));
            }
        }
        list.push(Value::Mapping(map));
    }
    Ok(Value::Sequence(list))
}
