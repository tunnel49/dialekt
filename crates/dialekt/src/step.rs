//! Reads one step: the one pattern that it fits, whatever its keyword.

use std::collections::{BTreeMap, BTreeSet};

use yaml_serde::Value;

use crate::value::{self, takes};
use crate::vocabulary::{Language, MARK, Part, article, bare, words};
use crate::{Cause, Mistake};

/// The kind or the type of everything that has a name in a scenario.
pub type Names = BTreeMap<String, String>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// A step that introduces a thing, or the place in one for something new.
    New,
    /// The name of a thing or a value.
    Named,
    /// A value that is written out.
    Value,
    /// A property of a thing, which is the only argument.
    Of,
    /// A property that is given to a new thing, with its value as the only argument.
    Property,
    Do,
    Is,
    IsNot,
    Find,
    FindNot,
}

/// A step, or a part of one.
#[derive(Clone, Debug)]
pub struct Node {
    pub form: Form,
    /// Which vocabulary answers for a step.
    pub vocabulary: usize,
    /// What its place asks for: a kind or a type.
    pub kind: String,
    /// The name without its mark, the property, or the pattern.
    pub name: String,
    pub args: Vec<Node>,
    pub value: Option<Value>,
}

impl Node {
    fn new(form: Form, kind: &str, name: &str) -> Node {
        let (kind, name) = (kind.to_string(), name.to_string());
        Node {
            form,
            vocabulary: 0,
            kind,
            name,
            args: Vec::new(),
            value: None,
        }
    }

    fn with(mut self, arg: Node) -> Node {
        self.args.push(arg);
        self
    }

    /// The word of the step that a mistake about this part names.
    fn word(&self) -> String {
        match self.form {
            Form::Named | Form::New => format!("{MARK}{}", self.name),
            Form::Of => self.args.first().map(Node::word).unwrap_or_default(),
            Form::Value => self.value.as_ref().map(value::shown).unwrap_or_default(),
            _ => String::new(),
        }
    }
}

/// Every way to read a part of the step, with the number of the word behind it.
type Ways = Vec<(Node, usize)>;

struct Reader<'a> {
    language: &'a Language,
    words: Vec<&'a str>,
    block: Option<&'a Value>,
    /// The first word that no pattern could go on with, and what could have stood there.
    far: usize,
    wanted: BTreeSet<String>,
}

impl Reader<'_> {
    fn miss(&mut self, at: usize, wanted: &str) {
        if at > self.far {
            self.far = at;
            self.wanted.clear();
        }
        if at == self.far {
            self.wanted.insert(wanted.to_string());
        }
    }

    /// The number of the word behind these words, if they stand here.
    fn says(&mut self, mut at: usize, text: &str) -> Option<usize> {
        for word in words(text) {
            if self.words.get(at) != Some(&word) {
                self.miss(at, word);
                return None;
            }
            at += 1;
        }
        Some(at)
    }

    fn name(&self, at: usize) -> Option<String> {
        self.words
            .get(at)?
            .strip_prefix(MARK)
            .filter(|n| !n.is_empty())
            .map(str::to_string)
    }

    /// A place for a block. It counts as one more word, so nothing can stand behind it.
    fn block(&mut self, kind: &str, at: usize) -> Ways {
        match self.block {
            Some(v) => {
                vec![(
                    Node {
                        value: Some(v.clone()),
                        ..Node::new(Form::Value, kind, "")
                    },
                    at + 1,
                )]
            }
            _ => {
                self.miss(at, &format!("a block with a {kind}"));
                Vec::new()
            }
        }
    }

    /// A place for a thing that is there, or for a value: written out, by its name or as a property of a thing.
    fn place(&mut self, kind: &str, at: usize) -> Ways {
        if value::is_type(kind) {
            if let Some(v) = self.words.get(at).and_then(|w| value::word(w)) {
                return vec![(
                    Node {
                        value: Some(v),
                        ..Node::new(Form::Value, kind, "")
                    },
                    at + 1,
                )];
            }
            self.miss(at, &format!("a {kind}"));
        }
        let mut ways = Ways::new();
        for property in self.language.properties() {
            let Some(after) = self.says(at, &format!("the {property} of")) else {
                continue;
            };
            match self.name(after) {
                Some(name) => {
                    let of = Node::new(Form::Of, kind, property).with(Node::new(Form::Named, "", &name));
                    ways.push((of, after + 1));
                }
                None => self.miss(after, "a name"),
            }
        }
        match self.name(at) {
            Some(name) => ways.push((Node::new(Form::Named, kind, &name), at + 1)),
            None => self.miss(at, &format!("the name of a {}", bare(kind))),
        }
        ways
    }

    /// The name of a new value, or a new thing: a lamp $A with watts 40 and label "Hall"
    fn introduction(&mut self, kind: &str, at: usize) -> Ways {
        if value::is_type(kind) {
            let Some(name) = self.name(at) else {
                self.miss(at, &format!("a name for the {kind}"));
                return Ways::new();
            };
            return vec![(Node::new(Form::New, kind, &name), at + 1)];
        }
        let Some(at) = self.says(at, &format!("{} {}", article(bare(kind)), bare(kind))) else {
            return Ways::new();
        };
        // A name behind it can be its own, or belong to what the pattern says next.
        let mut ways = vec![(Node::new(Form::New, kind, ""), at)];
        ways.extend(self.name(at).map(|name| (Node::new(Form::New, kind, &name), at + 1)));
        let mut with: Ways = Vec::new();
        for (node, at) in &ways {
            with.extend(self.says(*at, "with").map(|after| (node.clone(), after)));
        }
        while !with.is_empty() {
            let mut next = Ways::new();
            for (node, at) in with {
                for (node, at) in self.property(kind, &node, at) {
                    for separator in [",", "and"] {
                        next.extend(self.says(at, separator).map(|after| (node.clone(), after)));
                    }
                    ways.push((node, at));
                }
            }
            with = next;
        }
        ways
    }

    /// Gives a new thing one more property.
    fn property(&mut self, kind: &str, node: &Node, at: usize) -> Ways {
        let mut ways = Ways::new();
        let language = self.language;
        for (name, wanted) in &language.kinds[kind].properties {
            let Some(after) = self.says(at, name) else { continue };
            let mut values = self.place(wanted, after);
            if value::is_type(wanted)
                && let Some(after) = self.says(after, ":")
            {
                values.extend(self.block(wanted, after));
            }
            let given = |v| node.clone().with(Node::new(Form::Property, "", name).with(v));
            ways.extend(values.into_iter().map(|(v, at)| (given(v), at)));
        }
        ways
    }

    /// Every way to read the step as this pattern. Not all of them reach its end.
    fn pattern(&mut self, step: Node, pattern: &[Part]) -> Ways {
        let mut ways = vec![(step, 0)];
        for part in pattern {
            let mut next = Ways::new();
            for (node, at) in ways {
                let filled = match part {
                    Part::Word(word) => {
                        next.extend(self.says(at, word).map(|after| (node, after)));
                        continue;
                    }
                    Part::Place { kind, new: true, .. } => self.introduction(kind, at),
                    Part::Place { kind, block: true, .. } => self.block(kind, at),
                    Part::Place { kind, .. } => self.place(kind, at),
                };
                next.extend(filled.into_iter().map(|(arg, after)| (node.clone().with(arg), after)));
            }
            ways = next;
        }
        ways
    }

    fn all(&mut self) -> Ways {
        let language = self.language;
        let mut ways = Ways::new();
        for p in &language.actions {
            let step = Node {
                vocabulary: p.vocabulary,
                ..Node::new(Form::Do, "", &p.text)
            };
            ways.extend(self.pattern(step, &p.says));
        }
        for p in &language.checks {
            let finds = matches!(p.says.last(), Some(Part::Place { new: true, .. }));
            let (form, opposite) = if finds {
                (Form::Find, Form::FindNot)
            } else {
                (Form::Is, Form::IsNot)
            };
            for (form, says) in [(form, Some(&p.says)), (opposite, p.opposite.as_ref())] {
                let step = Node {
                    vocabulary: p.vocabulary,
                    ..Node::new(form, "", &p.text)
                };
                ways.extend(says.into_iter().flat_map(|says| self.pattern(step.clone(), says)));
            }
        }
        for kind in &language.own {
            let vocabulary = language.kinds[kind].vocabulary;
            ways.extend(
                self.introduction(kind, 0)
                    .into_iter()
                    .map(|(node, at)| (Node { vocabulary, ..node }, at)),
            );
        }
        ways
    }
}

/// Finds the one pattern that a step fits. The names come last: which clause it is never depends on them.
pub fn read(language: &Language, text: &str, block: Option<&Value>, names: &Names) -> Result<Node, Mistake> {
    let mut reader = Reader {
        language,
        words: words(text),
        block,
        far: 0,
        wanted: BTreeSet::new(),
    };
    let end = reader.words.len() + usize::from(block.is_some());
    let mut wrong = None;
    for (node, at) in reader.all() {
        if at < end {
            reader.miss(at, "the end");
            continue;
        }
        match check(language, &node, names).and_then(|()| one_type(language, &node, names)) {
            Ok(()) => return Ok(node),
            Err(mistake) => wrong = Some(mistake),
        }
    }
    Err(wrong.unwrap_or_else(|| {
        let word = reader.words.get(reader.far).copied();
        let word = word.map_or(if reader.far >= end { "the end" } else { "" }, |w| w.trim_matches('"'));
        let wanted: Vec<String> = reader.wanted.into_iter().collect();
        let before = reader.words[..reader.far.min(reader.words.len())].join(" ");
        Mistake::new(
            Cause::UnknownWord,
            word,
            format!("after {before:?} expected {}", wanted.join(" or ")),
        )
    }))
}

/// The type or the kind of what a part of a step stands for.
fn type_of<'a>(language: &'a Language, node: &Node, names: &'a Names) -> Result<&'a str, Mistake> {
    let word = node.word();
    let named = |name: &str| {
        let kind = names.get(name).map(String::as_str);
        kind.ok_or_else(|| Mistake::new(Cause::UnknownName, &word, format!("nobody gave the name {word}")))
    };
    match (&node.value, node.args.first()) {
        (Some(value), _) => Ok(value::type_of(value)),
        // A property is the only one of these with something in it: its thing.
        (None, Some(thing)) => {
            let kind = named(&thing.name)?;
            let property = language.seen.get(kind).and_then(|k| k.properties.get(&node.name));
            let why = || format!("a {} has no {}", bare(kind), node.name);
            property
                .map(String::as_str)
                .ok_or_else(|| Mistake::new(Cause::WrongKind, &word, why()))
        }
        _ => named(&node.name),
    }
}

/// Whether every name in a step belongs to something that its place takes, and every value has the right type.
fn check(language: &Language, node: &Node, names: &Names) -> Result<(), Mistake> {
    if let (Form::FindNot, Some(new)) = (node.form, node.args.last())
        && !new.name.is_empty()
    {
        return Err(Mistake::new(
            Cause::UnknownName,
            &new.word(),
            "this names something that isn't there",
        ));
    }
    if [Form::Named, Form::Value, Form::Of].contains(&node.form) {
        let given = type_of(language, node, names)?;
        // A kind can't be meant where a type is, not even by <value>.
        let is_value = node.value.is_some() || value::is_type(given);
        if given == node.kind || value::is_type(&node.kind) && is_value && takes(&node.kind, given) {
            return Ok(());
        }
        let why = format!("this is a {}, and a {} belongs here", bare(given), bare(&node.kind));
        return Err(Mistake::new(Cause::WrongKind, &node.word(), why));
    }
    node.args.iter().try_for_each(|a| check(language, a, names))
}

/// Every `<value>` of a pattern takes the same type. An int and a float are one type here.
fn one_type(language: &Language, step: &Node, names: &Names) -> Result<(), Mistake> {
    let mut before = None;
    for value in step.args.iter().filter(|a| a.kind == "value" && a.form != Form::New) {
        let given = type_of(language, value, names)?;
        let given = if takes("number", given) { "number" } else { given };
        if *before.get_or_insert(given) != given {
            let why = format!("one value is a {} and the other a {given}", before.unwrap_or_default());
            return Err(Mistake::new(Cause::WrongKind, &value.word(), why));
        }
    }
    Ok(())
}
