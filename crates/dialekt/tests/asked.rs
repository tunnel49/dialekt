//! Which scenarios a test runs, by the words behind `cargo test --`.

#[allow(dead_code)]
mod suite;
use suite::Asked;

/// Of three scenarios, the numbers of those that run.
fn runs(words: &str) -> Vec<usize> {
    let asked = Asked::new(words.split_terminator(',').map(str::to_string));
    let all: [(&str, &[&str]); 3] = [
        ("runs: One of each", &["task-55"]),
        ("runs: One goes away", &["task-551", "slow"]),
        ("runs: Marks that don't fit", &[]),
    ];
    let wants =
        |(name, tags): &(&str, &[&str])| asked.wants(name, &tags.iter().map(|t| t.to_string()).collect::<Vec<_>>());
    (1..=3).filter(|i| wants(&all[i - 1])).collect()
}

#[test]
fn all_run_if_nothing_is_asked_for() {
    assert_eq!(runs(""), [1, 2, 3]);
    assert_eq!(runs("--nocapture,--test-threads,1"), [1, 2, 3]);
}

#[test]
fn a_word_is_a_part_of_the_name() {
    assert_eq!(runs("One"), [1, 2]);
    assert_eq!(runs("One of each,Marks"), [1, 3]);
    assert_eq!(runs("--exact,runs: One of each"), [1]);
    assert_eq!(runs("--exact,One of each"), [0; 0]);
}

#[test]
fn a_tag_is_compared_whole() {
    assert_eq!(runs("@task-55"), [1]);
    assert_eq!(runs("@task-55,@slow"), [1, 2]);
    assert_eq!(runs("--skip,@slow"), [1, 3]);
    assert_eq!(runs("One,--skip,@slow"), [1]);
}

#[test]
fn a_tag_that_no_scenario_has_is_told() {
    let tags = ["task-55".to_string()].into();
    let unknown = |words: &[&str]| {
        let asked = Asked::new(words.iter().map(|w| w.to_string()));
        asked.unknown_tag(&tags).map(str::to_string)
    };
    assert_eq!(unknown(&["@task-55", "@task-5"]), Some("task-5".to_string()));
    assert_eq!(unknown(&["@task-55", "each", "--skip", "@slow"]), None);
}
