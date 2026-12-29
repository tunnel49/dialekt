//! Reads vocabularies: kinds, and patterns with a place for each value. It decides what a sentence can look like.

use std::collections::BTreeMap;

use yaml_serde::Value;

use crate::inside::Shape;
use crate::page::{self, Call, Flaw, Page, Sentence, Sort, is_new};
use crate::value;

/// The mark that a name in a step begins with.
pub const MARK: char = '$';

/// The language of a domain, as a person reads and approves it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Vocabulary {
    /// The domain, such as "lamps". It is empty if the page can't be read.
    pub name: String,
    /// The version of the language, such as "v0".
    pub version: String,
    /// The page, in YAML, or an empty text if only the code is here.
    pub text: String,
    /// The functions that the code behind it has, as far as that is known here.
    pub functions: Option<Vec<(String, Option<Sort>)>>,
}

impl Vocabulary {
    pub fn new(page: &str) -> Vocabulary {
        let Page { name, version, .. } = page::read(page);
        Vocabulary {
            name,
            version,
            text: page.to_string(),
            functions: None,
        }
    }

    /// The name of a language whose page is a file in the repository, such as "lending". Only its code is here.
    pub fn without_page(called: &str) -> Vocabulary {
        let (name, version) = called.split_once(' ').unwrap_or((called, ""));
        Vocabulary {
            name: name.to_string(),
            version: version.to_string(),
            text: String::new(),
            functions: None,
        }
    }

    /// Its name and its version if it has one, such as "lamps v0".
    pub fn called(&self) -> String {
        format!("{} {}", self.name, self.version).trim_end().to_string()
    }

    /// What is wrong with it by itself, without another vocabulary.
    pub fn flaws(&self) -> Vec<Flaw> {
        let page = page::read(&self.text);
        [page.alone(), self.compare(&page)].concat()
    }

    fn compare(&self, page: &Page) -> Vec<Flaw> {
        self.functions.as_ref().map_or(Vec::new(), |f| page.compare(f))
    }

    /// Whether it can be used by itself, without another vocabulary. If not, says why.
    pub fn check(&self) -> Result<(), String> {
        let flaws = self.flaws();
        if !flaws.is_empty() {
            return Err(told(&flaws));
        }
        learn_all(&[Listed {
            vocabulary: 0,
            of: self,
            listed_as: "",
        }])
        .map(|_| ())
        .map_err(|r| r.to_string())
    }

    /// The functions that the page calls, each once and in its order. A module that answers from somewhere else can
    /// compare them with what is there.
    pub fn calls(&self) -> Vec<String> {
        let mut all = Vec::new();
        for (_, function, _) in page::read(&self.text).called {
            if !all.contains(&function) {
                all.push(function);
            }
        }
        all
    }
}

fn told(flaws: &[Flaw]) -> String {
    flaws.iter().map(Flaw::to_string).collect::<Vec<_>>().join("; ")
}

/// Why the vocabularies on a list can't be used together.
#[derive(Debug, PartialEq, Eq)]
pub enum Refused {
    UnknownKind(String),
    Clash(String),
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Refused::UnknownKind(kind) => write!(f, "nobody brings the kind {kind:?}"),
            Refused::Clash(why) => f.write_str(why),
        }
    }
}

fn clash<T>(why: String) -> Result<T, Refused> {
    Err(Refused::Clash(why))
}

/// A part of a pattern.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Part {
    Word(String),
    /// A place for a kind or a type. A new one introduces what it names, and a block stands under the step.
    Place {
        kind: String,
        new: bool,
        block: bool,
        /// Which argument of the function it is, from 0 on.
        to: usize,
        /// What the page says about the value.
        inside: Option<Shape>,
    },
    /// A place for one of some words, each with what the function gets for it. A check that finds a thing doesn't pass a
    /// choice of true and false on: `to` is empty then.
    Choice {
        to: Option<usize>,
        options: Vec<(String, Value)>,
    },
    /// One of those words.
    Chosen {
        to: Option<usize>,
        word: String,
        value: Value,
    },
    /// The name that a step gives to its result.
    Named,
    /// The properties of the new thing, as a block under the step.
    Properties,
}

#[derive(Debug)]
pub struct Pattern {
    /// Which vocabulary brings it, by its number.
    pub vocabulary: usize,
    /// As the page has it.
    pub text: String,
    /// What answers for it.
    pub function: String,
    pub says: Vec<Part>,
    /// The type or the kind of the result that an action gives.
    pub gives: Option<String>,
    /// What is in that.
    pub inside: Option<Shape>,
}

#[derive(Clone, Debug)]
pub struct Kind {
    /// Which vocabulary brings it, by its number.
    pub vocabulary: usize,
    /// The type or the kind of each property.
    pub properties: BTreeMap<String, String>,
    /// What is in some of them.
    pub inside: BTreeMap<String, Shape>,
    /// Introduces a thing of this kind from its properties.
    pub calls: Option<Call>,
    /// Reads a property.
    pub reads: Option<Call>,
}

/// Kinds by their names. One of a vocabulary listed "as theatre" is "theatre/lamp" here, and "lamp" in a sentence.
pub type Kinds = BTreeMap<String, Kind>;

/// All that a step can say: the words of the vocabularies listed without a name, or of one that is listed under one.
#[derive(Debug, Default)]
pub struct Language {
    /// The kinds that its patterns can use.
    pub kinds: Kinds,
    /// The names of those that it brings itself, and so can introduce.
    pub own: Vec<String>,
    /// The kinds of the whole list, since a step can read a property of any thing.
    pub seen: Kinds,
    pub actions: Vec<Pattern>,
    pub checks: Vec<Pattern>,
}

/// The kind as a sentence writes it.
pub fn bare(kind: &str) -> &str {
    kind.split_once('/').map_or(kind, |(_, k)| k)
}

pub fn article(kind: &str) -> &'static str {
    if kind.starts_with(['a', 'e', 'i', 'o', 'u']) {
        "an"
    } else {
        "a"
    }
}

/// Divides a step or a pattern into words. A place, a text in quotes, a name, a comma and a colon are words too.
pub fn words(text: &str) -> Vec<&str> {
    let (mut words, mut rest) = (Vec::new(), text.trim_start());
    while let Some(first) = rest.chars().next() {
        let whole = match first {
            '<' if rest.starts_with("<-") => Some(2),
            '<' => rest.find('>').map(|i| i + 1),
            '"' => end_of_quotes(rest),
            '{' => crate::map::end(rest),
            MARK => Some(1 + end_of_path(&rest[1..])),
            ',' | ':' => Some(1),
            _ => None,
        };
        let end = whole.unwrap_or_else(|| {
            let start = first.len_utf8();
            rest[start..]
                .find(|c: char| c.is_whitespace() || ",\":".contains(c))
                .map_or(rest.len(), |i| i + start)
        });
        words.push(&rest[..end]);
        rest = rest[end..].trim_start();
    }
    words
}

/// Where a path ends: a name, then dots with names and brackets with positions, as in `A.spot.lenses[0].size`.
pub fn end_of_path(text: &str) -> usize {
    let mut end = text.find(|c: char| !c.is_alphanumeric()).unwrap_or(text.len());
    while end > 0 {
        let rest = &text[end..];
        let more = if let Some(name) = rest.strip_prefix('.') {
            let length = name
                .find(|c: char| !(c.is_alphanumeric() || c == '_'))
                .unwrap_or(name.len());
            is_property(&name[..length]).then_some(1 + length)
        } else {
            let position = rest.strip_prefix('[').and_then(|r| r.split_once(']')).map(|(p, _)| p);
            let is_position =
                |p: &&str| *p == "0" || !p.is_empty() && !p.starts_with('0') && p.bytes().all(|b| b.is_ascii_digit());
            position.filter(is_position).map(|p| p.len() + 2)
        };
        match more {
            Some(more) => end += more,
            None => break,
        }
    }
    end
}

/// The parts of a path behind its name, in order: a name, or a position with its brackets.
pub fn parts_of_path(path: &str) -> impl Iterator<Item = &str> {
    path.split('.').flat_map(|part| {
        let (name, positions) = part.split_at(part.find('[').unwrap_or(part.len()));
        [name]
            .into_iter()
            .chain(positions.split_inclusive(']'))
            .filter(|p| !p.is_empty())
    })
}

/// Whether a property can have this name, so that it can stand behind a dot.
pub fn is_property(name: &str) -> bool {
    name.starts_with(|c: char| c.is_alphabetic() || c == '_') && name.chars().all(|c| c.is_alphanumeric() || c == '_')
}

/// Where a text in quotes ends, counted in bytes and with its quotes. A backslash takes the next character with it.
fn end_of_quotes(text: &str) -> Option<usize> {
    let mut chars = text.char_indices().skip(1);
    while let Some((i, c)) = chars.next() {
        match c {
            '\\' => drop(chars.next()),
            '"' => return Some(i + 1),
            _ => {}
        }
    }
    None
}

/// Whether a word can name a vocabulary: a letter, and then letters, digits, "-" and "_".
pub fn is_identifier(word: &str) -> bool {
    word.starts_with(char::is_alphabetic) && word.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_')
}

/// The name in `on theatre: ` at the beginning of a step, and the rest of the step.
pub fn topic(step: &str) -> Option<(&str, &str)> {
    let (name, rest) = step.strip_prefix("on ")?.split_once(':')?;
    is_identifier(name).then_some((name, rest.trim_start()))
}

pub struct Listed<'a> {
    /// The number that its patterns and kinds will carry.
    pub vocabulary: usize,
    pub of: &'a Vocabulary,
    /// The name behind "as", or an empty text.
    pub listed_as: &'a str,
}

/// Reads those without a name as one language, and each of the others as its own, by its name.
pub fn learn_all(listed: &[Listed]) -> Result<BTreeMap<String, Language>, Refused> {
    let plain: Vec<&Listed> = listed.iter().filter(|l| l.listed_as.is_empty()).collect();
    let first = learn(&plain, &Kinds::new())?;
    let mut seen = first.kinds.clone();
    let mut all = BTreeMap::new();
    for l in listed.iter().filter(|l| !l.listed_as.is_empty()) {
        let language = learn(&[l], &first.kinds)?;
        seen.extend(language.kinds.clone());
        all.insert(l.listed_as.to_string(), language);
    }
    all.insert(String::new(), first);
    for language in all.values_mut() {
        language.seen = seen.clone();
        crate::clash::check(language).map_err(Refused::Clash)?;
    }
    Ok(all)
}

fn learn(listed: &[&Listed], others: &Kinds) -> Result<Language, Refused> {
    let mut language = Language {
        kinds: others.clone(),
        ..Default::default()
    };
    let mut pages = Vec::new();
    let mut brought = Vec::new();
    for l in listed {
        let page = page::read(&l.of.text);
        let flaws = [&page.flaws[..], &l.of.compare(&page)].concat();
        if !flaws.is_empty() {
            return clash(format!("{} has flaws: {}", l.of.called(), told(&flaws)));
        }
        for k in &page.kinds {
            let kind = Kind {
                vocabulary: l.vocabulary,
                properties: k.fields.clone(),
                inside: k.inside.clone(),
                calls: k.calls.clone(),
                reads: k.reads.clone(),
            };
            let name = under(l.listed_as, &k.name);
            if language.kinds.insert(name.clone(), kind).is_some() {
                return clash(format!("the kind {:?} is there twice", k.name));
            }
            if k.calls.is_some() {
                language.own.push(name.clone());
            }
            brought.push(name);
        }
        pages.push((*l, page));
    }
    // A vocabulary can use a kind that stands further down or that another one brings, so the names come first.
    let names = language.kinds.clone();
    for name in &brought {
        for kind in language
            .kinds
            .get_mut(name)
            .into_iter()
            .flat_map(|k| k.properties.values_mut())
        {
            let listed_as = name.strip_suffix(bare(name)).unwrap_or_default().trim_end_matches('/');
            *kind = known(&names, listed_as, kind)?;
        }
    }
    for (l, page) in pages {
        for (sentences, patterns) in [
            (page.actions, &mut language.actions),
            (page.checks, &mut language.checks),
        ] {
            for sentence in sentences {
                patterns.push(pattern(&names, l, sentence)?);
            }
        }
    }
    Ok(language)
}

/// The sentence of a page, with the whole name of each kind.
fn pattern(kinds: &Kinds, listed: &Listed, sentence: Sentence) -> Result<Pattern, Refused> {
    let whole = |mut parts: Vec<Part>| {
        for part in &mut parts {
            if let Part::Place { kind, .. } = part {
                *kind = known(kinds, listed.listed_as, kind)?;
            }
        }
        Ok(parts)
    };
    Ok(Pattern {
        vocabulary: listed.vocabulary,
        text: sentence.text,
        function: sentence.function,
        inside: sentence.inside,
        says: whole(sentence.says)?,
        gives: sentence.gives.map(|g| known(kinds, listed.listed_as, &g)).transpose()?,
    })
}

fn under(listed_as: &str, name: &str) -> String {
    if listed_as.is_empty() {
        name.to_string()
    } else {
        format!("{listed_as}/{name}")
    }
}

/// The type, or the whole name of the kind, that a vocabulary means by a name.
fn known(kinds: &Kinds, listed_as: &str, name: &str) -> Result<String, Refused> {
    let own = under(listed_as, name);
    if value::is_type(name) || !kinds.contains_key(&own) && kinds.contains_key(name) {
        Ok(name.to_string())
    } else if kinds.contains_key(&own) {
        Ok(own)
    } else {
        Err(Refused::UnknownKind(name.to_string()))
    }
}

/// The pattern with each word of its choices.
fn chosen(says: &[Part]) -> Vec<Vec<Part>> {
    let mut all = vec![Vec::new()];
    for part in says {
        let parts = match part {
            Part::Choice { to, options } => options
                .iter()
                .map(|(word, value)| Part::Chosen {
                    to: *to,
                    word: word.clone(),
                    value: value.clone(),
                })
                .collect(),
            part => vec![part.clone()],
        };
        let longer = |way: Vec<Part>| {
            let with = parts.iter().map(move |part| [way.clone(), vec![part.clone()]].concat());
            with.collect::<Vec<_>>()
        };
        all = all.into_iter().flat_map(longer).collect();
    }
    all
}

/// Every form in which a step can say a pattern: with each word of a choice, with a name for what it gives, and with the
/// properties of a new thing as a block.
pub fn forms(says: &[Part], gives: bool) -> Vec<Vec<Part>> {
    chosen(says).iter().flat_map(|says| added(says, gives)).collect()
}

fn added(says: &[Part], gives: bool) -> Vec<Vec<Part>> {
    let new = says.iter().any(is_new);
    let colon = says.iter().any(|p| matches!(p, Part::Place { block: true, .. }));
    let mut all = vec![says.to_vec()];
    if new && !colon {
        let more = [Part::Word(":".to_string()), Part::Properties];
        all.push(says.iter().cloned().chain(more).collect());
    }
    if gives || new {
        for mut form in all.clone() {
            // What stands under the step comes after its last word.
            let under = matches!(form.last(), Some(Part::Properties | Part::Place { block: true, .. }));
            let at = form.len() - usize::from(under);
            form.splice(at..at, [Part::Word("->".to_string()), Part::Named]);
            all.push(form);
        }
    }
    all
}
