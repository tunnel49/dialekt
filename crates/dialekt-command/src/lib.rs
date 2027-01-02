//! Runs specifications from the command line.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

// This is here before the code that uses it.
use dialekt_http as _;

const USAGE: &str = "usage: dialekt put <number of the Task> < change.md";

/// Runs the command as the program would, from a folder, and gives the code that the program ends with: 0 if it is done,
/// 1 for errors in what it was given, and 2 for a command line that it can't read.
pub fn command(args: &[String], input: &mut dyn Read, from: &Path, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let task = match args {
        [put, task] if put == "put" && !task.is_empty() && task.chars().all(|c| c.is_ascii_digit()) => {
            task.parse::<u64>()
        }
        _ => return usage(err),
    };
    let Ok(task) = task else { return usage(err) };
    let mut change = String::new();
    if let Err(e) = input.read_to_string(&mut change) {
        let _ = writeln!(err, "the change can't be read: {e}");
        return 1;
    }
    let root = match dialekt::root(None, from) {
        Ok(root) => root,
        Err(why) => {
            let _ = writeln!(err, "{why}");
            return 1;
        }
    };
    let files = match dialekt::put(task, &change, &|path| read(&root, path)) {
        Ok(files) => files,
        Err(errors) => {
            for e in errors {
                let _ = writeln!(err, "line {}: {}: {}", e.line, e.cause, e.why);
            }
            return 1;
        }
    };
    for (path, text) in files {
        let done = match &text {
            Some(text) => write(&root, &path, text),
            None => remove(&root, &path),
        };
        if let Err(e) = done {
            let _ = writeln!(err, "{path} can't be written: {e}");
            return 1;
        }
        let mark = if text.is_none() { "x " } else { "" };
        let _ = writeln!(out, "{mark}{path}");
    }
    0
}

fn usage(err: &mut dyn Write) -> u8 {
    let _ = writeln!(err, "{USAGE}");
    2
}

/// The text of a file, or none if it isn't there. A path that leads out of the root is an error, also through a link.
fn read(root: &Path, path: &str) -> Result<Option<String>, String> {
    let file = checked(root, path)?;
    match std::fs::read_to_string(&file) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound && std::fs::symlink_metadata(&file).is_err() => Ok(None),
        Err(e) => Err(format!("{path} can't be read: {e}")),
    }
}

/// The place of a file below the root. The nearest folder or file that exists must lie inside the root.
fn checked(root: &Path, path: &str) -> Result<PathBuf, String> {
    let root = root.canonicalize().map_err(|e| format!("{}: {e}", root.display()))?;
    let file = root.join(path);
    let mut near = file.as_path();
    while std::fs::symlink_metadata(near).is_err() {
        near = near.parent().ok_or_else(|| format!("{path} is nowhere"))?;
    }
    let real = near
        .canonicalize()
        .map_err(|e| format!("{path} can't be followed: {e}"))?;
    if !real.starts_with(&root) {
        return Err(format!("{path} leads out of the repository"));
    }
    Ok(file)
}

fn write(root: &Path, path: &str, text: &str) -> Result<(), String> {
    let file = checked(root, path)?;
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    }
    std::fs::write(file, text).map_err(|e| e.to_string())
}

fn remove(root: &Path, path: &str) -> Result<(), String> {
    std::fs::remove_file(checked(root, path)?).map_err(|e| e.to_string())
}
