//! Reads a whole specification, and tells all its mistakes before anything runs.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use gherkin::Keyword;
use yaml_serde::{Mapping, Value};

use crate::openspec;
use crate::root;
use crate::step::{self, Form, Names, Node};
use crate::vocabulary::{Kinds, Language, Listed, MARK, Refused, is_identifier, learn_all, topic, words};
use crate::{Cause, Mistake, Vocabulary, value};

pub struct Step {
    pub line: usize,
    pub text: String,
    pub node: Node,
}

pub struct Scenario {
    pub tags: Vec<String>,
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
    /// The pages that it names by a path, numbered on from the last vocabulary there was. With each comes the number of
    /// the one that has its code.
    pub files: Vec<(usize, Vocabulary)>,
}

/// Where paths begin, or why nobody knows.
pub type Root = Result<PathBuf, String>;

/// Gives the text of a file that a specification names, by its path from the root.
pub type Files<'a> = dyn Fn(&str) -> Result<String, String> + 'a;

pub fn in_folder(root: &Root) -> impl Fn(&str) -> Result<String, String> {
    |path| root::read(root.as_ref().map_err(String::clone)?, path)
}

pub fn here() -> Root {
    root::root(None, &std::env::current_dir().map_err(|e| e.to_string())?)
}

/// Reads a specification and runs nothing. The vocabularies are those there are, and it lists the ones that it uses.
/// None of their functions are needed for this.
pub fn check(there: &[Vocabulary], text: &str) -> Result<(), Vec<Mistake>> {
    read(&in_folder(&here()), there, false, text).map(|_| ())
}

/// The same, with the root that is given.
pub fn check_in(root: &Path, there: &[Vocabulary], text: &str) -> Result<(), Vec<Mistake>> {
    read(&in_folder(&Ok(root.to_path_buf())), there, false, text).map(|_| ())
}

/// Whether it is to run too, for which each page needs its code.
pub fn read(files: &Files, there: &[Vocabulary], runs: bool, text: &str) -> Result<Specification, Vec<Mistake>> {
    as_gherkin(text)
        .and_then(|f| read_feature(files, there, runs, &f))
        .map_err(|mistakes| told(mistakes, text))
}

/// The scenarios of a feature in their order, without a look at its languages or its steps.
pub fn scenarios(text: &str) -> Result<Vec<gherkin::Scenario>, Vec<Mistake>> {
    let all = as_gherkin(text).and_then(|f| parse(&f)).and_then(|feature| {
        let groups = std::iter::once(feature.outside).chain(feature.rules);
        let all: Vec<_> = groups.flat_map(|group| group.scenarios).collect();
        if all.is_empty() {
            return Err(vec![no_scenario(feature.line)]);
        }
        Ok(all)
    });
    all.map_err(|mistakes| told(mistakes, text))
}

/// The files that a specification names, each once. There are none if it can't be read.
pub fn paths(text: &str) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    let Ok(text) = as_gherkin(text) else { return all };
    let Ok(feature) = parse(&text) else { return all };
    for u in uses(above(&feature, &text)).1 {
        if u.version.is_empty() && !all.iter().any(|path| path == u.name) {
            all.push(u.name.to_string());
        }
    }
    all
}

fn as_gherkin(text: &str) -> Result<String, Vec<Mistake>> {
    if openspec::is_openspec(text) {
        openspec::to_gherkin(text)
    } else {
        Ok(text.to_string())
    }
}

/// The mistakes in the order of their lines, one for each, with the text that they are about.
fn told(mut mistakes: Vec<Mistake>, text: &str) -> Vec<Mistake> {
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
}

fn parse(text: &str) -> Result<gherkin::Feature, Vec<Mistake>> {
    gherkin::parse(text).map_err(|mistakes| {
        let stray = |m: gherkin::Mistake| Mistake::new(Cause::StrayLine, "", m.why).on(m.line);
        mistakes.into_iter().map(stray).collect()
    })
}

/// The lines above the first background, scenario or rule.
fn above<'a>(feature: &gherkin::Feature, text: &'a str) -> impl Iterator<Item = &'a str> {
    text.lines().take(feature.first.map_or(usize::MAX, |first| first - 1))
}

fn no_scenario(line: usize) -> Mistake {
    Mistake::new(Cause::MissingCheck, "", "there is no scenario").on(line)
}

fn read_feature(files: &Files, there: &[Vocabulary], runs: bool, text: &str) -> Result<Specification, Vec<Mistake>> {
    let feature = parse(text)?;
    let (list, files) = find(files, there, runs, above(&feature, text))?;
    let all: Vec<&Vocabulary> = there.iter().chain(files.iter().map(|(_, page)| page)).collect();
    let (languages, uses) = languages(&all, &list)?;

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
        mistakes.push(no_scenario(feature.line));
    }
    if mistakes.is_empty() {
        Ok(Specification {
            scenarios,
            kinds: languages[""].seen.clone(),
            uses,
            files,
        })
    } else {
        Err(mistakes)
    }
}

// ---- The list of vocabularies

/// A line of the list, such as `stage v0 as theatre` or `/lend/lending.yaml`.
struct Use<'a> {
    line: usize,
    /// The name, or the path.
    name: &'a str,
    /// Empty behind a path.
    version: &'a str,
    /// The name behind "as", or an empty text.
    listed_as: &'a str,
}

/// The list: the line of "Uses:", and each vocabulary by its number and the name that it is listed under.
struct List {
    heading: usize,
    listed: Vec<(usize, String)>,
}

/// Finds the vocabularies on the list, and gives the pages among them that are files.
#[expect(clippy::type_complexity)]
fn find<'a>(
    texts: &Files,
    there: &[Vocabulary],
    runs: bool,
    above: impl Iterator<Item = &'a str>,
) -> Result<(List, Vec<(usize, Vocabulary)>), Vec<Mistake>> {
    let (heading, uses, mut mistakes) = uses(above);
    let (mut listed, mut files) = (Vec::new(), Vec::<(usize, Vocabulary)>::new());
    let mut names: Vec<String> = Vec::new();
    for u in &uses {
        // The name of a page is known only once it has been read.
        let ahead = match (u.listed_as, u.version) {
            ("", "") => None,
            ("", _) => Some(u.name.to_string()),
            (listed_as, _) => Some(listed_as.to_string()),
        };
        let mut is_new = |name: &str| {
            let taken = names.iter().any(|n| n == name);
            names.push(name.to_string());
            let mistake = || Mistake::new(Cause::TakenName, name, "this name is on the list already");
            if taken { Err(mistake()) } else { Ok(()) }
        };
        let found = ahead.iter().try_for_each(|name| is_new(name)).and_then(|()| {
            if !u.version.is_empty() {
                return brought(there, u);
            }
            let (code, page) = file(texts, there, runs, u.name)?;
            if ahead.is_none() {
                is_new(&page.name)?;
            }
            files.push((code, page));
            Ok(there.len() + files.len() - 1)
        });
        let number = match found {
            Ok(number) => number,
            Err(mistake) => {
                mistakes.push(mistake.on(u.line));
                continue;
            }
        };
        let page = there.get(number).unwrap_or_else(|| &files[number - there.len()].1);
        let same = |(i, _): &(usize, String)| {
            let other = there.get(*i).unwrap_or_else(|| &files[*i - there.len()].1);
            other.called() == page.called()
        };
        if u.version.is_empty() && listed.iter().any(same) {
            let why = format!(
                "two pages are called {}, and their code can't be told apart",
                page.called()
            );
            mistakes.push(Mistake::new(Cause::Clash, "", why).on(u.line));
        }
        listed.push((number, u.listed_as.to_string()));
    }
    if mistakes.is_empty() {
        Ok((List { heading, listed }, files))
    } else {
        Err(mistakes)
    }
}

/// The page that a path leads to, and the number of the vocabulary that has its code.
fn file(texts: &Files, there: &[Vocabulary], runs: bool, path: &str) -> Result<(usize, Vocabulary), Mistake> {
    let unknown = |why: String| Mistake::new(Cause::UnknownVocabulary, path, why);
    let mut page = Vocabulary::new(&texts(path).map_err(unknown)?);
    let flaws = page.flaws();
    if page.name.is_empty() {
        let why: Vec<String> = flaws.iter().map(ToString::to_string).collect();
        return Err(unknown(format!("{path} is no page of a language: {}", why.join("; "))));
    }
    let mut code = (0..there.len()).filter(|i| there[*i].called() == page.called());
    match (code.next(), code.next()) {
        (Some(_), Some(_)) => {
            let why = format!("two modules have code for {}", page.called());
            Err(Mistake::new(Cause::Clash, "", why))
        }
        (Some(code), None) => {
            page.functions = there[code].functions.clone();
            Ok((code, page))
        }
        (None, _) if runs => Err(unknown(format!("nobody has the code for {}", page.called()))),
        (None, _) => Ok((0, page)),
    }
}

/// The number of a vocabulary that a module brings with its page.
fn brought(there: &[Vocabulary], u: &Use) -> Result<usize, Mistake> {
    let mut same = (0..there.len())
        .filter(|i| there[*i].name == u.name && there[*i].version == u.version && !there[*i].text.is_empty());
    match (same.next(), same.next()) {
        (Some(number), None) => Ok(number),
        (Some(_), Some(_)) => {
            let why = format!("two modules bring the vocabulary {} {}", u.name, u.version);
            Err(Mistake::new(Cause::Clash, "", why))
        }
        (None, _) => {
            let word = if there.iter().any(|v| v.name == u.name && !v.text.is_empty()) {
                u.version
            } else {
                u.name
            };
            let mut why = format!("there is no vocabulary {} {}", u.name, u.version);
            for flaw in there.iter().filter(|v| v.name.is_empty()).flat_map(Vocabulary::flaws) {
                why += &format!("; one that is there has no name: {flaw}");
            }
            Err(Mistake::new(Cause::UnknownVocabulary, word, why))
        }
    }
}

/// Reads the vocabularies on the list, each language by the name it is listed under.
#[expect(clippy::type_complexity)]
fn languages(all: &[&Vocabulary], list: &List) -> Result<(BTreeMap<String, Language>, Vec<usize>), Vec<Mistake>> {
    let listed: Vec<Listed> = list
        .listed
        .iter()
        .map(|(vocabulary, listed_as)| Listed {
            vocabulary: *vocabulary,
            of: all[*vocabulary],
            listed_as,
        })
        .collect();
    let languages = learn_all(&listed).map_err(|refused| {
        let why = refused.to_string();
        let mistake = match refused {
            Refused::UnknownKind(kind) => Mistake::new(Cause::UnknownKind, &kind, why),
            Refused::Clash(_) => Mistake::new(Cause::Clash, "", why),
        };
        vec![mistake.on(list.heading)]
    })?;
    Ok((languages, listed.iter().map(|l| l.vocabulary).collect()))
}

/// Reads the lines under "Uses:" up to an empty one, and gives the line of "Uses:" too.
fn uses<'a>(above: impl Iterator<Item = &'a str>) -> (usize, Vec<Use<'a>>, Vec<Mistake>) {
    let (mut heading, mut on) = (0, false);
    let (mut list, mut mistakes) = (Vec::<Use>::new(), Vec::new());
    for (i, line) in above.map(str::trim).enumerate() {
        let line_number = i + 1;
        let mut stray = |why: &str| mistakes.push(Mistake::new(Cause::StrayLine, "", why).on(line_number));
        if let Some(rest) = line.strip_prefix("Uses:") {
            if heading > 0 || !rest.is_empty() {
                stray("\"Uses:\" stands once, and alone on its line");
            }
            (heading, on) = (line_number, true);
            continue;
        }
        on &= !line.is_empty();
        if !on {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        let (of, listed_as) = match parts[..] {
            [ref of @ .., "as", listed_as] if is_identifier(listed_as) => (of, listed_as),
            _ => (&parts[..], ""),
        };
        let (name, version) = match of {
            [name, version] if is_identifier(name) && is_version(version) => (*name, *version),
            [path] if root::is_path(path) => (*path, ""),
            _ => {
                stray(
                    "a vocabulary stands here with its version, as in \"lamps v0\", or by its path from the root, as in \
                     \"/words/lamps.yaml\"",
                );
                continue;
            }
        };
        list.push(Use {
            line: line_number,
            name,
            version,
            listed_as,
        });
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
        tags: scenario.tags.clone(),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_path_needs_a_root() {
        let nowhere = Err("there is no git root here".to_string());
        let with = |uses: &str| {
            let data = [Vocabulary::new(include_str!("../../../dialekt/dsl/data.yaml"))];
            let text = format!("Feature: x\n  Uses:\n    {uses}\n\nScenario: y\nThen 1 equals 1");
            read(&in_folder(&nowhere), &data, false, &text)
                .map(|_| ())
                .map_err(|m| m[0].why.clone())
        };
        assert_eq!(with("data v0"), Ok(()));
        assert_eq!(with("/dialekt/dsl/data.yaml"), nowhere.clone().map(|_: PathBuf| ()));
    }
}
