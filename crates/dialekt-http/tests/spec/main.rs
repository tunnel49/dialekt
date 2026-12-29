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
    let all = [
        "dialekt/spec/testbeds/testbeds.feature",
        // Until openspec/ is gone, both are run.
        "openspec/specs/dialekt-http/spec.md",
    ];
    let all = all.map(|path| (path.into(), modules));
    suite::suite(&root, &suite::Asked::new(std::env::args().skip(1)), &all)
}
