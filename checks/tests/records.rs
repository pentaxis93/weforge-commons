use regex::Regex;
use std::fs;
use weforge_commons_checks::{OrFail, first_word, records, root, sections};

fn adrs() -> Vec<(std::path::PathBuf, String)> {
    let root = root();
    assert!(root.join("docs/adr").is_dir(), "docs/adr is missing");
    let found = records(&root).or_fail();
    assert!(!found.is_empty(), "docs/adr holds no decision records");
    found
        .into_iter()
        .map(|path| {
            let text = fs::read_to_string(&path).unwrap();
            (path, text)
        })
        .collect()
}

fn number_of(name: &str) -> Option<u32> {
    let name_pattern = Regex::new(r"^(\d{4})-[a-z0-9-]+\.md$").unwrap();
    name_pattern.captures(name).map(|c| c[1].parse().unwrap())
}

fn file_name(path: &std::path::Path) -> String {
    path.file_name().unwrap().to_string_lossy().into_owned()
}

#[test]
fn every_record_is_named_nnnn_kebab_title_in_docs_adr() {
    let directory = root().join("docs/adr");
    for (path, _) in adrs() {
        assert!(
            path.parent() == Some(directory.as_path()) && number_of(&file_name(&path)).is_some(),
            "{}: a decision record is named docs/adr/NNNN-kebab-title.md",
            path.display()
        );
    }
}

#[test]
fn every_record_opens_with_its_number_and_title() {
    let title = Regex::new(r"^# (\d+)\. \S").unwrap();
    for (path, text) in adrs() {
        let number = number_of(&file_name(&path)).unwrap();
        let first = text.lines().next().unwrap_or("");
        let ok = title
            .captures(first)
            .is_some_and(|c| c[1].parse::<u32>().unwrap() == number);
        assert!(
            ok,
            "{}: the first line must be '# {number}. Title'",
            path.display()
        );
    }
}

#[test]
fn every_record_has_the_four_sections_in_order() {
    let expected = ["## Status", "## Context", "## Decision", "## Consequences"];
    for (path, text) in adrs() {
        let headings: Vec<&str> = text
            .lines()
            .filter(|line| line.starts_with("## "))
            .map(str::trim_end)
            .collect();
        assert_eq!(
            headings,
            expected,
            "{}: the sections must be {}, in that order",
            path.display(),
            expected.join(", ")
        );
    }
}

#[test]
fn every_record_is_dated_before_its_status() {
    let date = Regex::new(r"(?m)^Date: (\d{4}-\d{2}-\d{2})$").unwrap();
    for (path, text) in adrs() {
        let dated = date.captures(&text).filter(|c| {
            let status = text.find("\n## Status");
            status.is_some_and(|s| c.get(0).unwrap().start() < s)
        });
        let dated = dated.unwrap_or_else(|| {
            panic!(
                "{}: a 'Date: YYYY-MM-DD' line must come before ## Status",
                path.display()
            )
        });
        let parts: Vec<u32> = dated[1].split('-').map(|p| p.parse().unwrap()).collect();
        assert!(
            (1..=12).contains(&parts[1]) && (1..=31).contains(&parts[2]),
            "{}: {} is not a date",
            path.display(),
            &dated[1]
        );
    }
}

#[test]
fn every_record_has_a_status() {
    for (path, text) in adrs() {
        let found = sections(&text, "## ");
        let status = found.iter().find(|(heading, _)| heading == "Status");
        let word = status
            .map(|(_, lines)| first_word(lines))
            .unwrap_or_default();
        assert!(
            !word.is_empty(),
            "{}: the Status section is empty",
            path.display()
        );
    }
}

#[test]
fn records_are_numbered_from_0001_without_gap_or_repeat() {
    let numbers: Vec<u32> = adrs()
        .iter()
        .map(|(path, _)| number_of(&file_name(path)).unwrap())
        .collect();
    let expected: Vec<u32> = (1..=numbers.len() as u32).collect();
    assert_eq!(
        numbers, expected,
        "docs/adr must be numbered 0001 upward with no gap or repeat"
    );
}

#[test]
fn records_are_the_files_under_docs_adr_that_the_walk_reads() {
    let tree = tempfile::tempdir().unwrap();
    for (name, text) in [
        (".gitignore", "docs/adr/drafts/\n"),
        ("docs/adr/0001-x.md", "text\n"),
        ("docs/adr/notes.txt", "text\n"),
        ("docs/adr/sub/0002-y.md", "text\n"),
        ("docs/adr/drafts/0003-z.md", "text\n"),
    ] {
        let path = tree.path().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    // The root is reached through `docs/..`, as root() is through `checks/..`, so the root's
    // anchored pattern must match through that component.
    let root = tree.path().join("docs").join("..");
    assert_eq!(
        records(&root),
        Ok(vec![
            root.join("docs/adr/0001-x.md"),
            root.join("docs/adr/notes.txt"),
            root.join("docs/adr/sub/0002-y.md"),
        ])
    );
}
