//! Runs the specifications of the language, of changes and of reading Gherkin. Every scenario is a test of its own, and nothing else is here.

use std::path::Path;
use std::process::ExitCode;

use dialekt::{Data, Module};

mod changes;
mod features;
mod itself;
#[path = "../lamps/mod.rs"]
mod lamps;
mod suite;

fn main() -> ExitCode {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let (itself, changes, features) = (itself::itself(), changes::changes(), features::features());
    let language: &[&dyn Module] = &[&itself, &Data];
    let changes: &[&dyn Module] = &[&changes, &Data];
    let features: &[&dyn Module] = &[&features, &Data];
    // Until openspec/ is gone, its scenarios are run too. Those about changes are in words that the language no longer has.
    let old = [("openspec/specs/dialekt/spec.md", language)];
    let areas = [("dialekt", language), ("changes", changes), ("gherkin", features)];
    // dialekt-http runs the testbeds. No language has the words of the others yet, so they have ordinary tests.
    let elsewhere = ["testbeds", "embedded", "go"];
    suite::suite(
        &root,
        &suite::Asked::new(std::env::args().skip(1)),
        &areas,
        &elsewhere,
        &old,
    )
}
