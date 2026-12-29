//! The code behind the words of `gherkin v0`, which dialekt/spec/gherkin/gherkin.feature is written in.

use std::path::Path;

use dialekt::{Code, Part, texts};
use gherkin::{Feature, Mistake, Step, parse};
use yaml_serde::{Mapping, Value};

#[path = "../../../gherkin/tests/cucumber/compare.rs"]
mod compare;

const PAGE: &str = include_str!("../../../../dialekt/dsl/gherkin.yaml");

pub fn features() -> Code<()> {
    Code::new(PAGE, || ())
        .gives("read_text", |_, args| {
            let [text] = texts(args)?;
            Ok(Part::Value(match parse(text) {
                Ok(feature) => read(&feature),
                Err(mistakes) => refused(&mistakes),
            }))
        })
        .gives("read_each", |_, args| {
            let [Part::Value(Value::Mapping(all))] = args else {
                return Err("these aren't texts under names".to_string());
            };
            let lines = all.iter().map(|(name, text)| {
                let mistakes = parse(text.as_str().unwrap_or_default()).err().unwrap_or_default();
                (name.clone(), lines(&mistakes))
            });
            Ok(Part::Value(Value::Mapping(lines.collect())))
        })
        .gives("read_files", |_, args| {
            let [folder] = texts(args)?;
            let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
            let files = compare::read_files(&root.join(folder))?;
            Ok(Part::Value(row([
                ("same", files.same.into()),
                ("refused", files.refused.into()),
                ("different", files.different.into()),
            ])))
        })
        .checks("mentions", |_, args| {
            let [Part::Value(line), Part::Value(reading), Part::Value(words)] = args else {
                return Err("this isn't a line, what was read and the words".to_string());
            };
            let mistakes = reading["mistakes"].as_sequence().ok_or("nothing is refused")?;
            let words = words.as_str().unwrap_or_default();
            let fits = |m: &Value| m["line"] == *line && m["why"].as_str().is_some_and(|why| why.contains(words));
            Ok(mistakes.iter().any(fits))
        })
}

fn read(feature: &Feature) -> Value {
    let (mut scenarios, mut steps, mut blocks, mut tables) = (vec![], vec![], vec![], vec![]);
    let mut take = |of: &str, all: &[Step]| {
        for s in all {
            steps.push(row([
                ("line", s.line.into()),
                ("of", of.into()),
                ("keyword", format!("{:?}", s.keyword).into()),
                ("text", s.text.as_str().into()),
            ]));
            blocks.extend(s.block.iter().map(|b| Value::from(b.as_str())));
            if !s.table.is_empty() {
                tables.push(Value::from_iter(s.table.iter().cloned()));
            }
        }
    };
    for (i, group) in std::iter::once(&feature.outside).chain(&feature.rules).enumerate() {
        take("background", group.background.as_deref().unwrap_or_default());
        for s in &group.scenarios {
            scenarios.push(row([
                ("line", s.line.into()),
                ("rule", if i == 0 { Value::Null } else { i.into() }),
                ("name", s.name.as_str().into()),
                ("tags", s.tags.clone().into()),
            ]));
            take(&s.name, &s.steps);
        }
    }
    let mut all = vec![
        ("scenarios", scenarios.into()),
        ("steps", steps.into()),
        ("blocks", blocks.into()),
        ("tables", tables.into()),
    ];
    all.extend(feature.first.map(|line| ("first", line.into())));
    row(all)
}

fn refused(mistakes: &[Mistake]) -> Value {
    let all = mistakes
        .iter()
        .map(|m| row([("line", m.line.into()), ("why", m.why.as_str().into())]));
    row([
        ("wrong_lines", lines(mistakes)),
        ("mistakes", all.collect::<Vec<_>>().into()),
    ])
}

fn lines(mistakes: &[Mistake]) -> Value {
    mistakes.iter().map(|m| m.line).collect::<Vec<_>>().into()
}

fn row(columns: impl IntoIterator<Item = (&'static str, Value)>) -> Value {
    let all = columns.into_iter().map(|(name, value)| (name.into(), value));
    Value::Mapping(all.collect::<Mapping>())
}
