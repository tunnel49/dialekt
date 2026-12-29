//! Finds the files that a specification names by their path from the root of its repository.

use std::path::{Component, Path, PathBuf};

/// The root is the one that is given, or else the git root of a folder: the nearest one up from it that has a `.git`,
/// which is a file in a worktree.
pub fn root(given: Option<&Path>, from: &Path) -> Result<PathBuf, String> {
    match given {
        Some(root) => Ok(root.to_path_buf()),
        None => from
            .ancestors()
            .find(|folder| folder.join(".git").exists())
            .map(Path::to_path_buf)
            .ok_or_else(|| "there is no git root here, so give a root-path".to_string()),
    }
}

/// Whether a word is a path from the root, without a way out of it.
pub fn is_path(word: &str) -> bool {
    let inside = |rest: &str| {
        let normal = |part| matches!(part, Component::Normal(_));
        !rest.is_empty() && !rest.starts_with('/') && Path::new(rest).components().all(normal)
    };
    word.strip_prefix('/').is_some_and(inside)
}

/// The text of a file. One outside the root is not there, even if a link leads to it.
pub fn read(root: &Path, path: &str) -> Result<String, String> {
    let told = |e: std::io::Error| format!("{path} can't be read: {e}");
    let root = root.canonicalize().map_err(|e| format!("{}: {e}", root.display()))?;
    let file = root.join(path.trim_start_matches('/')).canonicalize().map_err(told)?;
    if !file.starts_with(&root) {
        return Err(format!("{path} leads out of the root"));
    }
    std::fs::read_to_string(file).map_err(told)
}
