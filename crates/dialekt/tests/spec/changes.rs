//! The code behind the words of `changes v0`, which dialekt/spec/changes/changes.feature is written in.

use dialekt::{Code, Module, Part, change, texts};
use yaml_serde::{Mapping, Value};

const PAGE: &str = include_str!("../../../../dialekt/dsl/changes.yaml");

/// The functions that `changes v0` calls. Everything is a text, so nothing is kept between two steps.
pub fn changes() -> Code<()> {
    Code::new(PAGE, || ())
        .gives("same", |_, args| Ok(args[0].clone()))
        .gives("read_page", |_, args| {
            let [name] = texts(args)?;
            let all = changes().vocabularies();
            let found = all.iter().find(|v| v.called() == name).ok_or("it isn't there")?;
            Ok(Part::Value(
                yaml_serde::from_str(&found.text).map_err(|e| e.to_string())?,
            ))
        })
        .gives("nothing", |_, _| Ok(Part::Value("".into())))
        .gives("change", |_, args| {
            let [old, new] = texts(args)?;
            let (text, mistakes) = match change(old, new) {
                Ok(text) => (text, Vec::new()),
                Err(mistakes) => (old.to_string(), mistakes),
            };
            let mistakes = mistakes
                .iter()
                .map(|m| row([("at", m.at.clone()), ("cause", m.cause.to_string())]));
            Ok(Part::Value(row([
                ("text", Value::from(text)),
                ("errors", mistakes.collect()),
            ])))
        })
}

fn row(columns: impl IntoIterator<Item = (&'static str, impl Into<Value>)>) -> Value {
    let all = columns.into_iter().map(|(name, value)| (name.into(), value.into()));
    Value::Mapping(all.collect::<Mapping>())
}
