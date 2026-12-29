//! Which scenarios a test runs, by the words of `cargo test`.

#[allow(dead_code)]
mod suite;
use suite::Asked;

/// Of four scenarios, the numbers of those that run.
fn runs(words: &str) -> Vec<usize> {
    let asked = Asked::new(words.split_terminator(' ').map(str::to_string));
    let all: [(&str, &[&str]); 4] = [
        ("changes::changes::one_of_each", &["task_55"]),
        ("changes::changes::one_rule_goes_away", &["task_551", "slow"]),
        ("dialekt::runs::a_slow_lamp", &["new"]),
        ("dialekt::runs::a_new_lamp", &[]),
    ];
    let tags = |i: usize| all[i].1.iter().map(|t| t.to_string());
    let known = (0..4).flat_map(tags).collect();
    let wants = |i: &usize| asked.wants(all[i - 1].0, &tags(i - 1).collect::<Vec<_>>(), &known);
    (1..=4).filter(wants).collect()
}

#[test]
fn all_run_if_nothing_is_asked_for() {
    assert_eq!(runs(""), [1, 2, 3, 4]);
    assert_eq!(runs("--nocapture --test-threads 1"), [1, 2, 3, 4]);
}

#[test]
fn a_word_is_a_part_of_the_name() {
    assert_eq!(runs("one_"), [1, 2]);
    assert_eq!(runs("dialekt::runs"), [3, 4]);
    assert_eq!(runs("each lamp"), [1, 3, 4]);
    assert_eq!(runs("--exact task_55::changes::changes::one_of_each"), [1]);
    assert_eq!(runs("--exact one_of_each"), [0; 0]);
}

#[test]
fn a_tag_is_compared_whole() {
    assert_eq!(runs("task_55"), [1]);
    assert_eq!(runs("task_55::"), [1]);
    assert_eq!(runs("task_5"), [0; 0]);
    assert_eq!(runs("slow"), [2]);
    assert_eq!(runs("new"), [3]);
    assert_eq!(runs("task_55 slow"), [1, 2]);
    assert_eq!(runs("--skip slow"), [1, 3, 4]);
    assert_eq!(runs("one_ --skip slow"), [1]);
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
