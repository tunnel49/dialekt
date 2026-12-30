//! The command `dialekt put`, called in-process from a folder.

use std::path::{Path, PathBuf};

use dialekt_command::command;

fn repository(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("dialekt-put-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join(".git")).unwrap();
    std::fs::create_dir_all(folder.join("sub")).unwrap();
    folder
}

/// The code, what the command printed and what it told as an error.
fn run(args: &[&str], change: &str, from: &Path) -> (u8, String, String) {
    let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = command(&args, &mut change.as_bytes(), from, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn a_change_is_written_from_a_folder_below_the_root() {
    let root = repository("written");
    // Lines end as on Windows, and a block begins with four backticks.
    let change = "`dialekt/dsl/lamps.yaml`\r\n\r\n````yaml\r\nlanguage: lamps\r\n```\r\n````\r\n";
    let (code, out, err) = run(&["put", "70"], change, &root.join("sub"));
    assert_eq!((code, out.as_str(), err.as_str()), (0, "dialekt/dsl/lamps.yaml\n", ""));
    let text = std::fs::read_to_string(root.join("dialekt/dsl/lamps.yaml")).unwrap();
    assert_eq!(text, "language: lamps\n```\n");
}

#[test]
fn an_error_writes_nothing_and_is_told_with_its_line() {
    let root = repository("error");
    let change = "`dialekt/a.yaml`\n\n```\na: 1\n```\n\nstray\n";
    let (code, out, err) = run(&["put", "70"], change, &root);
    assert_eq!((code, out.as_str()), (1, ""));
    assert!(err.starts_with("line 7: stray text: "), "{err}");
    assert!(!root.join("dialekt").exists());
}

#[test]
fn a_command_line_that_is_not_read_is_told_how_to_write_it() {
    let root = repository("usage");
    for args in [
        &[][..],
        &["put"],
        &["put", "x"],
        &["put", "7", "8"],
        &["get", "7"],
        &["put", "99999999999999999999999"],
    ] {
        let (code, out, err) = run(args, "", &root);
        assert_eq!((code, out.as_str()), (2, ""), "{args:?}");
        assert!(err.starts_with("usage: dialekt put"), "{err}");
    }
}

#[test]
fn no_repository_is_an_error() {
    let folder = std::env::temp_dir().join(format!("dialekt-put-{}-none", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    // The folder of the test may itself lie in a repository, so only the code is known when there is none.
    if dialekt::root(None, &folder).is_err() {
        assert_eq!(run(&["put", "1"], "", &folder).0, 1);
    }
}

#[cfg(unix)]
#[test]
fn a_link_that_leads_out_of_the_repository_is_an_error() {
    let root = repository("link");
    let outside = repository("outside");
    std::fs::create_dir_all(root.join("dialekt")).unwrap();
    std::os::unix::fs::symlink(&outside, root.join("dialekt/out")).unwrap();
    let change = "`dialekt/out/lamps.yaml`\n\n```\nlanguage: lamps\n```\n";
    let (code, out, err) = run(&["put", "70"], change, &root);
    assert_eq!((code, out.as_str()), (1, ""));
    assert!(err.starts_with("line 1: no file: "), "{err}");
    assert!(!outside.join("lamps.yaml").exists());
}

#[test]
fn a_change_with_marks_is_put_into_the_file_that_is_there() {
    let root = repository("marks");
    let folder = root.join("dialekt/spec/lamps");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("lamps.feature"),
        "Feature: lamps\n\n  Scenario: a\n    Given b\n",
    )
    .unwrap();
    let change =
        "`dialekt/spec/lamps/lamps.feature`\n\n```gherkin\nFeature: lamps\n\n  + Scenario: c\n    Given d\n```\n";
    let (code, _, err) = run(&["put", "5"], change, &root);
    assert_eq!((code, err.as_str()), (0, ""));
    let text = std::fs::read_to_string(folder.join("lamps.feature")).unwrap();
    assert_eq!(
        text,
        "Feature: lamps\n\n  Scenario: a\n    Given b\n\n  @task_5\n  Scenario: c\n    Given d\n"
    );
}
