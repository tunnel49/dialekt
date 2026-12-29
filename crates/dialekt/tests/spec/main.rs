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
    // Until openspec/ is gone, both are run.
    let old = [
        ("openspec/specs/dialekt/spec.md", language),
        ("openspec/specs/changes-in-a-task/spec.md", changes),
    ];
    let areas = [("dialekt", language), ("changes", changes)];
    // dialekt-http runs the testbeds. No language has the words of the others yet, so they have ordinary tests.
    let elsewhere = ["testbeds", "gherkin", "embedded", "go"];
    suite::suite(
        &root,
        &suite::Asked::new(std::env::args().skip(1)),
        &areas,
        &elsewhere,
        &old,
    )
}
