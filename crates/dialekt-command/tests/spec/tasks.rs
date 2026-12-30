//! The code behind the words about putting the change of a Task into a repository.

use dialekt::{Code, Part, put};
use yaml_serde::{Mapping, Value};

/// The files are a value, so nothing is kept between two steps.
pub fn tasks<S>(code: Code<S>) -> Code<S> {
    code.gives("no_files", |_, _| Ok(Part::Value(Value::Mapping(Mapping::new()))))
        .gives("put", |_, args| {
            let [Part::Value(task), Part::Value(Value::Mapping(files)), change] = args else {
                return Err("this isn't a Task, files and a change".to_string());
            };
            let task = task.as_u64().ok_or("the Task's number isn't a number")?;
            let change = change.text()?;
            let read = |path: &str| Ok(files.get(path).and_then(Value::as_str).map(str::to_string));
            let (written, errors) = match put(task, change, &read) {
                Ok(written) => (written, Vec::new()),
                Err(errors) => (Vec::new(), errors),
            };
            let mut all = files.clone();
            // The last block of a docstring has no newline at its end, so the files are told that way. The command
            // writes every file with one.
            let last = written.len().saturating_sub(1);
            for (i, (path, text)) in written.into_iter().enumerate() {
                let text = if i == last { text.trim_end_matches('\n') } else { &text };
                all.insert(path.into(), text.to_string().into());
            }
            let errors = errors.iter().map(|m| {
                let mut row = Mapping::new();
                row.insert("line".into(), (m.line as u64).into());
                row.insert("cause".into(), m.cause.to_string().into());
                Value::Mapping(row)
            });
            let mut outcome = Mapping::new();
            outcome.insert("text".into(), "".into());
            outcome.insert("files".into(), Value::Mapping(all));
            outcome.insert("errors".into(), errors.collect());
            Ok(Part::Value(Value::Mapping(outcome)))
        })
}
