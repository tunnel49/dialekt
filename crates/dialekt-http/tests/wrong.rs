//! A specification that isn't so has to fail, also when a testbed answers for it.

use std::path::Path;

use dialekt::{Data, run_in};

#[allow(dead_code)]
mod own;

#[test]
fn a_false_sentence_in_the_specification_fails() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let text = std::fs::read_to_string(root.join("dialekt/spec/testbeds/testbeds.feature")).unwrap();
    let wrong = text.replacen("{so: true}", "{so: false}", 1);
    assert_ne!(wrong, text);
    let outcomes = run_in(&root, &[&own::testbeds(), &Data], &wrong).unwrap();
    let stopped: Vec<_> = outcomes.iter().filter(|o| o.stopped.is_some()).collect();
    assert_eq!(stopped.len(), 1, "{stopped:?}");
    assert_eq!(stopped[0].scenario, "The five questions");
}
