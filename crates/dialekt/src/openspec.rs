//! Turns an OpenSpec spec into a feature, line by line, so that a mistake keeps its line.

use crate::{Cause, Mistake};

/// Whether a text is a `spec.md`: it begins with a heading, and not with a comment above a feature.
pub fn is_openspec(text: &str) -> bool {
    let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty()).peekable();
    let begins = lines.peek().is_some_and(|l| l.starts_with('#'));
    begins
        && !lines
            .find(|l| !l.starts_with('#'))
            .is_some_and(|l| l.starts_with("Feature:"))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    /// Above the requirements.
    Above,
    /// In a list under "Uses:", above the requirements.
    Uses,
    /// In a requirement's own text.
    Requirement,
    Scenario,
}

/// A code block that hasn't ended yet: the marks that end it, and its first line.
struct Fence {
    marks: String,
    line: usize,
}

pub fn to_gherkin(spec: &str) -> Result<String, Vec<Mistake>> {
    let (mut out, mut mistakes) = (Vec::new(), Vec::new());
    let (mut place, mut purpose) = (Place::Above, false);
    let mut fence: Option<Fence> = None;
    for (i, line) in spec.lines().enumerate() {
        let mut stray = |why: &str| mistakes.push(Mistake::new(Cause::StrayLine, "", why).on(i + 1));
        let text = line.trim();
        let indent = &line[..line.len() - line.trim_start().len()];
        let marks = text.chars().take_while(|c| *c == '`').count();
        // What isn't part of a scenario or the list becomes an empty line, so that nothing in it is taken for Gherkin.
        let shown = |text: String| if place == Place::Scenario { text } else { String::new() };
        if let Some(Fence { marks, .. }) = &fence {
            if text == marks {
                fence = None;
                out.push(shown(format!("{indent}\"\"\"")));
            } else {
                out.push(shown(line.replace("\"\"\"", "\\\"\\\"\\\"")));
            }
            continue;
        }
        if marks >= 3 {
            fence = Some(Fence {
                marks: text[..marks].to_string(),
                line: i + 1,
            });
            out.push(shown(format!("{indent}\"\"\"")));
            continue;
        }
        let new = if let Some(name) = line.strip_prefix("### Requirement: ") {
            place = Place::Requirement;
            format!("Rule: {name}")
        } else if let Some(name) = line.strip_prefix("#### Scenario: ") {
            place = Place::Scenario;
            format!("Scenario: {name}")
        } else if text.starts_with("###") {
            if !purpose {
                stray("this heading is neither a requirement nor a scenario");
            }
            String::new()
        } else if let Some(name) = line.strip_prefix("## ") {
            purpose = name.trim() == "Purpose";
            String::new()
        } else if let Some((keyword, rest)) = step(text) {
            match place {
                Place::Scenario if !line.starts_with('-') => stray("a step isn't indented"),
                Place::Requirement => stray("this step isn't in a scenario"),
                _ => {}
            }
            shown(format!("{keyword}{rest}"))
        } else if place == Place::Above && text.starts_with("Uses:") {
            place = Place::Uses;
            line.to_string()
        } else if place == Place::Uses {
            if text.is_empty() {
                place = Place::Above;
            }
            line.to_string()
        } else {
            if place == Place::Requirement && text.starts_with("Uses:") {
                stray("the list of vocabularies stands above the requirements");
            }
            shown(line.to_string())
        };
        out.push(if i == 0 && new.is_empty() {
            format!("Feature: {text}")
        } else {
            new
        });
    }
    if let Some(Fence { line, .. }) = fence {
        mistakes.push(Mistake::new(Cause::StrayLine, "", "this block doesn't end").on(line));
    }
    if mistakes.is_empty() {
        Ok(out.join("\n"))
    } else {
        Err(mistakes)
    }
}

/// The keyword of a step such as `- **WHEN** a lamp`, as Gherkin writes it, and what stands behind it.
fn step(text: &str) -> Option<(&str, &str)> {
    let (keyword, rest) = text.strip_prefix("- **")?.split_once("**")?;
    let keywords = [
        ("GIVEN", "Given"),
        ("WHEN", "When"),
        ("THEN", "Then"),
        ("AND", "And"),
        ("BUT", "But"),
    ];
    let (_, keyword) = keywords.into_iter().find(|(k, _)| *k == keyword)?;
    Some((keyword, rest))
}
