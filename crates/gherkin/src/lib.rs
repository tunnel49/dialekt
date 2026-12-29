//! Reads the part of Gherkin that dialekt uses, and refuses the rest. It knows nothing about dialekt.
//!
//! It reads a feature with its rules, backgrounds, scenarios and tags, and steps with a block or a table. Outlines with
//! examples, steps that begin with `*`, other words for Feature and Scenario, media types, and languages other than
//! English are mistakes that say so. What comes out is plain data: what a step or a tag means is up to the caller.
//!
//! ```
//! let feature = gherkin::parse(
//!     "Feature: lamps
//!        Scenario: a dark lamp
//!          Given a lamp
//!          Then it is dark",
//! )
//! .unwrap();
//! assert_eq!(feature.outside.scenarios[0].steps[1].text, "it is dark");
//!
//! let mistakes = gherkin::parse("Feature: lamps\n  Scenario: a dark lamp\n    Givn a lamp").unwrap_err();
//! assert_eq!(mistakes[0].line, 3);
//! ```

/// What a step begins with. "And" and "But" stand for the keyword of the step above.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keyword {
    Given,
    When,
    Then,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub line: usize,
    pub keyword: Keyword,
    pub text: String,
    /// The text between the marks under the step, as it stands.
    pub block: Option<String>,
    /// The rows under the step, all with as many cells as the first. Empty if there is no table.
    pub table: Vec<Vec<String>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scenario {
    /// Those of the feature, of the rule and its own, in that order and without their @.
    pub tags: Vec<String>,
    pub line: usize,
    pub name: String,
    pub steps: Vec<Step>,
}

/// The scenarios of a rule, or those outside the rules, with the background that they share.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Group {
    /// None if there is no background, and empty if there is one without steps.
    pub background: Option<Vec<Step>>,
    pub scenarios: Vec<Scenario>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Feature {
    pub line: usize,
    /// The line of the first background, rule or scenario, if there is one. Free text stands above it.
    pub first: Option<usize>,
    pub outside: Group,
    pub rules: Vec<Group>,
}

/// A line that can't be read, counted from 1, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mistake {
    pub line: usize,
    pub why: String,
}

/// Reads a text with one feature, or tells every line in it that can't be read.
pub fn parse(text: &str) -> Result<Feature, Vec<Mistake>> {
    let mut parser = Parser {
        lines: text.lines().collect(),
        tags: Tags::default(),
        at: 0,
        place: Place::Nowhere,
        mistakes: Vec::new(),
    };
    let mut feature = Feature::default();
    while parser.at < parser.lines.len() {
        parser.at += 1;
        if parser.line(&mut feature).is_none() {
            break;
        }
    }
    parser.no_tags_here();
    if feature.line == 0 && parser.mistakes.is_empty() {
        parser.at = 1;
        parser.mistake("there is no feature");
    }
    if parser.mistakes.is_empty() {
        Ok(feature)
    } else {
        Err(parser.mistakes)
    }
}

/// Where the next line stands, which decides what it can be.
#[derive(Clone, Copy)]
enum Place {
    Nowhere,
    FreeText,
    Background,
    Scenario,
}

#[derive(Default)]
struct Tags {
    feature: Vec<String>,
    rule: Vec<String>,
    /// Those that wait for the heading below them, and the line of the last of them.
    next: Vec<String>,
    line: usize,
}

struct Parser<'a> {
    lines: Vec<&'a str>,
    tags: Tags,
    /// The number of the line that is read.
    at: usize,
    place: Place,
    mistakes: Vec<Mistake>,
}

impl Parser<'_> {
    fn mistake(&mut self, why: &str) {
        self.mistakes.push(Mistake {
            line: self.at,
            why: why.to_string(),
        });
    }

    /// Reads one line, and with the first mark of a block all of that block. None if nothing after it can be told apart.
    fn line(&mut self, feature: &mut Feature) -> Option<()> {
        let line = self.lines[self.at - 1].trim();
        if let Some(part) = not_covered(line) {
            self.mistake(&format!("{part} isn't covered by this parser"));
            self.tags.next.clear();
            return Some(());
        }
        if line.is_empty() || line.starts_with('#') {
            return Some(());
        }
        if line.starts_with('@') {
            match tags(line) {
                Some(tags) => self.tags.next.extend(tags),
                None => self.mistake("a tag is @ and a word, without spaces"),
            }
            self.tags.line = self.at;
            return Some(());
        }
        if let Some((heading, name)) = heading(line) {
            return self.heading(heading, name, feature);
        }
        self.no_tags_here();
        let group = feature.rules.last_mut().unwrap_or(&mut feature.outside);
        let steps = match self.place {
            Place::FreeText => return Some(()),
            Place::Nowhere => {
                self.mistake("something else stands before the feature");
                return None;
            }
            Place::Background => group.background.get_or_insert_default(),
            Place::Scenario => &mut group.scenarios.last_mut()?.steps,
        };
        if let Some(mark) = ["\"\"\"", "```"].into_iter().find(|m| line.starts_with(m)) {
            return self.block(mark, steps.last_mut());
        }
        if line.starts_with('|') {
            self.row(line, steps.last_mut());
        } else if let Some((keyword, text)) = step(line, steps.last()) {
            steps.push(Step {
                line: self.at,
                keyword,
                text,
                block: None,
                table: Vec::new(),
            });
        } else {
            self.mistake("this is neither a step nor a heading");
        }
        Some(())
    }

    /// Tells the tags above this line, if there are any: they belong to nothing.
    fn no_tags_here(&mut self) {
        if !std::mem::take(&mut self.tags.next).is_empty() {
            self.mistakes.push(Mistake {
                line: self.tags.line,
                why: "a tag stands above a feature, a rule or a scenario".to_string(),
            });
        }
    }

    fn heading(&mut self, heading: Heading, name: &str, feature: &mut Feature) -> Option<()> {
        if heading == Heading::Background {
            self.no_tags_here();
        }
        let tags = std::mem::take(&mut self.tags.next);
        if heading == Heading::Feature {
            if feature.line > 0 {
                self.mistake("this is a second feature");
            } else {
                feature.line = self.at;
                self.tags.feature = tags;
                self.place = Place::FreeText;
            }
            return Some(());
        }
        if feature.line == 0 {
            self.mistake("something else stands before the feature");
            return None;
        }
        feature.first.get_or_insert(self.at);
        if heading == Heading::Rule {
            feature.rules.push(Group::default());
            self.tags.rule = tags;
            self.place = Place::FreeText;
            return Some(());
        }
        let group = feature.rules.last_mut().unwrap_or(&mut feature.outside);
        if heading == Heading::Scenario {
            group.scenarios.push(Scenario {
                tags: [&self.tags.feature[..], &self.tags.rule, &tags].concat(),
                line: self.at,
                name: name.to_string(),
                steps: Vec::new(),
            });
            self.place = Place::Scenario;
        } else {
            if group.background.is_some() {
                self.mistake("this is a second background");
            } else if !group.scenarios.is_empty() {
                self.mistake("a background stands above the scenarios");
            }
            group.background.get_or_insert_default();
            self.place = Place::Background;
        }
        Some(())
    }

    fn block(&mut self, mark: &str, step: Option<&mut Step>) -> Option<()> {
        let first = self.lines[self.at - 1];
        let indent = first.chars().take_while(|c| c.is_whitespace()).count();
        // Gherkin ends a block at any line that begins with its mark.
        let Some(length) = self.lines[self.at..]
            .iter()
            .position(|l| l.trim_start().starts_with(mark))
        else {
            self.mistake("this block doesn't end");
            return None;
        };
        if first.trim() != mark {
            self.mistake("a media type, or other text behind the mark of a block, isn't covered by this parser");
        }
        match step {
            None => self.mistake("there is no step above this block"),
            Some(step) if step.block.is_some() || !step.table.is_empty() => {
                self.mistake("the step above has a block or a table already");
            }
            Some(step) => {
                let escaped: String = mark.chars().flat_map(|c| ['\\', c]).collect();
                let lines = self.lines[self.at..self.at + length].iter();
                let lines: Vec<String> = lines.map(|l| unindented(l, indent).replace(&escaped, mark)).collect();
                step.block = Some(lines.join("\n"));
            }
        }
        self.at += length + 1;
        if self.lines[self.at - 1].trim() != mark {
            self.mistake("text stands behind the mark that ends this block");
        }
        Some(())
    }

    fn row(&mut self, line: &str, step: Option<&mut Step>) {
        let Some(row) = cells(line) else {
            return self.mistake("this row doesn't end with |");
        };
        let Some(step) = step else {
            return self.mistake("there is no step above this table");
        };
        if step.block.is_some() {
            return self.mistake("the step above has a block already");
        }
        let wanted = step.table.first().map_or(row.len(), Vec::len);
        if row.len() < wanted {
            self.mistake(&format!(
                "this row has too few cells: {}, and the first has {wanted}",
                row.len()
            ));
        } else if row.len() > wanted {
            self.mistake(&format!(
                "this row has too many cells: {}, and the first has {wanted}",
                row.len()
            ));
        } else {
            step.table.push(row);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Heading {
    Feature,
    Rule,
    Background,
    Scenario,
}

fn heading(line: &str) -> Option<(Heading, &str)> {
    let (word, name) = line.split_once(':')?;
    let heading = match word {
        "Feature" => Heading::Feature,
        "Rule" => Heading::Rule,
        "Background" => Heading::Background,
        "Scenario" => Heading::Scenario,
        _ => return None,
    };
    Some((heading, name.trim()))
}

/// The part of Gherkin that a line belongs to, if this parser doesn't cover it.
fn not_covered(line: &str) -> Option<&'static str> {
    if let Some(comment) = line.strip_prefix('#') {
        let language = comment
            .trim_start()
            .strip_prefix("language")?
            .trim_start()
            .strip_prefix(':')?;
        return (language.trim() != "en").then_some("a language other than English");
    }
    if line.starts_with("* ") {
        return Some("a step that begins with *");
    }
    match line.split_once(':')?.0 {
        "Scenario Outline" | "Scenario Template" => Some("a scenario outline"),
        "Examples" | "Scenarios" => Some("the examples of an outline"),
        "Example" => Some("Example, another word for Scenario,"),
        "Ability" | "Business Need" => Some("another word for Feature"),
        _ => None,
    }
}

/// The tags on a line, without their @. None if one of them is empty or has a space in it. A comment can follow them.
fn tags(line: &str) -> Option<Vec<String>> {
    let comment = line.find(" #").or(line.find("\t#"));
    let all = line[..comment.unwrap_or(line.len())].split('@').skip(1).map(str::trim);
    all.map(|t| (!t.is_empty() && !t.contains(char::is_whitespace)).then(|| t.to_string()))
        .collect()
}

fn step(line: &str, above: Option<&Step>) -> Option<(Keyword, String)> {
    let (word, text) = line.split_once(' ')?;
    let keyword = match word {
        "Given" => Keyword::Given,
        "When" => Keyword::When,
        "Then" => Keyword::Then,
        "And" | "But" => above.map_or(Keyword::Given, |s| s.keyword),
        _ => return None,
    };
    Some((keyword, text.trim().to_string()))
}

/// The line without its first spaces, but no more than `indent` of them.
fn unindented(line: &str, indent: usize) -> &str {
    let spaces = line.chars().take(indent).take_while(|c| c.is_whitespace());
    &line[spaces.map(char::len_utf8).sum()..]
}

/// The cells of a row, without the spaces around them. None if the last one has no bar after it.
fn cells(line: &str) -> Option<Vec<String>> {
    let (mut all, mut cell) = (Vec::new(), String::new());
    let mut chars = line.strip_prefix('|')?.chars();
    while let Some(c) = chars.next() {
        match c {
            '|' => all.push(unescaped(std::mem::take(&mut cell).trim())),
            '\\' => cell.extend([c, chars.next()?]),
            c => cell.push(c),
        }
    }
    (cell.is_empty() && !all.is_empty()).then_some(all)
}

/// In a cell, \| is a bar, \n a new line and \\ a backslash. Before anything else a backslash stands for itself.
fn unescaped(cell: &str) -> String {
    let (mut out, mut chars) = (String::new(), cell.chars());
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some(c @ ('|' | '\\')) => out.push(c),
            other => out.extend(['\\'].into_iter().chain(other)),
        }
    }
    out
}
