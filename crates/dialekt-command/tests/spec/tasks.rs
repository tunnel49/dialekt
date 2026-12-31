//! The code behind the words about putting the change of a Task into a repository. A repository is a real one in a
//! folder of its own, which goes away with the scenario. Only the command changes it.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use dialekt::{Code, Part, texts};
use dialekt_command::command;
use yaml_serde::{Mapping, Value};

use crate::itself::Desk;

pub fn tasks(code: Code<Desk>) -> Code<Desk> {
    code.introduces("add_repository", |desk, args| desk.repositories.add(args))
        .reads("read_repository", |desk, args| desk.repositories.read(args))
        .checks("check_changed", |desk, args| desk.repositories.changed(args))
        .gives("put", |desk, args| desk.repositories.put(args))
}

/// A repository on the disk, with the files that it was given.
struct Repository {
    folder: PathBuf,
    given: BTreeMap<String, String>,
}

impl Drop for Repository {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

/// The repositories of a scenario, each known by its number.
#[derive(Default)]
pub struct Repositories(Vec<Repository>);

impl Repositories {
    fn get(&self, thing: &Part) -> Result<&Repository, String> {
        let at = thing.text()?.parse::<usize>().ok();
        at.and_then(|i| self.0.get(i))
            .ok_or("there is no such repository".to_string())
    }

    fn add(&mut self, args: &[Part]) -> Result<String, String> {
        static COUNT: AtomicUsize = AtomicUsize::new(0);
        let told = |e: std::io::Error| e.to_string();
        let name = format!(
            "dialekt-repository-{}-{}",
            std::process::id(),
            COUNT.fetch_add(1, Ordering::Relaxed)
        );
        let folder = std::env::temp_dir().join(name);
        std::fs::create_dir_all(folder.join(".git")).map_err(told)?;
        let mut repository = Repository {
            folder: folder.canonicalize().map_err(told)?,
            given: BTreeMap::new(),
        };
        if let Part::Value(Value::Mapping(files)) = &args[0] {
            for (path, text) in files {
                let (Some(path), Some(text)) = (path.as_str(), text.as_str()) else {
                    return Err("a path and a text belong here".to_string());
                };
                let file = repository.folder.join(path);
                std::fs::create_dir_all(file.parent().unwrap()).map_err(told)?;
                std::fs::write(file, text).map_err(told)?;
                repository.given.insert(path.to_string(), text.to_string());
            }
        }
        self.0.push(repository);
        Ok((self.0.len() - 1).to_string())
    }

    fn read(&self, args: &[Part]) -> Result<Part, String> {
        let [_, field] = texts(args)?;
        if field != "files" {
            return Err(format!("a repository has no {field}"));
        }
        let files = files(&self.get(&args[0])?.folder)?;
        Ok(Part::Value(Value::Mapping(
            files
                .into_iter()
                .map(|(p, t)| (p.into(), t.into()))
                .collect::<Mapping>(),
        )))
    }

    fn changed(&self, args: &[Part]) -> Result<bool, String> {
        let repository = self.get(&args[0])?;
        let same = files(&repository.folder)? == repository.given;
        Ok(!same == args[1].so()?)
    }

    fn put(&self, args: &[Part]) -> Result<Part, String> {
        let [Part::Value(task), repository, change] = args else {
            return Err("this isn't a Task, a repository and a change".to_string());
        };
        let task = task.as_u64().ok_or("the Task's number isn't a number")?.to_string();
        let folder = &self.get(repository)?.folder;
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let args = ["put".to_string(), task];
        let code = command(&args, &mut change.text()?.as_bytes(), folder, &mut out, &mut err);
        let (out, err) = (String::from_utf8_lossy(&out), String::from_utf8_lossy(&err));
        let mut errors = Vec::new();
        for told in err.lines() {
            let found = told.strip_prefix("line ").and_then(|t| t.split_once(": "));
            let found = found.and_then(|(n, t)| Some((n.parse::<u64>().ok()?, t.split(": ").next()?)));
            let (line, cause) = found.ok_or_else(|| format!("the command told: {told}"))?;
            let mut row = Mapping::new();
            row.insert("line".into(), line.into());
            row.insert("cause".into(), cause.into());
            errors.push(Value::Mapping(row));
        }
        if code != 0 && errors.is_empty() {
            return Err(format!("the command ended with {code}"));
        }
        let mut report = Mapping::new();
        report.insert("printed".into(), out.lines().collect::<Vec<_>>().into());
        report.insert("errors".into(), errors.into());
        Ok(Part::Value(Value::Mapping(report)))
    }
}

/// The files below a folder by their paths, without `.git`.
fn files(folder: &Path) -> Result<BTreeMap<String, String>, String> {
    fn walk(root: &Path, at: &Path, all: &mut BTreeMap<String, String>) -> Result<(), String> {
        let told = |e: std::io::Error| e.to_string();
        for entry in std::fs::read_dir(at).map_err(told)? {
            let path = entry.map_err(told)?.path();
            if path.is_dir() {
                if path != root.join(".git") {
                    walk(root, &path, all)?;
                }
            } else {
                let name = path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
                all.insert(name, std::fs::read_to_string(&path).map_err(told)?);
            }
        }
        Ok(())
    }
    let mut all = BTreeMap::new();
    walk(folder, folder, &mut all)?;
    Ok(all)
}
