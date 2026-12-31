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

fn file(root: &Path, path: &str, text: &str) {
    let file = root.join(path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

#[test]
fn a_broken_specification_on_disk_is_an_error_at_its_path_whatever_the_length() {
    let root = repository("broken");
    // Longer than the change, and shorter.
    for broken in [
        "Feature: a\n  Scenario: b\n    Givn c\n",
        &format!("Feature: a\n{}  Scenario: b\n    Givn c\n", "\n".repeat(30)),
    ] {
        file(&root, "dialekt/spec/a/a.feature", broken);
        let change = "`dialekt/spec/a/a.feature`\n\n```gherkin\nFeature: a\n```\n";
        let (code, out, err) = run(&["put", "70"], change, &root);
        assert_eq!((code, out.as_str()), (1, ""));
        assert!(err.starts_with("line 1: "), "{err}");
        assert!(err.contains("dialekt/spec/a/a.feature, line "), "{err}");
        assert_eq!(
            std::fs::read_to_string(root.join("dialekt/spec/a/a.feature")).unwrap(),
            broken
        );
    }
}

#[test]
fn an_empty_block_for_a_specification_is_an_error_at_its_fence() {
    let root = repository("empty");
    let change = "`dialekt/spec/a/a.feature`\n\n```gherkin\n```\n";
    let (code, out, err) = run(&["put", "70"], change, &root);
    assert_eq!((code, out.as_str()), (1, ""));
    assert!(err.starts_with("line 3: "), "{err}");
    file(&root, "dialekt/spec/a/a.feature", "Feature: a\n");
    let (code, out, err) = run(&["put", "70"], change, &root);
    assert_eq!((code, out.as_str()), (1, ""));
    assert!(err.starts_with("line 3: "), "{err}");
}

#[test]
fn a_fence_indented_by_four_spaces_doesnt_close_a_block() {
    let root = repository("indented");
    let change = "`dialekt/a.md`\n\n```markdown\ntext\n    ```\nmore\n```\n";
    let (code, _, err) = run(&["put", "70"], change, &root);
    assert_eq!((code, err.as_str()), (0, ""));
    assert_eq!(
        std::fs::read_to_string(root.join("dialekt/a.md")).unwrap(),
        "text\n    ```\nmore\n"
    );
    // Up to three spaces still close it.
    let change = "`dialekt/b.md`\n\n```markdown\ntext\n   ```\n";
    assert_eq!(run(&["put", "70"], change, &root).0, 0);
    assert_eq!(std::fs::read_to_string(root.join("dialekt/b.md")).unwrap(), "text\n");
}

#[test]
fn a_path_that_is_a_folder_or_below_a_file_is_an_error_and_nothing_is_written() {
    let root = repository("folders");
    file(&root, "dialekt/f", "file");
    std::fs::create_dir_all(root.join("dialekt/d")).unwrap();
    for change in [
        "`dialekt/new.md`\n\n```\na\n```\n\n`dialekt/x`\n\n```\na\n```\n\n`dialekt/x/y`\n\n```\nb\n```\n",
        "`dialekt/new.md`\n\n```\na\n```\n\n`dialekt/d`\n\n```\na\n```\n",
        "`dialekt/new.md`\n\n```\na\n```\n\n`dialekt/f/g`\n\n```\na\n```\n",
    ] {
        let (code, out, err) = run(&["put", "70"], change, &root);
        assert_eq!((code, out.as_str()), (1, ""), "{err}");
        assert!(
            err.starts_with("line 13: no file") || err.starts_with("line 7: no file"),
            "{err}"
        );
        assert!(!root.join("dialekt/new.md").exists());
        assert!(!root.join("dialekt/x").exists());
    }
}

#[test]
fn a_comment_naming_a_task_is_not_its_tag() {
    let root = repository("comment-tag");
    file(
        &root,
        "dialekt/spec/lamps/lamps.feature",
        "Feature: lamps\n\n  Scenario: a\n    Given b\n",
    );
    let change = "`dialekt/spec/lamps/lamps.feature`\n\n```gherkin\nFeature: lamps\n\n  # Replaces what @task_7 said\n  + Scenario: c\n    Given d\n\n  @slow # @task_7\n  + Scenario: e\n    Given f\n\n  @task_7\n  # a comment\n  + Scenario: g\n    Given h\n```\n";
    let (code, _, err) = run(&["put", "5"], change, &root);
    assert_eq!((code, err.as_str()), (0, ""));
    let text = std::fs::read_to_string(root.join("dialekt/spec/lamps/lamps.feature")).unwrap();
    assert_eq!(
        text,
        "Feature: lamps\n\n  Scenario: a\n    Given b\n\n  # Replaces what @task_7 said\n  @task_5\n  Scenario: c\n    Given d\n\n  @slow # @task_7\n  @task_5\n  Scenario: e\n    Given f\n\n  @task_7\n  # a comment\n  Scenario: g\n    Given h\n"
    );
}
