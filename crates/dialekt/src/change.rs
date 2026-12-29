//! Puts a change into a specification: what a Task adds, replaces and takes away, by the marks in front of its rules and
//! scenarios.

use crate::{Cause, Mistake};

const HEADINGS: [&str; 4] = ["Feature:", "Rule:", "Background:", "Scenario:"];

/// A heading with all that stands under it, down to the next one.
#[derive(Clone, Default)]
struct Piece {
    mark: Option<char>,
    /// The number of the heading's line.
    line: usize,
    /// "Rule: two lamps", without its mark.
    heading: String,
    /// How far from the left the heading stands, or its mark.
    column: usize,
    /// All its lines without the mark. Comments right above the heading come first.
    lines: Vec<String>,
    /// The number of the first of them.
    first: usize,
    /// The empty lines behind it.
    after: Vec<String>,
}

/// A rule with its scenarios, or the feature with those outside the rules. The background belongs to the head.
#[derive(Clone, Default)]
struct Group {
    head: Piece,
    scenarios: Vec<Piece>,
}

/// The specification with the change in it, or every mistake in the change. Nothing else in the text is touched.
pub fn change(specification: &str, change: &str) -> Result<String, Vec<Mistake>> {
    let mut all = groups(specification, false).map_err(|mut mistakes| {
        for m in &mut mistakes {
            m.why = format!("the specification itself can't be read: {}", m.why);
        }
        mistakes
    })?;
    let changes = groups(change, true)?;
    let end = last(&mut all).after.clone();
    let mut mistakes = Vec::new();
    let mut names = Vec::new();
    for (i, group) in changes.into_iter().enumerate() {
        let head = &group.head;
        if i > 0 && names.contains(&head.heading) {
            mistakes.push(told(Cause::TakenName, head, "the change has it already"));
            continue;
        }
        names.push(head.heading.clone());
        if let Err(more) = put(&mut all, group, i == 0) {
            mistakes.extend(more);
        }
    }
    if !mistakes.is_empty() {
        mistakes.sort_by_key(|m| m.line);
        return Err(at_lines(mistakes, change));
    }
    last(&mut all).after = end;
    let pieces = all.iter().flat_map(|g| std::iter::once(&g.head).chain(&g.scenarios));
    let lines: Vec<&str> = pieces
        .flat_map(|p| p.lines.iter().chain(&p.after))
        .map(String::as_str)
        .collect();
    Ok(lines.join("\n"))
}

fn last(all: &mut [Group]) -> &mut Piece {
    let group = all.last_mut().expect("there is a feature");
    group.scenarios.last_mut().unwrap_or(&mut group.head)
}

fn told(cause: Cause, piece: &Piece, why: &str) -> Mistake {
    Mistake::new(cause, "", why).on(piece.line)
}

fn at_lines(mut mistakes: Vec<Mistake>, text: &str) -> Vec<Mistake> {
    for m in &mut mistakes {
        m.at = text.lines().nth(m.line - 1).unwrap_or_default().trim().to_string();
    }
    mistakes
}

/// Puts one rule of the change into the specification, or the scenarios outside its rules.
fn put(all: &mut Vec<Group>, group: Group, outside: bool) -> Result<(), Vec<Mistake>> {
    let head = &group.head;
    let there = if outside {
        (all[0].head.heading == head.heading).then_some(0)
    } else {
        find(all.iter().map(|g| &g.head), head).map_err(|m| vec![m])?
    };
    match (head.mark, there) {
        (Some('+'), None) => {
            let mistakes: Vec<Mistake> = group.scenarios.iter().filter_map(only_new).collect();
            if !mistakes.is_empty() {
                return Err(mistakes);
            }
            let column = all.get(1).map_or(all[0].head.column + 2, |g| g.head.column);
            let mut new = Group {
                head: moved(head, column),
                scenarios: Vec::new(),
            };
            let by = column as isize - head.column as isize;
            for s in &group.scenarios {
                new.scenarios.push(moved(s, s.column.saturating_add_signed(by)));
            }
            behind(last(all), last(std::slice::from_mut(&mut new)));
            all.push(new);
            Ok(())
        }
        (Some('+'), Some(_)) => Err(vec![told(
            Cause::AlreadyThere,
            head,
            "the specification has it already",
        )]),
        (_, None) => Err(vec![told(Cause::NotThere, head, "the specification doesn't have it")]),
        (Some('x'), Some(i)) => {
            let under = head.line - head.first + 1;
            let line = match head.lines[under..].iter().position(|l| !is_nothing(l)) {
                Some(n) => Some(head.first + under + n),
                None => group.scenarios.first().map(|s| s.line),
            };
            if let Some(line) = line {
                let why = "what goes away has only its name";
                return Err(vec![Mistake::new(Cause::StrayLine, "", why).on(line)]);
            }
            all.remove(i);
            Ok(())
        }
        (mark, Some(i)) => {
            let mut mistakes = Vec::new();
            if mark.is_some() {
                let old = &all[i].head;
                let mut new = moved(head, old.column);
                new.after = old.after.clone();
                all[i].head = new;
            } else {
                for (n, line) in head.lines.iter().enumerate() {
                    if head.first + n != head.line
                        && !is_nothing(line)
                        && !all[i].head.lines.iter().any(|l| l.trim() == line.trim())
                    {
                        let why = "this has no mark, and the specification doesn't have it";
                        mistakes.push(Mistake::new(Cause::NotThere, "", why).on(head.first + n));
                    }
                }
            }
            let others = all.iter().flat_map(|g| &g.scenarios).map(|s| s.column).next();
            let column = all[i].scenarios.first().map(|s| s.column).or(others);
            let column = column.unwrap_or(all[i].head.column + 2);
            let mut names = Vec::new();
            for s in &group.scenarios {
                let taken = names.contains(&&s.heading);
                names.push(&s.heading);
                let done = if taken {
                    Err(told(Cause::TakenName, s, "the change has it already"))
                } else {
                    put_scenario(&mut all[i], s, column)
                };
                mistakes.extend(done.err());
            }
            if mistakes.is_empty() { Ok(()) } else { Err(mistakes) }
        }
    }
}

fn put_scenario(group: &mut Group, new: &Piece, column: usize) -> Result<(), Mistake> {
    let there = find(group.scenarios.iter(), new)?;
    match (new.mark, there) {
        (None, _) => Err(told(
            Cause::NoMark,
            new,
            "it is new with +, other than before with ~, or gone with x",
        )),
        (Some('+'), None) => {
            let mut new = moved(new, column);
            behind(group.scenarios.last_mut().unwrap_or(&mut group.head), &mut new);
            group.scenarios.push(new);
            Ok(())
        }
        (Some('+'), Some(_)) => Err(told(Cause::AlreadyThere, new, "the specification has it already")),
        (_, None) => Err(told(Cause::NotThere, new, "the specification doesn't have it")),
        (Some('x'), Some(i)) => {
            let under = new.line - new.first + 1;
            if let Some(n) = new.lines[under..].iter().position(|l| !is_nothing(l)) {
                let why = "what goes away has only its name";
                return Err(Mistake::new(Cause::StrayLine, "", why).on(new.first + under + n));
            }
            group.scenarios.remove(i);
            Ok(())
        }
        (_, Some(i)) => {
            let old = &group.scenarios[i];
            let mut new = moved(new, old.column);
            new.after = old.after.clone();
            group.scenarios[i] = new;
            Ok(())
        }
    }
}

/// Why a scenario can't stand under a new rule.
fn only_new(scenario: &Piece) -> Option<Mistake> {
    match scenario.mark {
        Some('+') => None,
        None => Some(told(Cause::NoMark, scenario, "it is new, so it has a +")),
        Some(_) => Some(told(
            Cause::NotThere,
            scenario,
            "its rule is new, so nothing is there yet",
        )),
    }
}

/// The number of the piece with the same heading.
fn find<'a>(all: impl Iterator<Item = &'a Piece>, wanted: &Piece) -> Result<Option<usize>, Mistake> {
    let mut same = all
        .enumerate()
        .filter(|(_, p)| p.heading == wanted.heading)
        .map(|(i, _)| i);
    match (same.next(), same.next()) {
        (_, Some(_)) => Err(told(
            Cause::TakenName,
            wanted,
            "the specification has two with this name",
        )),
        (first, None) => Ok(first),
    }
}

/// One empty line stands between them, and behind the new one what stood behind the last.
fn behind(last: &mut Piece, new: &mut Piece) {
    new.after = std::mem::replace(&mut last.after, vec![String::new()]);
}

/// The piece with its heading at another column. Everything under it moves as far.
fn moved(piece: &Piece, column: usize) -> Piece {
    let line = |l: &String| {
        if l.trim().is_empty() {
            return l.clone();
        }
        let spaces = l.len() - l.trim_start_matches(' ').len();
        let to = (spaces + column).saturating_sub(piece.column);
        format!("{}{}", " ".repeat(to), &l[spaces..])
    };
    Piece {
        column,
        lines: piece.lines.iter().map(line).collect(),
        ..piece.clone()
    }
}

fn is_nothing(line: &str) -> bool {
    line.trim().is_empty() || line.trim().starts_with('#')
}

/// Reads the text into its pieces. The first group is the feature.
fn groups(text: &str, marked: bool) -> Result<Vec<Group>, Vec<Mistake>> {
    let mut pieces = vec![Piece::default()];
    let mut mistakes = Vec::new();
    let mut inside: Option<&str> = None;
    for (i, line) in text.split('\n').enumerate() {
        let (mark, bare) = if marked && inside.is_none() {
            unmarked(line)
        } else {
            (None, line.to_string())
        };
        let trimmed = bare.trim();
        match inside {
            Some(end) if trimmed.starts_with(end) => inside = None,
            Some(_) => {}
            None => inside = ["\"\"\"", "```"].into_iter().find(|m| trimmed.starts_with(m)),
        }
        let heading = HEADINGS.iter().find(|h| inside.is_none() && trimmed.starts_with(**h));
        if mark.is_some() && matches!(heading, Some(&("Feature:" | "Background:"))) {
            mistakes.push(Mistake::new(Cause::StrayLine, "", "only a rule or a scenario has a mark").on(i + 1));
        }
        if let Some(&kind @ ("Rule:" | "Scenario:")) = heading {
            let last = pieces.last_mut().expect("there is one");
            let above = last
                .lines
                .iter()
                .rev()
                .take_while(|l| l.trim().starts_with(['#', '@']))
                .count();
            let lines = last.lines.split_off(last.lines.len() - above);
            pieces.push(Piece {
                mark,
                line: i + 1,
                heading: format!("{kind} {}", trimmed[kind.len()..].trim()),
                column: bare.len() - bare.trim_start().len(),
                first: i + 1 - lines.len(),
                lines,
                after: Vec::new(),
            });
        }
        let piece = pieces.last_mut().expect("there is one");
        if heading == Some(&"Feature:") && piece.heading.is_empty() {
            piece.heading = trimmed.to_string();
            piece.line = i + 1;
            piece.column = bare.len() - bare.trim_start().len();
        }
        piece.lines.push(bare);
    }
    pieces[0].first = 1;
    let bare: Vec<&str> = pieces.iter().flat_map(|p| &p.lines).map(String::as_str).collect();
    if let Err(stray) = gherkin::parse(&bare.join("\n")) {
        mistakes.extend(
            stray
                .into_iter()
                .map(|m| Mistake::new(Cause::StrayLine, "", m.why).on(m.line)),
        );
    }
    if !mistakes.is_empty() {
        return Err(at_lines(mistakes, text));
    }
    let mut groups: Vec<Group> = Vec::new();
    for mut piece in pieces {
        let empty = piece.lines.iter().rev().take_while(|l| l.trim().is_empty()).count();
        piece.after = piece.lines.split_off(piece.lines.len() - empty);
        if piece.heading.starts_with("Scenario:") {
            groups
                .last_mut()
                .expect("the feature comes first")
                .scenarios
                .push(piece);
        } else {
            groups.push(Group {
                head: piece,
                scenarios: Vec::new(),
            });
        }
    }
    Ok(groups)
}

/// The mark in front of a heading, and the line with the heading in its place.
fn unmarked(line: &str) -> (Option<char>, String) {
    let text = line.trim_start();
    let mark = text.chars().next().filter(|c| ['+', '~', 'x'].contains(c));
    let rest = mark
        .and_then(|c| text.strip_prefix(c)?.strip_prefix(' '))
        .map(str::trim_start);
    match rest.filter(|r| HEADINGS.iter().any(|h| r.starts_with(h))) {
        Some(rest) => (mark, format!("{}{rest}", &line[..line.len() - text.len()])),
        None => (None, line.to_string()),
    }
}
