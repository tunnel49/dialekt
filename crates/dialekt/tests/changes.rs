//! Runs dialekt/spec/changes/changes.feature. The code behind the words of `changes v0` is here.

use std::path::Path;
use std::process::ExitCode;

use dialekt::{Code, Data, Module, Part, change, texts};
use yaml_serde::{Mapping, Value};

#[allow(dead_code)]
mod suite;
use suite::{Asked, suite};

const PAGE: &str = include_str!("../../../dialekt/dsl/changes.yaml");

/// The functions that `changes v0` calls. A specification is known by its place in the list.
fn changes() -> Code<Vec<String>> {
    Code::new(PAGE, Vec::new)
        .introduces("add_specification", |all: &mut Vec<String>, args| {
            all.push(args[0].text()?.to_string());
            Ok((all.len() - 1).to_string())
        })
        .gives("read_page", |_, args| {
            let [name] = texts(args)?;
            let all = changes().vocabularies();
            let found = all.iter().find(|v| v.called() == name).ok_or("it isn't there")?;
            Ok(Part::Value(
                yaml_serde::from_str(&found.text).map_err(|e| e.to_string())?,
            ))
        })
        .gives("change", |all, args| {
            let [at, new] = texts(args)?;
            let old = &all[at.parse::<usize>().map_err(|e| e.to_string())?];
            Ok(Part::Value(match change(old, new) {
                Ok(text) => row([("text", text)]),
                Err(all) => {
                    let all = all
                        .iter()
                        .map(|m| row([("at", m.at.clone()), ("cause", m.cause.to_string())]));
                    row([("mistakes", all.collect::<Vec<Value>>())])
                }
            }))
        })
}

fn row(columns: impl IntoIterator<Item = (&'static str, impl Into<Value>)>) -> Value {
    let all = columns.into_iter().map(|(name, value)| (name.into(), value.into()));
    Value::Mapping(all.collect::<Mapping>())
}

fn main() -> ExitCode {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    // Until openspec/ is gone, both are run.
    let paths = [
        "dialekt/spec/changes/changes.feature",
        "openspec/specs/changes-in-a-task/spec.md",
    ];
    let changes = changes();
    let modules: &[&dyn Module] = &[&changes, &Data];
    let all = paths.map(|path| (path.into(), modules));
    suite(&root, &Asked::new(std::env::args().skip(1)), &all)
}
