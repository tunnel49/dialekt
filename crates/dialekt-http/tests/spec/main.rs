//! Runs the specification of the testbeds. Every scenario is a test of its own, and nothing else is here.

use std::path::Path;
use std::process::ExitCode;

use dialekt::{Data, Module};

#[path = "../../../dialekt/tests/lamps/mod.rs"]
mod lamps;
#[path = "../../../dialekt/tests/spec/suite.rs"]
mod suite;
mod testbeds;

fn main() -> ExitCode {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let testbeds = testbeds::testbeds();
    let modules: &[&dyn Module] = &[&testbeds, &Data];
    // Until openspec/ is gone, both are run.
    let old = [("openspec/specs/dialekt-http/spec.md", modules)];
    let areas = [("testbeds", modules)];
    // dialekt runs the first two, and the others have ordinary tests.
    let elsewhere = ["dialekt", "changes", "gherkin", "embedded", "go"];
    suite::suite(
        &root,
        &suite::Asked::new(std::env::args().skip(1)),
        &areas,
        &elsewhere,
        &old,
    )
}
