//! Reads the page in YAML that defines a language, and finds what is wrong with it.

use std::collections::{BTreeMap, BTreeSet};

use yaml_serde::{Mapping, Value};

use crate::inside::{Inside, Shape};
use crate::value::{self, shown};
use crate::vocabulary::{MARK, Part, is_identifier, is_property, topic, words};

/// What is wrong with a page, or between a page and its code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wrong {
    UnreadablePage,
    UnreadableName,
    UnreadableSentence,
    Missing,
    UnknownKey,
    UnknownType,
    TakenName,
    WrongArguments,
    MissingFunction,
    UnusedFunction,
    WrongFunction,
}

impl std::fmt::Display for Wrong {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(match self {
            Wrong::UnreadablePage => "unreadable page",
            Wrong::UnreadableName => "unreadable name",
            Wrong::UnreadableSentence => "unreadable sentence",
            Wrong::Missing => "missing",
            Wrong::UnknownKey => "unknown key",
            Wrong::UnknownType => "unknown type",
            Wrong::TakenName => "taken name",
            Wrong::WrongArguments => "wrong arguments",
            Wrong::MissingFunction => "missing function",
            Wrong::UnusedFunction => "unused function",
            Wrong::WrongFunction => "wrong function",
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flaw {
    /// The value, the kind or the sentence on the page, or an empty text.
    pub at: String,
    pub word: String,
    pub wrong: Wrong,
    /// What a person has to know beside that, or an empty text.
    pub why: String,
}

impl std::fmt::Display for Flaw {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let parts = [&self.at, &self.word, &self.wrong.to_string(), &self.why];
        let parts: Vec<&str> = parts
            .into_iter()
            .map(String::as_str)
            .filter(|p| !p.is_empty())
            .collect();
        f.write_str(&parts.join(": "))
    }
}

/// What a function is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    Introduces,
    Reads,
    Acts,
    Gives,
    Checks,
    Finds,
}

/// A function in the code, and the names of its arguments in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    pub function: String,
    pub args: Vec<String>,
}

#[derive(Debug)]
pub struct Kind {
    pub name: String,
    /// The type or the kind of each property.
    pub fields: BTreeMap<String, String>,
    /// What is in those that the page tells more about.
    pub inside: BTreeMap<String, Shape>,
    pub calls: Option<Call>,
    pub reads: Option<Call>,
}

#[derive(Debug)]
pub struct Sentence {
    pub text: String,
    pub says: Vec<Part>,
    /// The type or the kind of what it gives.
    pub gives: Option<String>,
    pub inside: Option<Shape>,
    pub function: String,
}

#[derive(Debug, Default)]
pub struct Page {
    pub name: String,
    pub version: String,
    pub kinds: Vec<Kind>,
    pub actions: Vec<Sentence>,
    pub checks: Vec<Sentence>,
    pub flaws: Vec<Flaw>,
    /// Each function that the page calls, with where and what for.
    pub called: Vec<(String, String, Sort)>,
    /// What each name under `values` stands for.
    values: BTreeMap<String, Shape>,
    /// The words of each choice under `values`, with what the function gets for them.
    choices: BTreeMap<String, Vec<(String, Value)>>,
    /// Each kind that the page uses, with where.
    used: Vec<(String, String)>,
}

const SECTIONS: [&str; 7] = ["language", "version", "about", "values", "kinds", "actions", "checks"];

pub fn read(text: &str) -> Page {
    let mut page = Page::default();
    let map = match value::parse(text) {
        Ok(Value::Mapping(map)) => map,
        Ok(_) => {
            page.flaw("", "", Wrong::UnreadablePage, "it isn't a map");
            return page;
        }
        Err(why) => {
            page.flaw("", "", Wrong::UnreadablePage, &why);
            return page;
        }
    };
    page.keys("", &map, &SECTIONS);
    page.name = page.text("", &map, "language");
    if map.contains_key("version") {
        page.version = page.text("", &map, "version");
    }
    page.text("", &map, "about");
    if !page.name.is_empty() && !is_identifier(&page.name) {
        let name = page.name.clone();
        page.flaw("", &name, Wrong::UnreadableName, "");
    }
    for (name, of) in page.section(&map, "values", &["name", "means", "type", "fields", "choice"]) {
        page.value(name, &of);
    }
    for (name, of) in page.section(&map, "kinds", &["name", "means", "fields", "calls", "reads"]) {
        page.kind(name, &of);
    }
    for (text, of) in page.section(&map, "actions", &["sentence", "takes", "gives", "means", "calls"]) {
        let sentence = page.sentence(&text, &of, false);
        page.actions.extend(sentence);
    }
    for (text, of) in page.section(&map, "checks", &["sentence", "takes", "means", "calls"]) {
        let sentence = page.sentence(&text, &of, true);
        page.checks.extend(sentence);
    }
    page
}

impl Page {
    /// All flaws, when nobody else brings a kind.
    pub fn alone(&self) -> Vec<Flaw> {
        let unknown = self
            .used
            .iter()
            .filter(|(_, kind)| !self.kinds.iter().any(|k| k.name == *kind));
        let unknown = unknown.map(|(at, kind)| Flaw {
            at: at.clone(),
            word: kind.clone(),
            wrong: Wrong::UnknownType,
            why: String::new(),
        });
        self.flaws.iter().cloned().chain(unknown).collect()
    }

    /// What doesn't agree with the functions that the code has. Not everybody knows what a function is for.
    pub fn compare(&self, code: &[(String, Option<Sort>)]) -> Vec<Flaw> {
        let flaw = |at: &str, word: &str, wrong, why: &str| Flaw {
            at: at.to_string(),
            word: word.to_string(),
            wrong,
            why: why.to_string(),
        };
        let mut flaws = Vec::new();
        for (at, function, sort) in &self.called {
            match code.iter().find(|(name, _)| name == function) {
                None => flaws.push(flaw(at, function, Wrong::MissingFunction, "")),
                Some((_, Some(is))) if is != sort => {
                    let why = format!("the page uses it as {sort:?}, and the code has it as {is:?}");
                    flaws.push(flaw(at, function, Wrong::WrongFunction, &why));
                }
                Some(_) => {}
            }
        }
        let unused = code
            .iter()
            .filter(|(name, _)| !self.called.iter().any(|c| c.1 == *name));
        flaws.extend(unused.map(|(name, _)| flaw("", name, Wrong::UnusedFunction, "")));
        flaws
    }

    fn flaw(&mut self, at: &str, word: &str, wrong: Wrong, why: &str) {
        self.flaws.push(Flaw {
            at: at.to_string(),
            word: word.to_string(),
            wrong,
            why: why.to_string(),
        });
    }

    fn keys(&mut self, at: &str, map: &Mapping, known: &[&str]) {
        for key in map.keys().map(shown).filter(|k| !known.contains(&k.as_str())) {
            self.flaw(at, &key, Wrong::UnknownKey, "");
        }
    }

    /// A text that has to be there.
    fn text(&mut self, at: &str, map: &Mapping, key: &str) -> String {
        let text = map.get(key).and_then(Value::as_str).unwrap_or_default().trim();
        if text.is_empty() {
            self.flaw(at, key, Wrong::Missing, "a text belongs here");
        }
        text.to_string()
    }

    /// The entries of a section, each with its keys. The first of those is what the entry is known by.
    fn section(&mut self, map: &Mapping, section: &str, known: &[&str]) -> Vec<(String, Mapping)> {
        let entries = match map.get(section) {
            None | Some(Value::Null) => return Vec::new(),
            Some(Value::Sequence(entries)) => entries,
            Some(_) => {
                let why = format!("a list belongs here, in which each entry has a {}", known[0]);
                self.flaw("", section, Wrong::UnreadablePage, &why);
                return Vec::new();
            }
        };
        let mut all: Vec<(String, Mapping)> = Vec::new();
        for of in entries {
            let of = of.as_mapping().cloned().unwrap_or_default();
            let at = self.text("", &of, known[0]);
            if at.is_empty() {
                continue;
            }
            if all.iter().any(|(other, _)| *other == at) {
                self.flaw(&at, &at, Wrong::TakenName, "it is there twice");
                continue;
            }
            self.keys(&at, &of, known);
            self.text(&at, &of, "means");
            all.push((at, of));
        }
        all
    }

    fn value(&mut self, name: String, of: &Mapping) {
        self.name(&name);
        if let Some(choice) = of.get("choice") {
            for key in ["type", "fields"].into_iter().filter(|k| of.contains_key(k)) {
                self.flaw(&name, key, Wrong::UnknownKey, "the choice says it already");
            }
            let words = self.words(&name, choice);
            self.choices.insert(name, words);
            return;
        }
        let shape = match of.get("fields") {
            Some(Value::Mapping(all)) => {
                let mut fields = BTreeMap::new();
                for (field, kind) in all {
                    let (field, kind) = (shown(field), shown(kind));
                    self.field(&name, &field);
                    let shape = self.shape(&name, &kind);
                    if shape.is_none() {
                        self.no_value(&name, &kind);
                    }
                    fields.insert(field, shape.unwrap_or_else(|| Shape::plain(&kind, &kind)));
                }
                if of.contains_key("type") {
                    self.flaw(&name, "type", Wrong::UnknownKey, "the fields say it already");
                }
                let (kind, inside) = ("map".to_string(), Inside::Fields(fields));
                Shape {
                    name: name.clone(),
                    kind,
                    inside,
                }
            }
            Some(_) => {
                self.flaw(&name, "fields", Wrong::UnreadablePage, "a map belongs here");
                return;
            }
            None => {
                let kind = self.text(&name, of, "type");
                let shape = self.shape(&name, &kind).filter(|_| !self.values.contains_key(&kind));
                if shape.is_none() && !kind.is_empty() {
                    self.flaw(&name, &kind, Wrong::UnknownType, "one of YAML's types belongs here");
                }
                let shape = shape.unwrap_or_else(|| Shape::plain(&kind, &kind));
                Shape {
                    name: name.clone(),
                    ..shape
                }
            }
        };
        self.values.insert(name, shape);
    }

    /// The words of a choice. One without a value stands for itself.
    fn words(&mut self, at: &str, choice: &Value) -> Vec<(String, Value)> {
        let all: Vec<(String, Value)> = match choice {
            Value::Null => Vec::new(),
            Value::Sequence(all) => all.iter().map(|word| (shown(word), word.clone())).collect(),
            Value::Mapping(all) => {
                let value = |word: &Value, value: &Value| if value.is_null() { word.clone() } else { value.clone() };
                all.iter().map(|(word, v)| (shown(word), value(word, v))).collect()
            }
            _ => {
                self.flaw(
                    at,
                    "choice",
                    Wrong::UnreadablePage,
                    "a list or a map of words belongs here",
                );
                return Vec::new();
            }
        };
        if all.is_empty() {
            self.flaw(at, "choice", Wrong::Missing, "it has no words");
        }
        for (i, (word, _)) in all.iter().enumerate() {
            if words(word).is_empty()
                || words(word)
                    .into_iter()
                    .any(|w| w.starts_with(['<', '"', ':']) || !plain(w))
            {
                self.flaw(at, word, Wrong::UnreadableName, "plain words belong here");
            } else if all[..i].iter().any(|(other, _)| other == word) {
                self.flaw(at, word, Wrong::TakenName, "it is there twice");
            }
        }
        all
    }

    /// What a type stands for: one of YAML's, or a value that stands further up. So none is inside itself. Nothing at
    /// all if it is neither, and then it can be a kind.
    fn shape(&mut self, at: &str, written: &str) -> Option<Shape> {
        if let Some(shape) = self.values.get(written) {
            return Some(shape.clone());
        }
        let plain = |kind| Some(Shape::plain(written, kind));
        match written
            .split_once('(')
            .map(|(kind, rest)| (kind, rest.strip_suffix(')')))
        {
            None if value::is_type(written) => {
                if ["seq", "map"].contains(&written) {
                    let why = format!("say what is in it, as in {written}(any)");
                    self.flaw(at, written, Wrong::UnknownType, &why);
                }
                plain(written)
            }
            Some((kind @ ("seq" | "map"), Some("any"))) => plain(kind),
            Some(("seq", Some(item))) => {
                if item.contains('(') {
                    let why = "a list or a map in a list gets a name of its own";
                    self.flaw(at, item, Wrong::UnknownType, why);
                    return plain("seq");
                }
                let shape = self.shape(at, item).filter(|_| item != "value");
                if shape.is_none() {
                    self.no_value(at, item);
                }
                Some(Shape {
                    inside: shape.map_or(Inside::Unknown, |s| Inside::Items(Box::new(s))),
                    ..Shape::plain(written, "seq")
                })
            }
            Some(("map", Some(_))) => {
                let why = "a map is map(any), or a value with fields";
                self.flaw(at, written, Wrong::UnknownType, why);
                plain("map")
            }
            _ => None,
        }
    }

    fn no_value(&mut self, at: &str, word: &str) {
        let why = "a type of YAML's or a value further up belongs here";
        self.flaw(at, word, Wrong::UnknownType, why);
    }

    fn field(&mut self, at: &str, field: &str) {
        if !is_property(field) {
            let why = "a field has letters, digits and _";
            self.flaw(at, field, Wrong::UnreadableName, why);
        }
    }

    /// Whether a value or a kind can have this name, so that it reads as plain words in a sentence.
    fn name(&mut self, name: &str) {
        if value::is_type(name) || name == "any" || self.values.contains_key(name) || self.choices.contains_key(name) {
            self.flaw(name, name, Wrong::TakenName, "");
        } else if !name.split(' ').all(is_identifier) || name.starts_with("new ") {
            self.flaw(name, name, Wrong::UnreadableName, "");
        }
    }

    /// The type of YAML's that is meant, or the kind, and what is in it if the page tells more.
    fn known(&mut self, at: &str, written: &str) -> (String, Option<Shape>) {
        let Some(shape) = self.shape(at, written) else {
            self.used.push((at.to_string(), written.to_string()));
            return (written.to_string(), None);
        };
        let tells = self.values.contains_key(written) || shape.inside != Inside::Unknown;
        (shape.kind.clone(), tells.then_some(shape))
    }

    fn kind(&mut self, name: String, of: &Mapping) {
        self.name(&name);
        let (mut fields, mut inside) = (BTreeMap::new(), BTreeMap::new());
        match of.get("fields") {
            None => {}
            Some(Value::Mapping(all)) => {
                for (field, kind) in all {
                    let (field, kind) = (shown(field), shown(kind));
                    self.field(&name, &field);
                    let (kind, shape) = self.known(&name, &kind);
                    inside.extend(shape.map(|s| (field.clone(), s)));
                    fields.insert(field, kind);
                }
            }
            Some(_) => self.flaw(&name, "fields", Wrong::UnreadablePage, "a map belongs here"),
        }
        let names = fields.keys().cloned().collect();
        let calls = of
            .get("calls")
            .and_then(|said| self.call(&name, said, names, Sort::Introduces));
        let names = BTreeSet::from([name.clone(), "field".to_string()]);
        let reads = of
            .get("reads")
            .and_then(|said| self.call(&name, said, names, Sort::Reads));
        self.kinds.push(Kind {
            name,
            fields,
            inside,
            calls,
            reads,
        });
    }

    /// Reads such as `lend(thing, person)`, in which each name has to stand once.
    fn call(&mut self, at: &str, said: &Value, names: BTreeSet<String>, sort: Sort) -> Option<Call> {
        let said = shown(said);
        let Some((function, args)) = said
            .split_once('(')
            .and_then(|(f, rest)| Some((f, rest.strip_suffix(')')?)))
            .filter(|(f, _)| is_property(f))
        else {
            self.flaw(
                at,
                &said,
                Wrong::WrongArguments,
                "a call belongs here: name(first, second)",
            );
            return None;
        };
        self.called.push((at.to_string(), function.to_string(), sort));
        let args: Vec<String> = args
            .split(',')
            .map(|a| a.trim().to_string())
            .filter(|_| !args.trim().is_empty())
            .collect();
        let before = self.flaws.len();
        for (i, arg) in args.iter().enumerate() {
            if !names.contains(arg) {
                self.flaw(at, arg, Wrong::WrongArguments, "nothing here has this name");
            } else if args[..i].contains(arg) {
                self.flaw(at, arg, Wrong::WrongArguments, "it is there twice");
            }
        }
        for name in names.iter().filter(|n| !args.contains(n)) {
            self.flaw(at, name, Wrong::WrongArguments, "the call leaves it out");
        }
        (self.flaws.len() == before).then(|| Call {
            function: function.to_string(),
            args,
        })
    }

    fn sentence(&mut self, text: &str, of: &Mapping, checks: bool) -> Option<Sentence> {
        let before = self.flaws.len();
        let block = of.get("takes").map(shown);
        let gives = of.get("gives").map(shown);
        let (gives, inside) = gives.map(|g| self.known(text, &g)).unzip();
        let inside = inside.flatten();
        if topic(text).is_some() {
            let why = "it begins as a step that names its vocabulary";
            self.flaw(text, "", Wrong::UnreadableSentence, why);
            return None;
        }
        let mut says = self.wording(text, text, block.as_deref())?;
        self.fits(text, &says, gives.is_some(), checks);
        if !of.contains_key("calls") {
            self.flaw(text, "calls", Wrong::Missing, "");
        }
        if self.flaws.len() > before {
            return None;
        }
        let sort = match (checks, says.iter().any(|(_, p)| is_new(p))) {
            (true, true) => Sort::Finds,
            (true, false) => Sort::Checks,
            (false, false) if gives.is_none() => Sort::Acts,
            _ => Sort::Gives,
        };
        // Such a function gives all that it finds, so whether that is wanted isn't its matter.
        let not_passed = |part: &Part| sort == Sort::Finds && is_so(part);
        let passed = says
            .iter()
            .filter(|(_, p)| matches!(p, Part::Place { .. } | Part::Choice { .. }) && !not_passed(p));
        let names = passed.map(|(name, _)| name.clone()).collect();
        let call = self.call(text, of.get("calls")?, names, sort)?;
        for (name, part) in &mut says {
            let at = call.args.iter().position(|a| a == name);
            match part {
                Part::Place { to, .. } => *to = at?,
                Part::Choice { to, .. } => *to = at,
                _ => {}
            }
        }
        let says: Vec<Part> = says.into_iter().map(|(_, part)| part).collect();
        Some(Sentence {
            text: text.to_string(),
            gives: gives.or_else(|| {
                says.iter().filter(|_| !checks).find_map(|p| match p {
                    Part::Place { kind, new: true, .. } => Some(kind.clone()),
                    _ => None,
                })
            }),
            inside,
            says,
            function: call.function,
        })
    }

    /// The parts of a sentence, and the name of each place.
    fn wording(&mut self, at: &str, text: &str, block: Option<&str>) -> Option<Vec<(String, Part)>> {
        let mut parts: Vec<(String, Part)> = Vec::new();
        let block_place = block.map(|b| format!("<{b}>"));
        let on_the_line = words(text).into_iter().map(|w| (w, false));
        let under_it = block_place
            .as_deref()
            .into_iter()
            .flat_map(|b| [(":", false), (b, true)]);
        for (i, (word, block)) in on_the_line.chain(under_it).enumerate() {
            let Some(place) = word.strip_prefix('<').and_then(|w| w.strip_suffix('>')) else {
                let last = block_place.is_some() && i == words(text).len();
                if word == ":" && !last || word != ":" && !plain(word) {
                    self.flaw(at, word, Wrong::UnreadableSentence, "it can't stand in a sentence");
                    return None;
                }
                parts.push((String::new(), Part::Word(word.to_string())));
                continue;
            };
            let (place, new) = place.strip_prefix("new ").map_or((place, false), |place| (place, true));
            let (name, kind) = place.split_once(':').unwrap_or((place, place));
            if !name.split(' ').all(is_identifier) {
                self.flaw(
                    at,
                    name,
                    Wrong::UnreadableName,
                    "a place has a name, as in <list:seq(any)>",
                );
            }
            let options = self.choices.get(kind).cloned();
            let (kind, inside) = match options {
                Some(_) => (kind.to_string(), None),
                None => self.known(at, kind),
            };
            let taken = |(n, p): &(String, Part)| n == name && !matches!(p, Part::Word(_));
            if parts.iter().any(taken) {
                let why = format!("name each place, as in <first:{kind}>");
                self.flaw(at, name, Wrong::TakenName, &why);
            }
            if let Some(options) = options {
                if block || new {
                    let why = "a choice stands in the sentence, and none is new";
                    self.flaw(at, name, Wrong::UnreadableSentence, why);
                }
                parts.push((name.to_string(), Part::Choice { to: None, options }));
                continue;
            }
            if block && (new || !value::is_type(&kind)) {
                self.flaw(at, name, Wrong::UnreadableSentence, "only a value stands in a block");
            }
            let part = Part::Place {
                kind,
                new,
                block,
                to: 0,
                inside,
            };
            parts.push((name.to_string(), part));
        }
        Some(parts)
    }

    /// Whether what is new in a sentence can be new there.
    fn fits(&mut self, at: &str, wording: &[(String, Part)], gives: bool, checks: bool) {
        let new: Vec<usize> = (0..wording.len()).filter(|i| is_new(&wording[*i].1)).collect();
        let Some(first) = new.first() else {
            return;
        };
        let value = |(_, p): &(String, Part)| matches!(p, Part::Place { kind, new: true, .. } if value::is_type(kind));
        let why = if wording.iter().any(value) {
            "only a thing is new, and a value is what an action gives"
        } else if new.len() > 1 {
            "it has more than one <new …>"
        } else if gives {
            "it gives something and introduces a thing"
        } else if checks && first + 1 != wording.len() {
            "a check finds a thing, and at its end"
        } else if checks && wording.iter().filter(|(_, p)| is_so(p)).count() > 1 {
            "a check that finds a thing has one choice of true and false"
        } else {
            return;
        };
        self.flaw(at, &wording[*first].0, Wrong::UnreadableSentence, why);
    }
}

pub fn is_new(part: &Part) -> bool {
    matches!(part, Part::Place { new: true, .. })
}

/// Whether it is a choice of true and false, and of nothing else.
fn is_so(part: &Part) -> bool {
    matches!(part, Part::Choice { options, .. } if options.iter().all(|(_, value)| value.is_bool()))
}

/// Whether a word can stand in a sentence as it is.
fn plain(word: &str) -> bool {
    !word.starts_with(MARK) && !word.contains(['[', ']', '|', '{', '}']) && word != "->"
}
