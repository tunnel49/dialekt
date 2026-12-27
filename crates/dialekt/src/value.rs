//! Values, with the types of YAML.

use yaml_serde::Value;

/// Whether a place in a pattern is for a value. If not, it is for a thing of that kind.
pub fn is_type(kind: &str) -> bool {
    ["str", "int", "float", "number", "bool", "seq", "map", "value"].contains(&kind)
}

pub fn type_of(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "bool",
        Value::Number(n) if n.is_f64() => "float",
        Value::Number(_) => "int",
        Value::String(_) => "str",
        Value::Sequence(_) => "seq",
        Value::Mapping(_) => "map",
        Value::Tagged(_) => "tagged",
    }
}

/// Whether a place for one type takes a value of another.
pub fn takes(place: &str, given: &str) -> bool {
    place == given || place == "value" || place == "number" && (given == "int" || given == "float")
}

/// Reads one YAML document, if JSON can hold what it says.
pub fn parse(text: &str) -> Result<Value, String> {
    let value = yaml_serde::from_str(text).map_err(|e| e.to_string())?;
    fits_json(&value)?;
    Ok(value)
}

/// A module can be written in any language, so it only gets and gives what every language can hold.
pub fn fits_json(value: &Value) -> Result<(), String> {
    match value {
        Value::Number(n) if n.as_f64().is_some_and(|n| !n.is_finite()) => Err(format!("{n} isn't a number")),
        Value::Tagged(_) => Err("a value with a tag".to_string()),
        Value::Sequence(all) => all.iter().try_for_each(fits_json),
        Value::Mapping(all) if !all.keys().all(Value::is_string) => Err("a key that isn't a text".to_string()),
        Value::Mapping(all) => all.values().try_for_each(fits_json),
        _ => Ok(()),
    }
}

/// The value that a word on the step's line is, if it is one: a text in quotes, a number, a bool or null.
pub fn word(word: &str) -> Option<Value> {
    let value = parse(word).ok()?;
    let fits = match value {
        Value::String(_) => word.starts_with('"'),
        // YAML also reads null from a comment and from nothing at all.
        Value::Null => word == "null",
        Value::Bool(_) | Value::Number(_) => true,
        _ => false,
    };
    fits.then_some(value)
}

/// Reads the value in a cell of a table as the one behind a key.
pub fn cell(text: &str) -> Result<Value, String> {
    let read = |text: &str| match parse(&format!("cell: {text}"))? {
        Value::Mapping(map) if map.len() == 1 => Ok(map.into_iter().next().map(|(_, v)| v).unwrap_or_default()),
        _ => Err("it holds more than one value".to_string()),
    };
    let value = read(text)?;
    // YAML drops a comment without a word: what stands before it is the same value.
    let marks = text
        .match_indices('#')
        .filter(|(i, _)| text[..*i].chars().last().is_none_or(char::is_whitespace));
    if marks
        .into_iter()
        .any(|(i, _)| read(&text[..i]).is_ok_and(|v| v == value))
    {
        return Err("it holds a comment".to_string());
    }
    Ok(value)
}

/// How the word of a mistake shows a value.
pub fn shown(value: &Value) -> String {
    match value {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.clone(),
        _ => String::new(),
    }
}
