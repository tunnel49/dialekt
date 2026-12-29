//! Runs the specifications of the language and of changes. Every scenario is a test of its own, and nothing else is here.

use std::path::Path;
use std::process::ExitCode;

use dialekt::{Data, Module};

mod changes;
mod itself;
#[path = "../lamps/mod.rs"]
mod lamps;
mod suite;

fn main() -> ExitCode {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let (itself, changes) = (itself::itself(), changes::changes());
    let language: &[&dyn Module] = &[&itself, &Data];
    let changes: &[&dyn Module] = &[&changes, &Data];
    let features = suite::features(&root, "dialekt/spec/dialekt");
    let mut all: Vec<_> = features.into_iter().map(|path| (path, language)).collect();
    all.extend([
        ("dialekt/spec/changes/changes.feature".into(), changes),
        // Until openspec/ is gone, both are run.
        ("openspec/specs/dialekt/spec.md".into(), language),
        ("openspec/specs/changes-in-a-task/spec.md".into(), changes),
    ]);
    suite::suite(&root, &suite::Asked::new(std::env::args().skip(1)), &all)
}
