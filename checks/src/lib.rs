//! The repository check of weforge-commons: the decision records, the documentation links,
//! the README's tables and the planning conventions. It walks the tree from the crate's
//! parent directory and never calls git, so it runs wherever the tree is copied to.
//!
//! Each input is parsed once, by a function that returns the parsed value or a message that
//! begins with the path of the file it concerns, relative to the root, and names the defect. A
//! test fails with such a message through [`OrFail`].

use regex::Regex;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

/// A repository that is not a Radicle repository yet has this in its RID cell.
pub const NONE_YET: &str = "none yet";

pub const ADR_DIRECTORY: &str = "docs/adr";
pub const ADR_SECTIONS: [&str; 4] = ["## Status", "## Context", "## Decision", "## Consequences"];

pub static LINK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[[^\]\n]+\]\(([^)\s]+)\)").unwrap());
/// A fenced block of three backticks or three tildes. Python's pattern closes a fence with
/// a backreference, which `regex` lacks, so each fence character has its own alternative.
pub static FENCE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?ms)^```.*?^```|^~~~.*?^~~~").unwrap());
pub static CODE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"`[^`\n]*`").unwrap());
pub static ADR_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\d{4})-[a-z0-9-]+\.md$").unwrap());
pub static ADR_TITLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^# (\d+)\. \S").unwrap());
pub static ADR_DATE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^Date: (\d{4}-\d{2}-\d{2})$").unwrap());
pub static RID: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"rad:z[1-9A-HJ-NP-Za-km-z]+").unwrap());
static WORD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[A-Za-z]+").unwrap());

/// A table's columns and one map from column to cell per row.
pub type Table = (Vec<String>, Vec<BTreeMap<String, String>>);

/// How a test fails with a parsing function's message: it panics with the message as written.
/// `unwrap` would print `called Result::unwrap()` before the message, and a test that returned
/// the result would print it quoted and escaped, after `Error:`.
pub trait OrFail<T> {
    fn or_fail(self) -> T;
}

impl<T> OrFail<T> for Result<T, String> {
    #[track_caller]
    fn or_fail(self) -> T {
        match self {
            Ok(value) => value,
            Err(message) => panic!("{message}"),
        }
    }
}

/// The repository's root: the parent of this crate.
pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// A path as a message writes it: relative to the root, `.` for the root itself, and whole when
/// it lies outside the root.
pub fn relative(root: &Path, path: &Path) -> String {
    match path.strip_prefix(root) {
        Ok(inner) if inner.as_os_str().is_empty() => ".".to_string(),
        Ok(inner) => inner.display().to_string(),
        Err(_) => path.display().to_string(),
    }
}

/// The text of a file, given relative to the root or under it; or a message that begins with
/// its path relative to the root and goes on with the operating system's error, or says that
/// the file is not UTF-8 text.
pub fn read(root: &Path, path: impl AsRef<Path>) -> Result<String, String> {
    let path = root.join(path);
    let name = relative(root, &path);
    let bytes = fs::read(&path).map_err(|error| format!("{name}: {error}"))?;
    String::from_utf8(bytes).map_err(|_| format!("{name}: the file is not UTF-8 text"))
}

fn walk(directory: &Path, found: &mut Vec<PathBuf>, keep: &dyn Fn(&Path) -> bool) {
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            if !name.starts_with('.') && name != "target" && name != "worktrees" {
                walk(&path, found, keep);
            }
        } else if keep(&path) {
            found.push(path);
        }
    }
}

/// Every `*.md` under the root, skipping directories named `.*`, `target` and `worktrees`, sorted.
pub fn documents(root: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    walk(root, &mut found, &|path| {
        path.extension().is_some_and(|extension| extension == "md")
    });
    found.sort();
    found
}

/// The decision records, oldest first.
pub fn records(root: &Path) -> Vec<PathBuf> {
    let directory = root.join(ADR_DIRECTORY);
    let mut found = Vec::new();
    if directory.is_dir() {
        walk(&directory, &mut found, &|_| true);
    }
    found.sort();
    found
}

/// Each heading at the level, with the lines under it up to the next heading at that level.
pub fn sections(text: &str, level: &str) -> Vec<(String, Vec<String>)> {
    let mut found: Vec<(String, Vec<String>)> = Vec::new();
    for line in text.lines() {
        if let Some(heading) = line.strip_prefix(level) {
            found.push((heading.trim().to_string(), Vec::new()));
        } else if let Some((_, lines)) = found.last_mut() {
            lines.push(line.to_string());
        }
    }
    found
}

/// Each table in a section, as its columns and one map per row.
pub fn tables(section: &[String]) -> Vec<Table> {
    fn cells(row: &str) -> Vec<String> {
        row.trim_matches('|')
            .split('|')
            .map(|cell| cell.trim().to_string())
            .collect()
    }

    let mut found = Vec::new();
    let mut block: Vec<String> = Vec::new();
    for line in section.iter().map(String::as_str).chain([""]) {
        if line.starts_with('|') {
            block.push(line.trim().to_string());
            continue;
        }
        if block.len() >= 2 && block[1].chars().all(|c| "|-: ".contains(c)) {
            let columns = cells(&block[0]);
            let rows = block[2..]
                .iter()
                .map(|row| columns.iter().cloned().zip(cells(row)).collect())
                .collect();
            found.push((columns, rows));
        }
        block.clear();
    }
    found
}

/// The targets of the Markdown links in the text, with code spans and fences removed first.
pub fn links(text: &str) -> Vec<String> {
    let unfenced = FENCE.replace_all(text, "");
    let uncoded = CODE.replace_all(&unfenced, "code");
    LINK.captures_iter(&uncoded)
        .map(|c| c[1].to_string())
        .collect()
}

/// The first run of ASCII letters in the lines, or an empty string.
pub fn first_word(lines: &[String]) -> String {
    WORD.find(&lines.join("\n"))
        .map(|m| m.as_str().to_string())
        .unwrap_or_default()
}
