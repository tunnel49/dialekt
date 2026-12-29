//! Writes a page from a short text, for tests that are about its sentences.

use yaml_serde::{Mapping, Value};

fn map(entries: impl IntoIterator<Item = (String, Value)>) -> Value {
    Value::Mapping(entries.into_iter().map(|(k, v)| (k.into(), v)).collect::<Mapping>())
}

/// `lamp: watts <int>` stands for a kind with its fields, and `<lamp> is weighed: <map> -> <int>` for a sentence with a
/// block and a result. The places get names of their own, and each sentence a function. A `<seq>` can hold anything,
/// and `[is | isn't]` stands for a choice of true and false.
pub fn page(kinds: &[&str], actions: &[&str], checks: &[&str]) -> String {
    let full = |text: &str| text.replace("<seq>", "<seq(any)>").replace("<map>", "<map(any)>");
    let kinds = kinds.iter().map(|kind| {
        let kind = full(kind);
        let (name, fields) = kind.split_once(':').unwrap();
        let fields = fields
            .split(',')
            .filter_map(|f| f.trim().strip_suffix('>')?.split_once(" <"));
        let fields: Vec<(&str, &str)> = fields.collect();
        let names: Vec<&str> = fields.iter().map(|(field, _)| *field).collect();
        let entry = [
            ("name".to_string(), name.into()),
            ("means".to_string(), "x".into()),
            (
                "fields".to_string(),
                map(fields.iter().map(|(f, k)| (f.to_string(), (*k).into()))),
            ),
            ("calls".to_string(), format!("add({})", names.join(", ")).into()),
            ("reads".to_string(), format!("read({name}, field)").into()),
        ];
        map(entry)
    });
    let mut page = vec![
        ("language".to_string(), "x".into()),
        ("version".to_string(), "v0".into()),
        ("about".to_string(), "x".into()),
        ("kinds".to_string(), Value::Sequence(kinds.collect())),
    ];
    let mut choices = Vec::new();
    for (section, sentences) in [("actions", actions), ("checks", checks)] {
        let all = sentences
            .iter()
            .enumerate()
            .map(|(n, text)| sentence(&format!("{section}{n}"), &full(text), &mut choices));
        page.push((section.to_string(), Value::Sequence(all.collect())));
    }
    page.push(("values".to_string(), Value::Sequence(choices)));
    yaml_serde::to_string(&map(page)).unwrap()
}

fn sentence(function: &str, text: &str, choices: &mut Vec<Value>) -> Value {
    let chosen = text.split_once('[').map(|(before, rest)| {
        let (words, after) = rest.split_once(']').unwrap();
        let words = words.split(" | ").map(Value::from).collect();
        let name = format!("choice{}", choices.len());
        let entry = [
            ("name", name.clone().into()),
            ("means", "x".into()),
            ("choice", Value::Sequence(words)),
        ];
        choices.push(map(entry.map(|(k, v)| (k.to_string(), v))));
        format!("{before}<{name}>{after}")
    });
    let text = chosen.as_deref().unwrap_or(text);
    let (text, gives) = text.split_once(" -> ").map_or((text, None), |(t, g)| (t, Some(g)));
    let (text, block) = text.split_once(": ").map_or((text, None), |(t, b)| (t, Some(b)));
    let mut names = Vec::new();
    let mut named = |text: &str| {
        let mut pieces = text.split('<');
        let mut whole = pieces.next().unwrap().to_string();
        for piece in pieces {
            let name = format!("p{}", names.len());
            let new = piece.strip_prefix("new ");
            whole += &format!(
                "<{}{name}:{}",
                if new.is_some() { "new " } else { "" },
                new.unwrap_or(piece)
            );
            names.push(name);
        }
        whole
    };
    let bare = |place: &str| place.trim_matches(['<', '>']).to_string();
    let text = named(text);
    let mut entry = vec![("sentence".to_string(), text.into()), ("means".to_string(), "x".into())];
    entry.extend(block.map(|b| ("takes".to_string(), bare(&named(b)).into())));
    entry.extend(gives.map(|g| ("gives".to_string(), bare(g).into())));
    entry.push(("calls".to_string(), format!("{function}({})", names.join(", ")).into()));
    map(entry)
}
