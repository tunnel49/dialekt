//! Which scenarios a test runs, by the words of `cargo test`.

#[allow(dead_code)]
#[path = "spec/suite.rs"]
mod suite;
use suite::{Asked, in_no_area};

/// Of four scenarios, the numbers of those that run.
fn runs(words: &str) -> Vec<usize> {
    let asked = Asked::new(words.split_terminator(',').map(str::to_string));
    let all: [(&str, &[&str]); 4] = [
        ("changes::One of each", &["task_55"]),
        ("changes::One rule goes away", &["task_551", "slow"]),
        ("dialekt::runs::A slow lamp", &["new"]),
        ("dialekt::runs::A new lamp", &[]),
    ];
    let tags = |i: usize| all[i].1.iter().map(|t| t.to_string());
    let known = (0..4).flat_map(tags).collect();
    let wants = |i: &usize| asked.wants(all[i - 1].0, &tags(i - 1).collect::<Vec<_>>(), &known);
    (1..=4).filter(wants).collect()
}

#[test]
fn all_run_if_nothing_is_asked_for() {
    assert_eq!(runs(""), [1, 2, 3, 4]);
    assert_eq!(runs("--nocapture,--test-threads,1"), [1, 2, 3, 4]);
}

#[test]
fn a_word_is_a_part_of_the_name() {
    assert_eq!(runs("One "), [1, 2]);
    assert_eq!(runs("dialekt::runs"), [3, 4]);
    assert_eq!(runs("each,lamp"), [1, 3, 4]);
    assert_eq!(runs("spec::"), [1, 2, 3, 4]);
    assert_eq!(runs("--exact,spec::task_55::changes::One of each"), [1]);
    assert_eq!(runs("--exact,One of each"), [0; 0]);
}

#[test]
fn a_tag_is_compared_whole() {
    assert_eq!(runs("task_55"), [1]);
    assert_eq!(runs("task_55::"), [1]);
    assert_eq!(runs("task_5"), [0; 0]);
    assert_eq!(runs("slow"), [2]);
    assert_eq!(runs("new"), [3]);
    assert_eq!(runs("task_55,slow"), [1, 2]);
    assert_eq!(runs("--skip,slow"), [1, 3, 4]);
    assert_eq!(runs("One ,--skip,slow"), [1]);
}

#[test]
fn a_task_that_no_scenario_names_is_told() {
    let known = ["task_55".to_string()].into();
    let unknown = |words: &[&str]| {
        let asked = Asked::new(words.iter().map(|w| w.to_string()));
        asked.unknown_task(&known).map(str::to_string)
    };
    assert_eq!(unknown(&["task_55", "task_5"]), Some("task_5".to_string()));
    assert_eq!(unknown(&["task_55", "task_force", "slow", "--skip", "task_7"]), None);
}

#[test]
fn a_feature_in_no_area_is_told() {
    let all = [
        "lamps/lamps.feature",
        "rooms/rooms.feature",
        "stray.feature",
        "lamps/more/lost.feature",
    ];
    let all = all.map(|f| std::path::Path::new("dialekt/spec").join(f));
    assert_eq!(in_no_area(&all, &["lamps"]), [&all[1], &all[2], &all[3]]);
}
