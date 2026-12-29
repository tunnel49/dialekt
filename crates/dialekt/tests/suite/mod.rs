//! Runs every scenario as a test of its own, in place of Cargo's harness. It takes the words behind
//! `cargo test --tests --` as that one does, and besides them tags:
//!
//! - `"One of each"` runs the scenarios with that in their name.
//! - `@task-55` runs those with that tag, and a second word adds those that it fits.
//! - `--skip @slow` leaves those out.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use dialekt::{Module, run_only};

const SPECIFICATIONS: &str = "dialekt/spec";

/// What was asked for on the command line.
#[derive(Default)]
pub struct Asked {
    words: Vec<String>,
    skip: Vec<String>,
    list: bool,
    exact: bool,
    ignored: bool,
}

impl Asked {
    pub fn new(args: impl IntoIterator<Item = String>) -> Asked {
        let (mut asked, mut args) = (Asked::default(), args.into_iter());
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--skip" => asked.skip.extend(args.next()),
                "--list" => asked.list = true,
                "--exact" => asked.exact = true,
                "--ignored" => asked.ignored = true,
                // Cargo's harness has these too, with a value behind them. They change nothing here.
                "--test-threads" | "--format" | "--color" | "--logfile" => drop(args.next()),
                a if a.starts_with('-') => {}
                _ => asked.words.push(arg),
            }
        }
        asked
    }

    /// A tag is compared whole, and anything else can be a part of the name.
    pub fn wants(&self, name: &str, tags: &[String]) -> bool {
        let fits = |word: &String| match word.strip_prefix('@') {
            Some(tag) => tags.iter().any(|t| t == tag),
            None if self.exact => name == word,
            None => name.contains(word.as_str()),
        };
        // No scenario is ever ignored, so there is none to run where only those are asked for.
        !self.ignored && (self.words.is_empty() || self.words.iter().any(fits)) && !self.skip.iter().any(fits)
    }

    /// The first tag that was asked for and that no scenario has. Running nothing would pass.
    pub fn unknown_tag(&self, tags: &BTreeSet<String>) -> Option<&str> {
        let mut asked = self.words.iter().filter_map(|w| w.strip_prefix('@'));
        asked.find(|t| !tags.contains(*t))
    }
}

/// Runs the specifications at these paths, each with its modules. The root is that of the repository.
pub fn suite(root: &Path, asked: &Asked, specifications: &[(PathBuf, &[&dyn Module])]) -> ExitCode {
    if let Some(tag) = asked.unknown_tag(&all_tags(root)) {
        println!("\nno scenario in {SPECIFICATIONS} has the tag @{tag}\n");
        return ExitCode::FAILURE;
    }
    let (mut passed, mut left_out, mut failed) = (0, 0, Vec::new());
    for (path, modules) in specifications {
        let text = std::fs::read_to_string(root.join(path)).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let (mut names, mut seen) = (Vec::new(), 0);
        let outcomes = run_only(root, modules, &text, |scenario, tags| {
            seen += 1;
            let tagged: String = tags
                .iter()
                .collect::<BTreeSet<_>>()
                .iter()
                .map(|t| format!(" @{t}"))
                .collect();
            let name = format!("{}: {scenario}", path.display());
            let wanted = asked.wants(&name, tags);
            left_out += usize::from(!wanted);
            if wanted && asked.list {
                println!("{name}{tagged}: test");
            } else if wanted {
                names.push(name + &tagged);
            }
            wanted && !asked.list
        });
        let outcomes = match outcomes {
            Ok(outcomes) => outcomes,
            Err(mistakes) => {
                let all = mistakes.iter().map(|m| format!("{}:{}: {m}", path.display(), m.line));
                failed.extend(all);
                continue;
            }
        };
        // One that dialekt doesn't see would be missed by nobody, so they are counted in another way.
        let heading = if path.ends_with("spec.md") {
            "#### Scenario: "
        } else {
            "    Scenario: "
        };
        let headings = text.lines().filter(|l| l.starts_with(heading)).count();
        if seen != headings {
            failed.push(format!(
                "{}: {headings} scenarios, and dialekt sees {seen}",
                path.display()
            ));
        }
        for (outcome, name) in outcomes.iter().zip(names) {
            println!(
                "test {name} ... {}",
                if outcome.stopped.is_none() { "ok" } else { "FAILED" }
            );
            match &outcome.stopped {
                None => passed += 1,
                Some(s) => failed.push(format!("{}:{}: {outcome}", path.display(), s.line)),
            }
        }
    }
    if asked.list {
        return ExitCode::from(u8::from(!failed.is_empty()));
    }
    for f in &failed {
        println!("\n{f}");
    }
    let (result, code) = match failed.len() {
        0 => ("ok", ExitCode::SUCCESS),
        _ => ("FAILED", ExitCode::FAILURE),
    };
    println!(
        "\ntest result: {result}. {passed} passed; {} failed; {left_out} filtered out\n",
        failed.len()
    );
    code
}

/// The features in a folder, by their names.
pub fn features(root: &Path, folder: &str) -> Vec<PathBuf> {
    let files = std::fs::read_dir(root.join(folder)).unwrap().map(|f| f.unwrap());
    let names = files.map(|f| Path::new(folder).join(f.file_name()));
    let mut all: Vec<PathBuf> = names
        .filter(|f| f.extension().is_some_and(|e| e == "feature"))
        .collect();
    assert!(!all.is_empty(), "{folder} has no feature");
    all.sort();
    all
}

/// The tags of all scenarios in the areas of this folder, also those that other tests run.
fn all_tags(root: &Path) -> BTreeSet<String> {
    let areas = std::fs::read_dir(root.join(SPECIFICATIONS))
        .unwrap()
        .map(|f| f.unwrap());
    let areas = areas.filter(|a| a.path().is_dir()).map(|a| a.file_name());
    let files = areas.flat_map(|a| features(root, &format!("{SPECIFICATIONS}/{}", a.display())));
    let read = |f: PathBuf| gherkin::parse(&std::fs::read_to_string(root.join(f)).unwrap()).ok();
    // One that can't be read is told by the test that runs it.
    let groups = files.filter_map(read).flat_map(|f| [vec![f.outside], f.rules].concat());
    groups.flat_map(|g| g.scenarios).flat_map(|s| s.tags).collect()
}
