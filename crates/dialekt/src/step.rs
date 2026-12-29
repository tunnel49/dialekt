//! Reads one step: the one pattern that it fits, whatever its keyword.

use std::collections::{BTreeMap, BTreeSet};

use yaml_serde::Value;

use crate::inside::{Misfit, Shape};
use crate::map::{self, Given};
use crate::value::{self, takes};
use crate::vocabulary::{Language, MARK, Part, article, bare, forms, parts_of_path, words};
use crate::{Cause, Mistake};

/// The kind or the type of everything that has a name in a scenario, and what is in it.
pub type Names = BTreeMap<String, (String, Option<Shape>)>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// A step that introduces a thing, or the place in one for something new.
    New,
    /// The name of a thing or a value.
    Named,
    /// A value that is written out.
    Value,
    /// A word of a choice, with what the function gets for it.
    Chosen,
    /// What the dots behind a name lead to. The name is the only argument.
    Of,
    /// A property that is given to a new thing, with its value as the only argument.
    Property,
    Do,
    Is,
    Find,
    FindNot,
}

/// A step, or a part of one.
#[derive(Clone, Debug)]
pub struct Node {
    pub form: Form,
    /// The type or the kind of the result that a step leaves.
    pub gives: Option<String>,
    /// What is in that result, or in the value that a place takes.
    pub inside: Option<Shape>,
    /// The name that a step gives to what it gives or finds, or an empty text.
    pub named: String,
    /// What is wrong with the properties of a new thing.
    pub wrong: Option<Mistake>,
    /// Which vocabulary answers for a step.
    pub vocabulary: usize,
    /// What its place asks for: a kind or a type.
    pub kind: String,
    /// The name without its mark, the property, or the function that answers for a step.
    pub name: String,
    /// Which argument of the function it is.
    pub to: usize,
    pub args: Vec<Node>,
    pub value: Option<Value>,
}

impl Node {
    fn new(form: Form, kind: &str, name: &str) -> Node {
        let (kind, name) = (kind.to_string(), name.to_string());
        Node {
            form,
            gives: None,
            inside: None,
            named: String::new(),
            wrong: None,
            vocabulary: 0,
            kind,
            name,
            to: 0,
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
            Form::Of => format!("{}{}", self.args.first().map(Node::word).unwrap_or_default(), self.name),
            Form::Value => self.value.as_ref().map(value::shown).unwrap_or_default(),
            _ => String::new(),
        }
    }
}

/// What `$A` or `$A.spot.lens` stands for, without the mark.
fn held(kind: &str, path: &str) -> Node {
    match path.find(['.', '[']).map(|i| path.split_at(i)) {
        Some((name, rest)) => Node::new(Form::Of, kind, rest).with(Node::new(Form::Named, "", name)),
        None => Node::new(Form::Named, kind, path),
    }
}

/// The step with a word of a choice. If the function doesn't get that, it says whether a thing is looked for or not.
fn chosen(step: Node, to: Option<usize>, word: &str, value: &Value) -> Node {
    let Some(to) = to else {
        let form = if value.as_bool() == Some(false) {
            Form::FindNot
        } else {
            step.form
        };
        return Node { form, ..step };
    };
    // A new thing stands last in a check, so the word doesn't.
    step.with(Node {
        to,
        value: Some(value.clone()),
        ..Node::new(Form::Chosen, word, "")
    })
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
        match self.name(at) {
            Some(name) => ways.push((held(kind, &name), at + 1)),
            None => self.miss(at, &format!("the name of a {}", bare(kind))),
        }
        ways
    }

    /// A new thing: a lamp with {watts: 40, label: Hall}
    fn introduction(&mut self, kind: &str, at: usize) -> Ways {
        let Some(at) = self.says(at, &format!("{} {}", article(bare(kind)), bare(kind))) else {
            return Ways::new();
        };
        let thing = Node::new(Form::New, kind, "");
        let mut ways = vec![(thing.clone(), at)];
        if let Some(at) = self.says(at, "with") {
            match self.words.get(at).filter(|w| w.starts_with('{') && w.ends_with('}')) {
                Some(text) => ways.push((self.given(thing, map::read(text)), at + 1)),
                None => self.miss(at, "{"),
            }
        }
        ways
    }

    /// A new thing with these properties, or with what is wrong with them.
    fn given(&self, mut thing: Node, map: Result<Vec<(String, Given)>, map::Unreadable>) -> Node {
        let kind = &self.language.kinds[&thing.kind];
        let properties = &kind.properties;
        let map = match map {
            Ok(map) => map,
            Err(m) => {
                thing.wrong = Some(Mistake::new(Cause::UnreadableBlock, &m.word, m.why));
                return thing;
            }
        };
        for (name, given) in map {
            let Some(wanted) = properties.get(&name) else {
                let why = format!("a {} has no {name}", bare(&thing.kind));
                thing.wrong = Some(Mistake::new(Cause::UnknownWord, &name, why));
                return thing;
            };
            let inside = kind.inside.get(&name).cloned();
            let value = match given {
                Given::Name(name) => held(wanted, &name),
                Given::Value(value) => Node {
                    value: Some(value),
                    ..Node::new(Form::Value, wanted, "")
                },
            };
            thing
                .args
                .push(Node::new(Form::Property, "", &name).with(Node { inside, ..value }));
        }
        thing
    }

    /// Gives the new thing of a step the block as its properties, unless they stand on the line.
    fn properties(&mut self, mut step: Node, at: usize) -> Option<Node> {
        let new = step
            .args
            .iter()
            .position(|a| a.form == Form::New && a.args.is_empty() && a.wrong.is_none())?;
        let Some(block) = self.block else {
            self.miss(at, "a block with the properties");
            return None;
        };
        let thing = step.args.remove(new);
        let thing = match block {
            Value::Mapping(map) => {
                let given = map.iter().map(|(k, v)| (value::shown(k), Given::Value(v.clone())));
                self.given(thing, Ok(given.collect()))
            }
            _ => Node {
                wrong: Some(Mistake::new(
                    Cause::WrongKind,
                    "",
                    "a map with the properties belongs here",
                )),
                ..thing
            },
        };
        step.args.insert(new, thing);
        Some(step)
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
                    Part::Chosen { to, word, value } => {
                        if let Some(after) = self.says(at, word) {
                            next.push((chosen(node, *to, word, value), after));
                        }
                        continue;
                    }
                    Part::Choice { .. } => continue,
                    Part::Named => {
                        match self.name(at).filter(|n| !n.contains(['.', '['])) {
                            Some(name) => next.push((Node { named: name, ..node }, at + 1)),
                            None => self.miss(at, "a name for the result"),
                        }
                        continue;
                    }
                    Part::Properties => {
                        next.extend(self.properties(node, at).map(|node| (node, at + 1)));
                        continue;
                    }
                    Part::Place { kind, new: true, .. } => self.introduction(kind, at),
                    Part::Place { kind, block: true, .. } => self.block(kind, at),
                    Part::Place { kind, .. } => self.place(kind, at),
                };
                let (to, inside) = match part {
                    Part::Place { to, inside, .. } => (*to, inside.clone()),
                    _ => (0, None),
                };
                let filled = filled.into_iter().map(|(arg, after)| {
                    let inside = inside.clone();
                    (Node { to, inside, ..arg }, after)
                });
                next.extend(filled.map(|(arg, after)| (node.clone().with(arg), after)));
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
                gives: p.gives.clone(),
                inside: p.inside.clone(),
                ..Node::new(Form::Do, "", &p.function)
            };
            for says in forms(&p.says, p.gives.is_some()) {
                ways.extend(self.pattern(step.clone(), &says));
            }
        }
        for p in &language.checks {
            let finds = matches!(p.says.last(), Some(Part::Place { new: true, .. }));
            let step = Node {
                vocabulary: p.vocabulary,
                ..Node::new(if finds { Form::Find } else { Form::Is }, "", &p.function)
            };
            for says in forms(&p.says, false) {
                ways.extend(self.pattern(step.clone(), &says));
            }
        }
        for kind in &language.own {
            let vocabulary = language.kinds[kind].vocabulary;
            let place = Part::Place {
                kind: kind.clone(),
                new: true,
                block: false,
                to: 0,
                inside: None,
            };
            for says in forms(&[place], false) {
                // The step is its only part.
                for (step, at) in self.pattern(Node::new(Form::New, kind, ""), &says) {
                    let Some(thing) = step.args.into_iter().next() else {
                        continue;
                    };
                    let gives = Some(kind.clone());
                    ways.push((
                        Node {
                            vocabulary,
                            gives,
                            named: step.named,
                            ..thing
                        },
                        at,
                    ));
                }
            }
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

type Type<'a> = (&'a str, Option<&'a Shape>);

/// The type or the kind of what a part of a step stands for, and what is in it.
fn type_of<'a>(language: &'a Language, node: &'a Node, names: &'a Names) -> Result<Type<'a>, Mistake> {
    let word = node.word();
    let named = |node: &Node| {
        let (kind, word) = (names.get(&node.name), node.word());
        kind.ok_or_else(|| Mistake::new(Cause::UnknownName, &word, format!("nobody gave the name {word}")))
    };
    match (&node.value, node.args.first()) {
        (Some(value), _) => Ok((value::type_of(value), None)),
        (None, Some(name)) => {
            let (kind, inside) = named(name)?;
            let (mut kind, mut inside) = (kind.as_str(), inside.as_ref());
            for property in parts_of_path(&node.name) {
                if let Some(shape) = inside {
                    let next = shape
                        .at(property)
                        .map_err(|why| Mistake::new(Cause::WrongKind, &word, why))?;
                    let Some(next) = next else {
                        return Ok((LATER, None));
                    };
                    (kind, inside) = (&next.kind, Some(next));
                    continue;
                }
                let fits = if property.starts_with('[') { "seq" } else { "map" };
                if kind == fits || kind == LATER {
                    return Ok((LATER, None));
                }
                let of = language.seen.get(kind);
                let known = of.and_then(|k| k.properties.get(property));
                let wrong = |why| Mistake::new(Cause::WrongKind, &word, why);
                let known = known.ok_or_else(|| wrong(format!("a {} has no {property}", bare(kind))))?;
                if of.is_none_or(|k| k.reads.is_none()) {
                    return Err(wrong(format!("nothing reads the {property} of a {}", bare(kind))));
                }
                kind = known;
                inside = of.and_then(|k| k.inside.get(property));
            }
            Ok((kind, inside))
        }
        _ => named(node).map(|(kind, inside)| (kind.as_str(), inside.as_ref())),
    }
}

/// Stands for the type of what a map holds. Only the run can tell it.
const LATER: &str = "value";

/// Whether every name in a step belongs to something that its place takes, and every value has the right type.
fn check(language: &Language, node: &Node, names: &Names) -> Result<(), Mistake> {
    if let (Form::FindNot, Some(new)) = (node.form, node.args.last())
        && !node.named.is_empty()
        && new.form == Form::New
    {
        return Err(Mistake::new(
            Cause::UnknownName,
            &format!("{MARK}{}", node.named),
            "this names something that isn't there",
        ));
    }
    if [Form::Named, Form::Value, Form::Of].contains(&node.form) {
        let (given, _) = type_of(language, node, names)?;
        if let (Some(value), Some(shape)) = (&node.value, &node.inside)
            && takes(&node.kind, given)
        {
            let misfit = |(cause, word, why): Misfit| Mistake::new(cause, &word, why);
            return shape.check(value, "").map_err(misfit);
        }
        if node.form == Form::Of && given == LATER && value::is_type(&node.kind) {
            return Ok(());
        }
        // A kind can't be meant where a type is, not even by <value>.
        let is_value = node.value.is_some() || value::is_type(given);
        if given == node.kind || value::is_type(&node.kind) && is_value && takes(&node.kind, given) {
            return Ok(());
        }
        let why = format!("this is a {}, and a {} belongs here", bare(given), bare(&node.kind));
        return Err(Mistake::new(Cause::WrongKind, &node.word(), why));
    }
    if let Some(wrong) = &node.wrong {
        return Err(wrong.clone());
    }
    node.args.iter().try_for_each(|a| check(language, a, names))
}

/// Every `<value>` of a pattern takes the same type. An int and a float are one type here.
fn one_type(language: &Language, step: &Node, names: &Names) -> Result<(), Mistake> {
    let mut all = Vec::new();
    for value in step.args.iter().filter(|a| a.kind == "value" && a.form != Form::New) {
        all.push((value, type_of(language, value, names)?));
    }
    let field = all
        .iter()
        .any(|(v, (_, inside))| v.form == Form::Of && inside.is_some());
    let mut before = None;
    for (value, (given, _)) in all {
        // A field can be null, whatever its type is.
        if given == LATER || given == "null" && field {
            continue;
        }
        let given = if takes("number", given) { "number" } else { given };
        if *before.get_or_insert(given) != given {
            let why = format!("one value is a {} and the other a {given}", before.unwrap_or_default());
            return Err(Mistake::new(Cause::WrongKind, &value.word(), why));
        }
    }
    Ok(())
}
