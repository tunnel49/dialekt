//! Runs dialekt's own specifications. Every scenario is a test of its own, and nothing else is here. It is in this crate
//! because the others are all below it, and dialekt's language is about all of them.

use std::path::Path;
use std::process::ExitCode;

use dialekt::{Data, Module};

mod changes;
mod features;
mod itself;
#[path = "../../../dialekt/tests/lamps/mod.rs"]
mod lamps;
mod suite;
mod tasks;
mod testbeds;

fn main() -> ExitCode {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let itself = itself::itself();
    let modules: &[&dyn Module] = &[&itself, &Data];
    let areas = ["dialekt", "changes", "tasks", "testbeds", "gherkin"].map(|area| (area, modules));
    // These are prose, and have ordinary tests.
    let elsewhere = ["embedded", "go"];
    suite::suite(
        &root,
        &suite::Asked::new(std::env::args().skip(1)),
        &areas,
        &elsewhere,
        // Those in openspec/ are in words that the language no longer has.
        &[],
    )
}
