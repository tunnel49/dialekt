//! A specification that isn't so has to fail, also when a testbed answers for it.

use std::path::Path;

use dialekt::{Data, run_in};

#[path = "spec/changes.rs"]
mod changes;
#[path = "spec/features.rs"]
mod features;
#[path = "spec/itself.rs"]
mod itself;
#[path = "../../dialekt/tests/lamps/mod.rs"]
mod lamps;
#[path = "spec/tasks.rs"]
mod tasks;
#[path = "spec/testbeds.rs"]
mod testbeds;

#[test]
fn a_false_sentence_in_the_specification_fails() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let text = std::fs::read_to_string(root.join("dialekt/spec/testbeds/testbeds.feature")).unwrap();
    let wrong = text.replacen("{so: true}", "{so: false}", 1);
    assert_ne!(wrong, text);
    let outcomes = run_in(&root, &[&itself::itself(), &Data], &wrong).unwrap();
    let stopped: Vec<_> = outcomes.iter().filter(|o| o.stopped.is_some()).collect();
    assert_eq!(stopped.len(), 1, "{stopped:?}");
    assert_eq!(stopped[0].scenario, "The five questions");
}
