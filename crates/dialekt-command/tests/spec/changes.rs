//! The code behind the words about what a Task changes in a specification.

use dialekt::{Code, Part, change, texts};
use yaml_serde::{Mapping, Value};

/// Everything is a text, so nothing is kept between two steps.
pub fn changes<S>(code: Code<S>) -> Code<S> {
    code.gives("same", |_, args| Ok(args[0].clone()))
        .gives("no_text", |_, _| Ok(Part::Value("".into())))
        .gives("change", |_, args| {
            let [old, new] = texts(args)?;
            let (text, errors) = match change(old, new) {
                Ok(text) => (text, Vec::new()),
                Err(errors) => (old.to_string(), errors),
            };
            let errors = errors
                .iter()
                .map(|m| row([("at", m.at.clone()), ("cause", m.cause.to_string())]));
            Ok(Part::Value(row([
                ("text", Value::from(text)),
                ("errors", errors.collect()),
            ])))
        })
}

fn row(columns: impl IntoIterator<Item = (&'static str, impl Into<Value>)>) -> Value {
    let all = columns.into_iter().map(|(name, value)| (name.into(), value.into()));
    Value::Mapping(all.collect::<Mapping>())
}
