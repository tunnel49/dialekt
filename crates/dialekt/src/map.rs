//! Reads a new thing's properties on the step's line: a YAML map in which `$t` without quotes is a name.

use yaml_serde::Value;

use crate::value;
use crate::vocabulary::MARK;

pub enum Given {
    Value(Value),
    Name(String),
}

/// Why a map can't be read, and the word that is to blame if there is one.
pub struct Unreadable {
    pub word: String,
    pub why: String,
}

/// Stands before a name in the text that YAML reads. No text of a person begins with it.
const HELD: char = '\u{1}';

/// Each character outside quotes with its place, and how many brackets are open before it.
fn outside(text: &str) -> Vec<(usize, char, usize)> {
    let (mut all, mut open, mut quote, mut before) = (Vec::new(), 0usize, None, ' ');
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        if let Some(q) = quote {
            if c == '\\' && q == '"' || c == '\'' && q == c && chars.peek().is_some_and(|(_, n)| *n == c) {
                chars.next();
            } else if c == q {
                quote = None;
            }
            continue;
        }
        // Inside a word a quote is an apostrophe.
        if (c == '"' || c == '\'') && "{[,:".contains(before) {
            quote = Some(c);
        } else {
            all.push((i, c, open));
            match c {
                '{' | '[' => open += 1,
                '}' | ']' => open = open.saturating_sub(1),
                _ => {}
            }
        }
        if !c.is_whitespace() {
            before = c;
        }
    }
    all
}

/// Where the map that a text begins with ends, counted in bytes.
pub fn end(text: &str) -> Option<usize> {
    outside(text)
        .into_iter()
        .find(|(_, c, open)| "}]".contains(*c) && *open == 1)
        .map(|(i, ..)| i + 1)
}

pub fn read(text: &str) -> Result<Vec<(String, Given)>, Unreadable> {
    let (mut plain, mut last) = (String::new(), 0);
    let all = outside(text);
    for (at, (i, _, open)) in all.iter().enumerate().filter(|(_, (_, c, _))| *c == MARK) {
        let name: String = text[i + 1..].chars().take_while(|c| c.is_alphanumeric()).collect();
        if name.is_empty() {
            continue;
        }
        let behind = i + 1 + name.len();
        let before = all[..at].iter().rev().find(|(_, c, _)| !c.is_whitespace());
        let whole = before.is_some_and(|(j, c, _)| *c == ':' && j + 1 < *i)
            && text[behind..].trim_start().starts_with([',', '}']);
        if !whole || *open != 1 {
            return Err(Unreadable {
                word: format!("{MARK}{name}"),
                why: "a name is the whole value of a property, and a text with a $ in it stands in quotes".to_string(),
            });
        }
        plain += &format!("{}\"\\u0001{name}\"", &text[last..*i]);
        last = behind;
    }
    plain += &text[last..];
    let unreadable = |why| Unreadable {
        word: String::new(),
        why,
    };
    let Value::Mapping(map) = value::parse(&plain).map_err(unreadable)? else {
        return Err(unreadable("it isn't a map".to_string()));
    };
    let given = |(key, value): (Value, Value)| {
        let held = value.as_str().and_then(|v| v.strip_prefix(HELD)).map(str::to_string);
        (value::shown(&key), held.map_or(Given::Value(value), Given::Name))
    };
    Ok(map.into_iter().map(given).collect())
}
