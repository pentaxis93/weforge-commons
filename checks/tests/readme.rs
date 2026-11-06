use regex::Regex;
use std::fs;
use std::path::PathBuf;
use weforge_commons_checks::{
    NONE_YET, OrFail, first_word, links, records, root, sections, tables,
};

fn readme() -> Vec<(String, Vec<String>)> {
    sections(
        &fs::read_to_string(root().join("README.md")).unwrap(),
        "## ",
    )
}

fn decisions() -> (Vec<String>, Vec<std::collections::BTreeMap<String, String>>) {
    readme()
        .iter()
        .filter(|(heading, _)| heading == "Decisions")
        .flat_map(|(_, lines)| tables(lines))
        .next()
        .expect("README.md: '## Decisions' has no table with a header separator")
}

#[test]
fn every_repository_row_carries_a_rad_id_or_none_yet() {
    let rid = Regex::new(r"rad:z[1-9A-HJ-NP-Za-km-z]+").unwrap();
    let mut count = 0;
    for (heading, lines) in readme() {
        for (columns, rows) in tables(&lines) {
            if !columns.iter().any(|c| c == "RID") {
                continue;
            }
            for row in rows {
                let cell = row.get("RID").map(String::as_str).unwrap_or("");
                assert!(
                    cell == NONE_YET || rid.is_match(cell),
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
    let (columns, _) = decisions();
    assert_eq!(
        columns,
        ["ADR", "Title", "Status"],
        "README.md: the '## Decisions' table has the columns ADR | Title | Status"
    );
}

fn listed() -> Vec<PathBuf> {
    decisions()
        .1
        .iter()
        .map(|row| {
            let targets = links(&row["ADR"]);
            assert_eq!(
                targets.len(),
                1,
                "README.md: Decisions row {:?} must link its record",
                row["ADR"]
            );
            root().join(&targets[0])
        })
        .collect()
}

#[test]
fn the_decisions_table_lists_every_record_newest_first() {
    let mut expected = records(&root()).or_fail();
    expected.reverse();
    assert_eq!(
        listed(),
        expected,
        "README.md: the Decisions table must list every record in docs/adr, newest first"
    );
}

#[test]
fn each_decisions_row_says_the_records_status() {
    let (_, rows) = decisions();
    for (row, target) in rows.iter().zip(listed()) {
        let text = fs::read_to_string(&target).unwrap();
        let found = sections(&text, "## ");
        let (_, lines) = found.iter().find(|(h, _)| h == "Status").unwrap();
        let status = first_word(lines);
        assert_eq!(
            row.get("Status").map(String::as_str),
            Some(status.as_str()),
            "README.md: the Decisions row for {} disagrees with the record",
            target.display()
        );
    }
}
