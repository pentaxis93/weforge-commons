use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use weforge_commons_checks::{
    LINK, NONE_YET, OrFail, RID, first_word, links, read, records, relative, root, sections, tables,
};

/// A row of the Decisions table: the record's number, which is the link text of its ADR cell,
/// the record that cell links, relative to the root, and its Status cell.
#[derive(Debug, PartialEq)]
struct Decision {
    number: String,
    record: PathBuf,
    status: String,
}

fn readme() -> String {
    read(&root(), "README.md").or_fail()
}

/// The rows of the README's Decisions table, once its columns are ADR | Title | Status and each
/// ADR cell links one record; otherwise the message that names the rule the table breaks.
fn decisions(readme: &str) -> Result<Vec<Decision>, String> {
    let mut found = Vec::new();
    for (heading, lines) in sections(readme, "## ") {
        if heading == "Decisions" {
            found.extend(tables("README.md", &heading, &lines)?);
        }
    }
    let Some((columns, rows)) = found.into_iter().next() else {
        return Err("README.md: '## Decisions' has no table with a header separator".to_string());
    };
    if columns != ["ADR", "Title", "Status"] {
        return Err(
            "README.md: the '## Decisions' table has the columns ADR | Title | Status".to_string(),
        );
    }
    rows.iter()
        .map(|row| {
            let cell = row.get("ADR").map_or("", String::as_str);
            let targets = links(cell);
            let [target] = targets.as_slice() else {
                return Err(format!(
                    "README.md: Decisions row {cell:?} must link its record"
                ));
            };
            let number = LINK
                .captures(cell)
                .and_then(|link| link.get(1))
                .map_or(cell, |text| text.as_str());
            Ok(Decision {
                number: number.to_string(),
                record: PathBuf::from(target),
                status: row.get("Status").cloned().unwrap_or_default(),
            })
        })
        .collect()
}

/// The first word of the Status section of the record a Decisions row links; or the message
/// that the record does not exist or has no Status section. Existence is checked first, since
/// reading a missing record would fail with the operating system's error instead.
fn record_status(root: &Path, decision: &Decision) -> Result<String, String> {
    let row = format!(
        "README.md: '## Decisions' row {:?} links {}",
        decision.number,
        decision.record.display()
    );
    let path = root.join(&decision.record);
    if !path.exists() {
        return Err(format!("{row}, which does not exist"));
    }
    let text = read(root, &path)?;
    sections(&text, "## ")
        .iter()
        .find(|(heading, _)| heading == "Status")
        .map(|(_, lines)| first_word(lines))
        .ok_or_else(|| format!("{row}, which has no '## Status' section"))
}

#[test]
fn every_repository_row_carries_a_rad_id_or_none_yet() {
    let mut count = 0;
    for (heading, lines) in sections(&readme(), "## ") {
        for (columns, rows) in tables("README.md", &heading, &lines).or_fail() {
            if !columns.iter().any(|c| c == "RID") {
                continue;
            }
            for row in rows {
                let cell = row.get("RID").map(String::as_str).unwrap_or("");
                assert!(
                    cell == NONE_YET || RID.is_match(cell),
                    "README.md: '## {heading}' row {:?} carries no rad:z ID",
                    row[&columns[0]]
                );
                count += 1;
            }
        }
    }
    assert!(count > 0, "no repository row was checked");
}

#[test]
fn the_decisions_table_has_the_three_columns() {
    // decisions() returns the table only once its columns are ADR | Title | Status.
    decisions(&readme()).or_fail();
}

#[test]
fn the_decisions_table_lists_every_record_newest_first() {
    let root = root();
    let listed: Vec<PathBuf> = decisions(&readme())
        .or_fail()
        .into_iter()
        .map(|decision| root.join(decision.record))
        .collect();
    let mut expected = records(&root).or_fail();
    expected.reverse();
    let names = |paths: &[PathBuf]| {
        paths
            .iter()
            .map(|path| relative(&root, path))
            .collect::<Vec<_>>()
    };
    assert!(
        listed == expected,
        "README.md: the Decisions table must list every record in docs/adr, newest first\n  left: {:?}\n right: {:?}",
        names(&listed),
        names(&expected)
    );
}

#[test]
fn each_decisions_row_says_the_records_status() {
    let root = root();
    for decision in decisions(&readme()).or_fail() {
        let status = record_status(&root, &decision).or_fail();
        assert!(
            decision.status == status,
            "README.md: the Decisions row for {} disagrees with the record\n  left: {:?}\n right: {status:?}",
            decision.record.display(),
            decision.status
        );
    }
}

/// The lines of a section, as sections() gives them.
fn lines(text: &str) -> Vec<String> {
    text.lines().map(str::to_string).collect()
}

/// A README whose Decisions table has the header and the one row.
fn readme_with(header: &str, row: &str) -> String {
    format!("# README\n\n## Decisions\n\n{header}\n| --- | --- | --- |\n{row}\n")
}

/// The one row of a Decisions table whose ADR cell is the cell.
fn decision(cell: &str) -> Decision {
    let readme = readme_with(
        "| ADR | Title | Status |",
        &format!("| {cell} | Title | Accepted |"),
    );
    decisions(&readme)
        .or_fail()
        .into_iter()
        .next()
        .expect("the table has one row")
}

#[test]
fn a_regular_table_is_read_as_its_columns_and_rows() {
    let found = tables(
        "README.md",
        "Not members",
        &lines("Text.\n\n| Repository | RID |\n| --- | --- |\n| vane | none yet |\n\nText.\n"),
    );
    let row: BTreeMap<String, String> = [("Repository", "vane"), ("RID", "none yet")]
        .into_iter()
        .map(|(column, cell)| (column.to_string(), cell.to_string()))
        .collect();
    assert_eq!(
        found,
        Ok(vec![(
            vec!["Repository".to_string(), "RID".to_string()],
            vec![row]
        )])
    );
}

#[test]
fn a_table_without_its_separator_row_fails() {
    assert_eq!(
        tables(
            "README.md",
            "Members",
            &lines("| Repository | RID |\n| weforge | none yet |\n")
        ),
        Err("README.md: '## Members' row \"Repository\" has no separator row under it".to_string())
    );
}

#[test]
fn a_block_of_one_line_fails_as_a_table_without_its_separator_row() {
    assert_eq!(
        tables(
            "README.md",
            "Members",
            &lines("Text.\n\n| weforge |\n\nText.\n")
        ),
        Err("README.md: '## Members' row \"weforge\" has no separator row under it".to_string())
    );
}

#[test]
fn a_row_with_fewer_cells_than_its_header_fails() {
    assert_eq!(
        tables(
            "README.md",
            "Not members",
            &lines("| Repository | Role | RID |\n| --- | --- | --- |\n| vane |\n")
        ),
        Err(
            "README.md: '## Not members' row \"vane\" has 1 cell where the header has 3"
                .to_string()
        )
    );
}

#[test]
fn a_row_with_more_cells_than_its_header_fails() {
    assert_eq!(
        tables(
            "README.md",
            "Members",
            &lines(
                "| Repository | Role | Visibility | RID |\n| --- | --- | --- | --- |\n| weforge | Programs | public | none yet | extra |\n"
            )
        ),
        Err(
            "README.md: '## Members' row \"weforge\" has 5 cells where the header has 4"
                .to_string()
        )
    );
}

#[test]
fn a_separator_row_with_fewer_cells_than_its_header_fails() {
    assert_eq!(
        tables(
            "README.md",
            "Members",
            &lines(
                "| Repository | Role | Visibility | RID |\n| --- | --- | --- |\n| weforge | Programs | public | none yet |\n"
            )
        ),
        Err("README.md: '## Members' row \"---\" has 3 cells where the header has 4".to_string())
    );
}

#[test]
fn a_decisions_header_without_adr_fails_with_the_columns_message() {
    assert_eq!(
        decisions(&readme_with(
            "| Number | Title | Status |",
            "| [0014](docs/adr/0014-x.md) | Title | Accepted |"
        )),
        Err("README.md: the '## Decisions' table has the columns ADR | Title | Status".to_string())
    );
}

#[test]
fn an_adr_cell_that_links_nothing_fails() {
    assert_eq!(
        decisions(&readme_with(
            "| ADR | Title | Status |",
            "| 0014 | Title | Accepted |"
        )),
        Err("README.md: Decisions row \"0014\" must link its record".to_string())
    );
}

#[test]
fn a_decisions_row_linking_a_missing_record_fails() {
    let tree = tempfile::tempdir().unwrap();
    assert_eq!(
        record_status(tree.path(), &decision("[0014](docs/adr/0014-missing.md)")),
        Err(
            "README.md: '## Decisions' row \"0014\" links docs/adr/0014-missing.md, which does not exist"
                .to_string()
        )
    );
}

#[test]
fn a_decisions_row_linking_a_record_without_status_fails() {
    let tree = tempfile::tempdir().unwrap();
    fs::create_dir_all(tree.path().join("docs/adr")).unwrap();
    fs::write(
        tree.path().join("docs/adr/0014-x.md"),
        "# 14. Title\n\nDate: 2026-11-05\n\n## Context\n\nText.\n",
    )
    .unwrap();
    assert_eq!(
        record_status(tree.path(), &decision("[0014](docs/adr/0014-x.md)")),
        Err(
            "README.md: '## Decisions' row \"0014\" links docs/adr/0014-x.md, which has no '## Status' section"
                .to_string()
        )
    );
}
