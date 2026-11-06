use std::fs;
use std::path::{Path, PathBuf};
use weforge_commons_checks::{
    ADR_DATE, ADR_DIRECTORY, ADR_SECTIONS, ADR_TITLE, OrFail, first_word, is_date, read,
    record_number, records, relative, root, sections,
};

/// The decision records under the root, each with its text.
fn adrs(root: &Path) -> Vec<(PathBuf, String)> {
    assert!(root.join(ADR_DIRECTORY).is_dir(), "docs/adr is missing");
    let found = records(root).or_fail();
    assert!(!found.is_empty(), "docs/adr holds no decision records");
    found
        .into_iter()
        .map(|path| {
            let text = read(root, &path).or_fail();
            (path, text)
        })
        .collect()
}

/// A record's first line is `# N. Title`, N being the number of its file name. The title's
/// number is parsed before the two are compared, so one too large for `u32` makes a wrong first
/// line, not a panic.
fn opens_with_its_number(root: &Path, path: &Path, text: &str) -> Result<(), String> {
    let number = record_number(root, path)?;
    let first = text.lines().next().unwrap_or("");
    let titled = ADR_TITLE
        .captures(first)
        .and_then(|title| title.get(1))
        .is_some_and(|digits| digits.as_str().parse::<u32>() == Ok(number));
    if titled {
        Ok(())
    } else {
        Err(format!(
            "{}: the first line must be '# {number}. Title'",
            relative(root, path)
        ))
    }
}

/// A record holds a `Date: YYYY-MM-DD` line before its Status section, and its value is a date
/// that exists.
fn is_dated_before_its_status(root: &Path, path: &Path, text: &str) -> Result<(), String> {
    let name = relative(root, path);
    let status = text.find("\n## Status");
    let date = ADR_DATE
        .captures(text)
        .filter(|date| {
            date.get(0)
                .zip(status)
                .is_some_and(|(line, status)| line.start() < status)
        })
        .and_then(|date| date.get(1))
        .ok_or_else(|| format!("{name}: a 'Date: YYYY-MM-DD' line must come before ## Status"))?
        .as_str();
    if is_date(date) {
        Ok(())
    } else {
        Err(format!("{name}: {date} is not a date"))
    }
}

#[test]
fn every_record_is_named_nnnn_kebab_title_in_docs_adr() {
    let root = root();
    let directory = root.join(ADR_DIRECTORY);
    for (path, _) in adrs(&root) {
        record_number(&root, &path).or_fail();
        assert!(
            path.parent() == Some(directory.as_path()),
            "{}: a decision record is named docs/adr/NNNN-kebab-title.md",
            relative(&root, &path)
        );
    }
}

#[test]
fn every_record_opens_with_its_number_and_title() {
    let root = root();
    for (path, text) in adrs(&root) {
        opens_with_its_number(&root, &path, &text).or_fail();
    }
}

#[test]
fn every_record_has_the_four_sections_in_order() {
    let root = root();
    for (path, text) in adrs(&root) {
        let headings: Vec<&str> = text
            .lines()
            .filter(|line| line.starts_with("## "))
            .map(str::trim_end)
            .collect();
        assert!(
            headings == ADR_SECTIONS,
            "{}: the sections must be {}, in that order\n  left: {headings:?}\n right: {ADR_SECTIONS:?}",
            relative(&root, &path),
            ADR_SECTIONS.join(", ")
        );
    }
}

#[test]
fn every_record_is_dated_before_its_status() {
    let root = root();
    for (path, text) in adrs(&root) {
        is_dated_before_its_status(&root, &path, &text).or_fail();
    }
}

#[test]
fn every_record_has_a_status() {
    let root = root();
    for (path, text) in adrs(&root) {
        let found = sections(&text, "## ");
        let status = found.iter().find(|(heading, _)| heading == "Status");
        let word = status
            .map(|(_, lines)| first_word(lines))
            .unwrap_or_default();
        assert!(
            !word.is_empty(),
            "{}: the Status section is empty",
            relative(&root, &path)
        );
    }
}

#[test]
fn records_are_numbered_from_0001_without_gap_or_repeat() {
    let root = root();
    let numbers: Vec<u32> = adrs(&root)
        .iter()
        .map(|(path, _)| record_number(&root, path).or_fail())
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

#[test]
fn a_misnamed_record_fails_with_the_naming_message() {
    let root = Path::new("/tree");
    let message = "docs/adr/15-x.md: a decision record is named docs/adr/NNNN-kebab-title.md";
    assert_eq!(
        record_number(root, "docs/adr/15-x.md"),
        Err(message.to_string())
    );
    // The title and numbering tests take the number through record_number(), so they fail the
    // same way.
    assert_eq!(
        opens_with_its_number(root, &root.join("docs/adr/15-x.md"), "# 15. Title\n"),
        Err(message.to_string())
    );
    // `\d` matches these Arabic-Indic digits, but their number does not parse.
    assert_eq!(
        record_number(root, "docs/adr/١٢٣٤-x.md"),
        Err(
            "docs/adr/١٢٣٤-x.md: a decision record is named docs/adr/NNNN-kebab-title.md"
                .to_string()
        )
    );
    assert_eq!(record_number(root, "docs/adr/0014-x.md"), Ok(14));
}

#[test]
fn a_title_number_too_large_for_u32_is_a_wrong_first_line() {
    let root = Path::new("/tree");
    let path = root.join("docs/adr/0001-x.md");
    assert_eq!(
        opens_with_its_number(root, &path, "# 99999999999. Title\n"),
        Err("docs/adr/0001-x.md: the first line must be '# 1. Title'".to_string())
    );
    assert_eq!(opens_with_its_number(root, &path, "# 1. Title\n"), Ok(()));
}

#[test]
fn the_date_rule_takes_the_dates_that_exist() {
    for date in ["0001-01-01", "2024-02-29", "2000-02-29", "2026-12-31"] {
        assert!(is_date(date), "{date} is a date");
    }
    // 2100 is not a leap year and 2000 is; there is no year 0. The last value is in Arabic-Indic
    // digits, which `\d` matches.
    for value in [
        "2026-02-30",
        "2026-04-31",
        "2025-02-29",
        "2100-02-29",
        "0000-01-01",
        "2026-13-01",
        "2026-00-01",
        "2026-01-00",
        "٢٠٢٦-٠١-٠١",
    ] {
        assert!(!is_date(value), "{value} is not a date");
    }
}

#[test]
fn a_record_dated_2026_02_30_fails() {
    let root = Path::new("/tree");
    let path = root.join("docs/adr/0001-x.md");
    assert_eq!(
        is_dated_before_its_status(
            root,
            &path,
            "# 1. Title\n\nDate: 2026-02-30\n\n## Status\n\nAccepted.\n"
        ),
        Err("docs/adr/0001-x.md: 2026-02-30 is not a date".to_string())
    );
    assert_eq!(
        is_dated_before_its_status(
            root,
            &path,
            "# 1. Title\n\nDate: 2026-11-05\n\n## Status\n\nAccepted.\n"
        ),
        Ok(())
    );
}
