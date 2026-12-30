//! What a page says that is in a map or a list.

use std::collections::BTreeMap;

use yaml_serde::Value;

use crate::Cause;
use crate::value::{shown, takes, type_of};
use crate::vocabulary::article;

/// A value that a page has under `values`, or one of YAML's types.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shape {
    /// As the page calls it.
    pub name: String,
    /// One of YAML's types.
    pub kind: String,
    pub inside: Inside,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Inside {
    /// The page doesn't say.
    Unknown,
    Fields(BTreeMap<String, Shape>),
    /// Every item of a list is this.
    Items(Box<Shape>),
    /// Every value of a map is this, whatever its name.
    Values(Box<Shape>),
}

/// Why a value doesn't fit: the cause, the word and the reason.
pub type Misfit = (Cause, String, String);

impl Shape {
    pub fn plain(name: &str, kind: &str) -> Shape {
        Shape {
            name: name.to_string(),
            kind: kind.to_string(),
            inside: Inside::Unknown,
        }
    }

    /// What a field or a position leads to, or why there is none. Nothing at all if the page doesn't say.
    pub fn at(&self, part: &str) -> Result<Option<&Shape>, String> {
        match &self.inside {
            Inside::Items(item) if part.starts_with('[') => Ok(Some(item)),
            Inside::Values(item) if !part.starts_with('[') => Ok(Some(item)),
            Inside::Fields(fields) if fields.contains_key(part) => Ok(fields.get(part)),
            Inside::Unknown if self.kind == if part.starts_with('[') { "seq" } else { "map" } => Ok(None),
            _ => Err(format!("{} {} has no {part}", article(&self.name), self.name)),
        }
    }

    /// Whether everything in a value is what the page says. `place` is where it stands, such as `[0].price`.
    pub fn check(&self, value: &Value, place: &str) -> Result<(), Misfit> {
        let given = type_of(value);
        // JSON has no other way to write 40.0 than 40, in most languages.
        if !(takes(&self.kind, given) || self.kind == "float" && given == "int") {
            let (is, wanted) = (article(given), article(&self.kind));
            let at = if place.is_empty() { &self.name } else { place };
            let why = format!("{at} is {is} {given}, and {wanted} {} belongs here", self.kind);
            return Err((Cause::WrongKind, shown(value), why));
        }
        match (&self.inside, value) {
            (Inside::Items(item), Value::Sequence(all)) => {
                (all.iter().enumerate()).try_for_each(|(i, v)| item.check(v, &format!("{place}[{i}]")))
            }
            (Inside::Values(item), Value::Mapping(all)) => all.iter().try_for_each(|(name, v)| {
                let dot = if place.is_empty() { "" } else { "." };
                item.check(v, &format!("{place}{dot}{}", shown(name)))
            }),
            (Inside::Fields(fields), Value::Mapping(all)) => all.iter().try_for_each(|(name, value)| {
                let name = shown(name);
                let Some(field) = fields.get(&name) else {
                    let why = format!("{} {} has no {name}", article(&self.name), self.name);
                    return Err((Cause::UnknownWord, name, why));
                };
                let dot = if place.is_empty() { "" } else { "." };
                match value {
                    Value::Null => Ok(()),
                    _ => field.check(value, &format!("{place}{dot}{name}")),
                }
            }),
            _ => Ok(()),
        }
    }
}
