//! Runs every scenario as a test of its own, in place of Cargo's harness. Its name has the tags in front, and then stands
//! as in the feature: `spec::task_55::dialekt::runs::It stops at the first failure`. It takes the words of `cargo test`
//! as Cargo's harness does, but a tag is compared whole:
//!
//! - `cargo test --test spec` runs all scenarios, and nothing else.
//! - `cargo test --test spec "first failure"` runs those with that in their name.
//! - `cargo test --test spec task_55` runs those with the tag `@task_55`, and not those with `@task_551`.
//! - `cargo test --test spec -- --skip slow` leaves out those with the tag `@slow`.
//!
//! Nothing here is about dialekt itself, so that any repository can use it as it is. `main.rs` lists the specifications.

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

    /// Whether a scenario with this name and these tags runs. The other tags are those that a word can also mean.
    pub fn wants(&self, name: &str, tags: &[String], all: &BTreeSet<String>) -> bool {
        let fits = |word: &String| {
            let tag = word.trim_end_matches("::");
            if tag == "slow" || is_task(tag) || all.contains(tag) {
                return tags.iter().any(|t| t == tag);
            }
            let full = full_name(name, tags);
            if self.exact {
                full == *word
            } else {
                full.contains(word.as_str())
            }
        };
        // No scenario is ever ignored, so there is none to run where only those are asked for.
        !self.ignored && (self.words.is_empty() || self.words.iter().any(fits)) && !self.skip.iter().any(fits)
    }

    /// The first Task that was asked for and that no scenario names. Running nothing would pass.
    pub fn unknown_task(&self, all: &BTreeSet<String>) -> Option<&str> {
        let mut words = self.words.iter().map(|w| w.trim_end_matches("::"));
        words.find(|w| is_task(w) && !all.contains(*w))
    }
}

fn is_task(word: &str) -> bool {
    let number = word.strip_prefix("task_");
    number.is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
}

/// The name of the test: that of the scenario, with its tags in front, each of them once.
fn full_name(name: &str, tags: &[String]) -> String {
    let once = tags.iter().enumerate().filter(|(i, t)| !tags[..*i].contains(t));
    let tags: String = once.map(|(_, t)| format!("{t}::")).collect();
    format!("spec::{tags}{name}")
}

/// Where a specification stands: `dialekt::runs`, or only the area if its feature has the same name.
fn module(path: &Path) -> String {
    let parts: Vec<_> = path.iter().map(|p| p.to_string_lossy()).collect();
    match &parts[..] {
        [_, _, area, file] if file != "spec.md" => match file.trim_end_matches(".feature") {
            feature if feature == area => feature.to_string(),
            feature => format!("{area}::{feature}"),
        },
        // Until openspec/ is gone, both are run.
        [openspec, _, area, _] => format!("{openspec}::{}", area),
        _ => panic!("{} isn't the path of a specification", path.display()),
    }
}

/// Runs the specifications at these paths, each with its modules. The root is that of the repository.
pub fn suite(root: &Path, asked: &Asked, specifications: &[(PathBuf, &[&dyn Module])]) -> ExitCode {
    let all = all_tags(root);
    if let Some(task) = asked.unknown_task(&all) {
        println!("\nno scenario in {SPECIFICATIONS} has the tag @{task}\n");
        return ExitCode::FAILURE;
    }
    let (mut passed, mut left_out, mut failed) = (0, 0, Vec::new());
    for (path, modules) in specifications {
        let text = std::fs::read_to_string(root.join(path)).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let (mut names, mut seen) = (Vec::new(), 0);
        let outcomes = run_only(root, modules, &text, |scenario, tags| {
            seen += 1;
            let name = format!("{}::{}", module(path), scenario);
            let wanted = asked.wants(&name, tags, &all);
            left_out += usize::from(!wanted);
            let name = full_name(&name, tags);
            if wanted && asked.list {
                println!("{name}: test");
            } else if wanted {
                names.push(name);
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
