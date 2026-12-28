//! Finds out whether a clause can be read in two ways. All that a language can say is one graph: a clause is a path
//! through it. Two paths with a clause in common are a clash, whatever the clause is.

use std::collections::{BTreeMap, HashSet, VecDeque};

use crate::value::{self, takes};
use crate::vocabulary::{Language, Part, article, bare, forms, words};

/// What a clause has at one point.
#[derive(Clone, Debug)]
enum Label {
    Word(String),
    /// A name of any thing or value: a clause doesn't show which.
    Name,
    /// A value of this type on the step's line.
    Value(String),
    /// A value of this type under the step.
    Block(String),
    /// The properties of a new thing on the step's line.
    Map,
}

impl Label {
    /// Whether something fits both.
    fn meets(&self, other: &Label) -> bool {
        match (self, other) {
            (Label::Word(a), Label::Word(b)) => a == b,
            (Label::Name, Label::Name) | (Label::Map, Label::Map) => true,
            (Label::Value(a), Label::Value(b)) | (Label::Block(a), Label::Block(b)) => takes(a, b) || takes(b, a),
            (Label::Value(t), Label::Word(w)) | (Label::Word(w), Label::Value(t)) => {
                value::word(w).is_some_and(|v| takes(t, value::type_of(&v)))
            }
            _ => false,
        }
    }
}

/// An edge without a label is taken without a word.
type Edge = (Option<Label>, usize);

#[derive(Default)]
struct Graph {
    edges: Vec<Vec<Edge>>,
    /// The points where a clause can end, with the pattern that it then fits.
    ends: BTreeMap<usize, String>,
}

impl Graph {
    fn point(&mut self) -> usize {
        self.edges.push(Vec::new());
        self.edges.len() - 1
    }

    /// A way from one point to another that says these labels.
    fn path(&mut self, mut from: usize, to: usize, labels: impl IntoIterator<Item = Label>) {
        for label in labels {
            let next = self.point();
            self.edges[from].push((Some(label), next));
            from = next;
        }
        self.edges[from].push((None, to));
    }

    /// The labels that can come next, and the ends that are reached without one.
    fn after(&self, point: usize) -> (Vec<(&Label, usize)>, Vec<&String>) {
        let mut ends: Vec<&String> = self.ends.get(&point).into_iter().collect();
        let mut labels = Vec::new();
        for (label, to) in &self.edges[point] {
            match label {
                Some(label) => labels.push((label, *to)),
                None => {
                    let (more, last) = self.after(*to);
                    labels.extend(more);
                    ends.extend(last);
                }
            }
        }
        (labels, ends)
    }

    /// Adds every way to fill a place, and gives the point behind it.
    fn place(&mut self, language: &Language, kind: &str, new: bool, block: bool, from: usize) -> usize {
        if new && !value::is_type(kind) {
            return self.introduction(kind, from);
        }
        let to = self.point();
        if block {
            self.path(from, to, [Label::Block(kind.to_string())]);
            return to;
        }
        self.path(from, to, [Label::Name]);
        if new {
            return to;
        }
        for property in language.properties() {
            self.path(from, to, said(&format!("the {property} of")).chain([Label::Name]));
        }
        if value::is_type(kind) {
            self.path(from, to, [Label::Value(kind.to_string())]);
        }
        to
    }

    /// Such as `a lamp with {watts: 40}`.
    fn introduction(&mut self, kind: &str, from: usize) -> usize {
        let to = self.point();
        let kind_said = format!("{} {}", article(bare(kind)), bare(kind));
        self.path(from, to, said(&kind_said));
        self.path(from, to, said(&kind_said).chain(said("with")).chain([Label::Map]));
        to
    }
}

fn said(text: &str) -> impl Iterator<Item = Label> {
    words(text).into_iter().map(|w| Label::Word(w.to_string()))
}

/// All clauses of a language, from point 0 on.
fn graph(language: &Language) -> Graph {
    let mut graph = Graph::default();
    let start = graph.point();
    let introduced = language.own.iter().map(|kind| {
        let place = Part::Place {
            kind: kind.clone(),
            new: true,
            block: false,
        };
        (vec![place], true, format!("a new {}", bare(kind)))
    });
    let patterns = language.actions.iter().chain(&language.checks).flat_map(|p| {
        let wordings = [Some(&p.says), p.opposite.as_ref()].into_iter().flatten();
        wordings.map(|w| (w.clone(), p.gives.is_some(), p.text.clone()))
    });
    for (says, gives, text) in introduced.chain(patterns) {
        for wording in &forms(&says, gives) {
            let mut at = graph.point();
            graph.path(start, at, []);
            for part in wording {
                at = match part {
                    Part::Place { kind, new, block } => graph.place(language, kind, *new, *block, at),
                    Part::Named | Part::Properties => {
                        let next = graph.point();
                        let label = if *part == Part::Named {
                            Label::Name
                        } else {
                            Label::Block("map".to_string())
                        };
                        graph.path(at, next, [label]);
                        next
                    }
                    Part::Word(word) => {
                        let next = graph.point();
                        graph.path(at, next, [Label::Word(word.clone())]);
                        next
                    }
                };
            }
            graph.ends.insert(at, text.clone());
        }
    }
    graph
}

/// Walks along two paths at once, as long as something fits both. If they have parted and both can end, that is a clash.
pub fn check(language: &Language) -> Result<(), String> {
    let graph = graph(language);
    let mut seen = HashSet::new();
    let mut todo = VecDeque::from([(0, 0, false)]);
    while let Some((a, b, parted)) = todo.pop_front() {
        let ((labels_a, ends_a), (labels_b, ends_b)) = (graph.after(a), graph.after(b));
        for (i, one) in ends_a.iter().enumerate() {
            for (j, other) in ends_b.iter().enumerate() {
                if parted || i != j {
                    return Err(format!(
                        "a sentence can be read in two ways: as {one:?} and as {other:?}"
                    ));
                }
            }
        }
        for (i, (one, to_a)) in labels_a.iter().enumerate() {
            for (j, (other, to_b)) in labels_b.iter().enumerate() {
                let next = (*to_a, *to_b, parted || i != j);
                if one.meets(other) && seen.insert(next) {
                    todo.push_back(next);
                }
            }
        }
    }
    Ok(())
}
