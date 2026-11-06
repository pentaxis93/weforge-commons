//! The repository check of weforge-commons: the decision records, the documentation links,
//! the README's tables and the planning conventions.
//!
//! The check reads the files that the tree's own `.gitignore` files do not ignore, dot
//! directories included, so the rule for which files it reads lives in one place, the
//! `.gitignore` the repository already keeps for git, and the check carries no second list. It
//! reads them without calling git, walking the tree from the crate's parent directory, so it
//! runs wherever the tree is copied to.
//!
//! Each input is parsed once, by a function that returns the parsed value or a message that
//! begins with the path of the file it concerns, relative to the root, and names the defect. A
//! test fails with such a message through [`OrFail`].

use ignore::WalkBuilder;
use regex::Regex;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

/// A repository that is not a Radicle repository yet has this in its RID cell.
pub const NONE_YET: &str = "none yet";

pub const ADR_DIRECTORY: &str = "docs/adr";
pub const ADR_SECTIONS: [&str; 4] = ["## Status", "## Context", "## Decision", "## Consequences"];

/// A Markdown link: its text, then its target.
pub static LINK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[([^\]\n]+)\]\(([^)\s]+)\)").unwrap());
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

/// Every file of the tree that its own `.gitignore` files do not ignore, sorted; or a message
/// that begins with the path of the first error the walk reports, relative to the root.
///
/// Each `.gitignore` applies to the directory that holds it and the directories below, as git
/// applies it, whether or not a `.git` directory is present. The walk names `.gitignore` as a
/// custom ignore file instead of reading it as git's, which would apply it only inside a
/// repository and would read the `.gitignore` of every directory above the root. No other
/// source of ignore rules applies: not `.ignore` files, `.git/info/exclude`, the user's global
/// excludes or any ignore file above the root. Hidden files and directories are read, but never
/// a directory named `.git`, and no symbolic link is followed or listed.
fn walk(root: &Path) -> Result<Vec<PathBuf>, String> {
    let entries = WalkBuilder::new(root)
        .hidden(false)
        .parents(false)
        .ignore(false)
        .git_ignore(false)
        .git_global(false)
        .git_exclude(false)
        .add_custom_ignore_filename(".gitignore")
        .follow_links(false)
        .filter_entry(|entry| entry.file_name() != ".git")
        .build();
    let mut found = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| walk_error(root, &error))?;
        if let Some(error) = entry.error() {
            return Err(walk_error(root, error));
        }
        if entry.file_type().is_some_and(|kind| kind.is_file()) {
            found.push(entry.into_path());
        }
    }
    found.sort();
    Ok(found)
}

/// A walk error as a message: the path it concerns, relative to the root, then the error. The
/// crate gives the path in a `WithPath` around the error, which may hold a `WithDepth`, and puts
/// several errors of one ignore file in a `Partial`; an error with no path is put on the root.
fn walk_error(root: &Path, error: &ignore::Error) -> String {
    match error {
        ignore::Error::WithPath { path, err } => format!("{}: {err}", relative(root, path)),
        ignore::Error::WithDepth { err, .. } => walk_error(root, err),
        ignore::Error::Partial(errors) => match errors.first() {
            Some(first) => walk_error(root, first),
            None => format!("{}: {error}", relative(root, root)),
        },
        _ => format!("{}: {error}", relative(root, root)),
    }
}

/// Every Markdown document of the tree, sorted: each `*.md` file the walk reads. The walk reads
/// the files that the tree's own `.gitignore` files do not ignore, dot directories included, so
/// the rule for which documents are checked lives in the `.gitignore` the repository already
/// keeps for git, and the check carries no second list. It reads them without calling git, so
/// the check runs wherever the tree is copied to. It never enters `.git` and follows no
/// symbolic link.
pub fn documents(root: &Path) -> Result<Vec<PathBuf>, String> {
    Ok(walk(root)?
        .into_iter()
        .filter(|path| path.extension().is_some_and(|extension| extension == "md"))
        .collect())
}

/// The decision records, oldest first: every file the walk reads under `docs/adr/`, at any
/// depth, so that the naming test sees a misnamed or misplaced one.
pub fn records(root: &Path) -> Result<Vec<PathBuf>, String> {
    let directory = root.join(ADR_DIRECTORY);
    Ok(walk(root)?
        .into_iter()
        .filter(|path| path.starts_with(&directory))
        .collect())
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

fn cells(row: &str) -> Vec<String> {
    row.trim_matches('|')
        .split('|')
        .map(|cell| cell.trim().to_string())
        .collect()
}

/// A block of lines that start with `|` as a table: a header row, a separator row of `|`, `-`,
/// `:` and spaces, and body rows, each row with as many cells as the header. Otherwise a
/// message that names the first row breaking that shape by its first cell, after `place`,
/// which names the file and the section.
fn table(place: &str, header: &str, rest: &[&str]) -> Result<Table, String> {
    let columns = cells(header);
    let row =
        |found: &[String]| format!("{place} row {:?}", found.first().map_or("", String::as_str));
    if !rest
        .first()
        .is_some_and(|line| line.chars().all(|c| "|-: ".contains(c)))
    {
        return Err(format!("{} has no separator row under it", row(&columns)));
    }
    let rows: Vec<Vec<String>> = rest.iter().copied().map(cells).collect();
    if let Some(odd) = rows.iter().find(|found| found.len() != columns.len()) {
        let unit = if odd.len() == 1 { "cell" } else { "cells" };
        return Err(format!(
            "{} has {} {unit} where the header has {}",
            row(odd),
            odd.len(),
            columns.len()
        ));
    }
    let body: Vec<BTreeMap<String, String>> = rows
        .into_iter()
        .skip(1)
        .map(|found| columns.iter().cloned().zip(found).collect())
        .collect();
    Ok((columns, body))
}

/// Each table in the section `## {heading}` of a file, as its columns and one map per row:
/// every block of consecutive lines that start with `|`. A block that is not a regular table
/// fails with a message that names the file, the section and the row.
pub fn tables(file: &str, heading: &str, section: &[String]) -> Result<Vec<Table>, String> {
    let place = format!("{file}: '## {heading}'");
    let mut found = Vec::new();
    let mut block: Vec<&str> = Vec::new();
    for line in section.iter().map(String::as_str).chain([""]) {
        if line.starts_with('|') {
            block.push(line.trim());
        } else if let Some((header, rest)) = block.split_first() {
            found.push(table(&place, header, rest)?);
            block.clear();
        }
    }
    Ok(found)
}

/// The targets of the Markdown links in the text, with code spans and fences removed first.
pub fn links(text: &str) -> Vec<String> {
    let unfenced = FENCE.replace_all(text, "");
    let uncoded = CODE.replace_all(&unfenced, "code");
    LINK.captures_iter(&uncoded)
        .map(|c| c[2].to_string())
        .collect()
}

/// The first run of ASCII letters in the lines, or an empty string.
pub fn first_word(lines: &[String]) -> String {
    WORD.find(&lines.join("\n"))
        .map(|m| m.as_str().to_string())
        .unwrap_or_default()
}

/// The number in a decision record's file name, as `ADR_NAME` matches it; or the naming message.
/// The path is relative to the root or under it. `\d` matches any Unicode digit, so a name whose
/// number is not ASCII digits matches `ADR_NAME` but does not parse: it fails as misnamed.
pub fn record_number(root: &Path, path: impl AsRef<Path>) -> Result<u32, String> {
    let path = root.join(path);
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy())
        .unwrap_or_default();
    ADR_NAME
        .captures(&name)
        .and_then(|captures| captures.get(1))
        .and_then(|digits| digits.as_str().parse().ok())
        .ok_or_else(|| {
            format!(
                "{}: a decision record is named docs/adr/NNNN-kebab-title.md",
                relative(root, &path)
            )
        })
}

/// Whether a `YYYY-MM-DD` value is a date: a year from 0001 to 9999, a month from 01 to 12 and
/// a day from 01 to the length of that month, February having 29 days in a leap year and 28
/// otherwise. These are the dates Python's `date.fromisoformat` accepted. Any other value,
/// digits that are not ASCII included, is not a date; the value is split on `-`, never sliced.
pub fn is_date(value: &str) -> bool {
    let number = |part: Option<&str>, width: usize| {
        part.filter(|digits| {
            digits.len() == width && digits.bytes().all(|byte| byte.is_ascii_digit())
        })
        .and_then(|digits| digits.parse::<u32>().ok())
    };
    let mut parts = value.split('-');
    let (Some(year), Some(month), Some(day), None) = (
        number(parts.next(), 4),
        number(parts.next(), 2),
        number(parts.next(), 2),
        parts.next(),
    ) else {
        return false;
    };
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    let length = match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => return false,
    };
    year >= 1 && (1..=length).contains(&day)
}
