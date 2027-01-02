//! Reads the change of a Task: files, each by its path between backticks and a block below it. It gives the new text of
//! each file, or every error in the change.

use crate::{Cause, Error, change};

/// A block that is closed.
struct Block {
    /// The number of the line of its opening fence.
    fence: usize,
    lines: Vec<String>,
}

/// The new text of each file by its path, in the order of the change, or all errors. A file that goes away has `None`
/// for a text. `read` gives the text of a file as it
/// stands, `None` if there is none, or why it can't be read.
pub fn put(
    task: u64,
    change: &str,
    read: &dyn Fn(&str) -> Result<Option<String>, String>,
) -> Result<Vec<(String, Option<String>)>, Vec<Error>> {
    let text = change.replace("\r\n", "\n");
    let lines: Vec<&str> = text.split('\n').collect();
    let mut errors = Vec::new();
    let mut files: Vec<(String, Option<String>)> = Vec::new();
    let mut paths: Vec<(String, usize)> = Vec::new();
    let mut seen = false;
    let mut i = 0;
    while i < lines.len() {
        let trimmed = lines[i].trim();
        i += 1;
        let here = i;
        if trimmed.is_empty() {
            continue;
        }
        seen = true;
        if let Some(path) = trimmed.strip_prefix("x ").and_then(|p| path_of(p.trim_start())) {
            if !is_below(path) {
                let why = "the path isn't one below dialekt/";
                fail(&mut errors, &lines, here, Cause::NoFile, why);
            } else if paths.iter().any(|(p, _)| p == path) {
                let why = "the change has this file already";
                fail(&mut errors, &lines, here, Cause::TakenName, why);
            } else {
                paths.push((path.to_string(), here));
                match read(path) {
                    Err(why) => fail(&mut errors, &lines, here, Cause::NoFile, &why),
                    Ok(None) => fail(&mut errors, &lines, here, Cause::NotThere, "there is no such file"),
                    Ok(Some(_)) => files.push((path.to_string(), None)),
                }
            }
            continue;
        }
        let path = path_of(trimmed);
        let at = if path.is_some() {
            // Only empty lines may stand between the path and its block.
            let mut next = i;
            while next < lines.len() && lines[next].trim().is_empty() {
                next += 1;
            }
            next
        } else {
            i - 1
        };
        if at >= lines.len() || fence(lines[at]).is_none() {
            let why = if path.is_some() {
                "this path has no block"
            } else {
                "this is not part of a file"
            };
            fail(&mut errors, &lines, i, Cause::StrayText, why);
            continue;
        }
        let Some(block) = block(&lines, at) else {
            fail(
                &mut errors,
                &lines,
                at + 1,
                Cause::StrayText,
                "this block is never closed",
            );
            break;
        };
        i = at + block.lines.len() + 2;
        let Some(path) = path else {
            fail(
                &mut errors,
                &lines,
                block.fence,
                Cause::NoFile,
                "this block has no path above it",
            );
            continue;
        };
        if !is_below(path) {
            fail(
                &mut errors,
                &lines,
                here,
                Cause::NoFile,
                "the path isn't one below dialekt/",
            );
        } else if paths.iter().any(|(p, _)| p == path) {
            fail(
                &mut errors,
                &lines,
                here,
                Cause::TakenName,
                "the change has this file already",
            );
        } else {
            paths.push((path.to_string(), here));
            match read(path) {
                Err(why) => fail(&mut errors, &lines, here, Cause::NoFile, &why),
                Ok(old) => {
                    let new = if path.starts_with("dialekt/spec/") && path.ends_with(".feature") {
                        with_marks(task, &block, old.as_deref().unwrap_or(""), path, here)
                    } else {
                        Ok(block.lines.join("\n"))
                    };
                    match new {
                        Ok(mut text) => {
                            if !text.is_empty() && !text.ends_with('\n') {
                                text.push('\n');
                            }
                            files.push((path.to_string(), Some(text)));
                        }
                        Err(more) => {
                            for mut m in more {
                                m.at = lines.get(m.line - 1).map_or("", |l| l.trim()).to_string();
                                errors.push(m);
                            }
                        }
                    }
                }
            }
        }
    }
    // A file can't be below another file of the same change.
    for (path, here) in &paths {
        if paths.iter().any(|(other, _)| path.starts_with(&format!("{other}/"))) {
            let why = "a file of the change is above this path, so it can't be a folder";
            fail(&mut errors, &lines, *here, Cause::NoFile, why);
        }
    }
    if !seen {
        let mut error = Error::new(Cause::NoFile, "", "the change is empty").on(1);
        error.at = String::new();
        errors.push(error);
    }
    if errors.is_empty() {
        return Ok(files);
    }
    errors.sort_by_key(|m| m.line);
    Err(errors)
}

/// `a/b` between backticks, and nothing else on the line.
fn path_of(line: &str) -> Option<&str> {
    let path = line.strip_prefix('`')?.strip_suffix('`')?;
    (!path.is_empty() && !path.contains('`')).then_some(path)
}

fn is_below(path: &str) -> bool {
    let Some(rest) = path.strip_prefix("dialekt/") else {
        return false;
    };
    !rest.is_empty()
        && rest
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
}

/// The number of backticks that open a block: at most three spaces, then three backticks or more, as on GitHub.
fn fence(line: &str) -> Option<usize> {
    let line = line.trim_end_matches('\r');
    let spaces = line.len() - line.trim_start_matches(' ').len();
    let line = &line[spaces..];
    let n = line.len() - line.trim_start_matches('`').len();
    (spaces <= 3 && n >= 3).then_some(n)
}

/// The block that opens at a line, if it is closed: a line of as many backticks or more, and nothing else.
fn block(lines: &[&str], at: usize) -> Option<Block> {
    let n = fence(lines[at])?;
    let end = lines[at + 1..]
        .iter()
        .position(|l| fence(l).is_some_and(|m| m >= n) && l.trim().chars().all(|c| c == '`'))?;
    Some(Block {
        fence: at + 1,
        lines: lines[at + 1..at + 1 + end].iter().map(|l| l.to_string()).collect(),
    })
}

/// The change of one specification, with the tag of the Task on what is new or replaced.
fn with_marks(task: u64, block: &Block, old: &str, path: &str, at: usize) -> Result<String, Vec<Error>> {
    if block.lines.iter().all(|l| l.trim().is_empty()) {
        let why = "the block of a specification is empty";
        return Err(vec![Error::new(Cause::NoFile, "", why).on(block.fence)]);
    }
    let whole = block.lines.iter().any(|l| l.trim_start().starts_with("+ Feature:"));
    let mut tagged: Vec<String> = Vec::new();
    // For each line of `tagged`, the number of the line of the change that it comes from.
    let mut from: Vec<usize> = Vec::new();
    let mut inside: Option<&str> = None;
    for (n, line) in block.lines.iter().enumerate() {
        let trimmed = line.trim();
        let mut heading = None;
        match inside {
            Some(end) if trimmed.starts_with(end) => inside = None,
            Some(_) => {}
            None => {
                inside = ["\"\"\"", "```"].into_iter().find(|m| trimmed.starts_with(m));
                heading = scenario(trimmed);
            }
        }
        let new = heading.is_some_and(|mark| mark.map_or(whole, |m| m != 'x'));
        if new && !has_task_tag(&tagged) {
            let spaces = line.len() - line.trim_start().len();
            tagged.push(format!("{}@task_{task}", &line[..spaces]));
            from.push(block.fence + n + 1);
        }
        tagged.push(line.clone());
        from.push(block.fence + n + 1);
    }
    let text = tagged.join("\n");
    if old.trim().is_empty() && !whole {
        let first = tagged.iter().position(|l| l.contains("Feature:")).unwrap_or(0);
        let why = "the specification doesn't exist";
        return Err(vec![Error::new(Cause::NotThere, "", why).on(from[first])]);
    }
    // An error in the specification on disk has the line of that file: it stands at the path, and says which line.
    let itself = "the specification itself can't be read:";
    change(old, &text).map_err(|errors| {
        errors
            .into_iter()
            .map(|m| match m.why.strip_prefix(itself) {
                Some(why) => Error {
                    line: at,
                    why: format!("{path}, line {}:{why}", m.line),
                    ..m
                },
                None => Error {
                    line: from.get(m.line.wrapping_sub(1)).copied().unwrap_or(block.fence),
                    ..m
                },
            })
            .collect::<Vec<_>>()
    })
}

/// If the line is a heading of a scenario: its mark, if it has one.
fn scenario(line: &str) -> Option<Option<char>> {
    let mark = line.chars().next().filter(|c| ['+', '~', 'x'].contains(c));
    let rest = match mark {
        Some(_) => line[1..].strip_prefix(' ')?.trim_start().to_string(),
        None => line.to_string(),
    };
    rest.starts_with("Scenario:").then_some(mark)
}

/// Whether the lines right above have a tag of a Task.
fn has_task_tag(above: &[String]) -> bool {
    above
        .iter()
        .rev()
        .map(|l| l.trim())
        .take_while(|l| l.starts_with(['@', '#']))
        .filter(|l| l.starts_with('@'))
        .flat_map(|l| l.split('#').next().unwrap_or("").split_whitespace())
        .any(|tag| {
            tag.strip_prefix("@task_")
                .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
        })
}

fn fail(errors: &mut Vec<Error>, lines: &[&str], line: usize, cause: Cause, why: &str) {
    let mut error = Error::new(cause, "", why).on(line);
    error.at = lines[line - 1].trim().to_string();
    errors.push(error);
}
