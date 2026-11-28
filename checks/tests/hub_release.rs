use weforge_commons_checks::{OrFail, first_word, read, root, sections};

const RECORD: &str = "docs/adr/0038-a-hub-release-is-the-forge-s-own-release-record.md";

/// The record's text with each run of whitespace folded to one space, so that a phrase wrapped
/// across lines still counts.
fn record() -> String {
    let text = read(&root(), RECORD).or_fail();
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The record's text with its lines kept, for the checks that read its structure.
fn record_lines() -> String {
    read(&root(), RECORD).or_fail()
}

/// The text of one of the record's `## ` sections, with its whitespace folded.
fn section(heading: &str) -> String {
    sections(&record_lines(), "## ")
        .into_iter()
        .find(|(name, _)| name == heading)
        .map(|(_, lines)| {
            lines
                .join(" ")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_else(|| panic!("{RECORD}: the section '## {heading}' is missing"))
}

#[test]
fn the_record_is_titled_dated_and_accepted() {
    let text = record_lines();
    assert_eq!(
        text.lines().next(),
        Some("# 38. A Hub release is the forge's own release record")
    );
    assert!(
        text.lines().any(|line| line == "Date: 2026-11-28"),
        "{RECORD}: 'Date: 2026-11-28' is missing"
    );
    let status = sections(&text, "## ")
        .into_iter()
        .find(|(heading, _)| heading == "Status")
        .map(|(_, lines)| first_word(&lines));
    assert_eq!(status.as_deref(), Some("Accepted"));
}

#[test]
fn the_readme_lists_the_record_as_accepted() {
    let readme = read(&root(), "README.md").or_fail();
    let decisions = sections(&readme, "## ")
        .into_iter()
        .find(|(heading, _)| heading == "Decisions")
        .map(|(_, lines)| lines)
        .unwrap_or_default();
    let row = format!(
        "| [0038]({RECORD}) | A Hub release is the forge's own release record | Accepted |"
    );
    assert!(
        decisions.iter().any(|line| line == &row),
        "README.md: the Decisions table has no accepted row for ADR 0038"
    );
}

#[test]
fn the_decision_adds_no_format_takes_no_upload_and_holds_no_credential() {
    let decision = section("Decision");
    for needed in [
        "adds no release format",
        "takes no upload",
        "holds no publishing credential",
        "Radicle Artifact",
        "canonical annotated tag",
    ] {
        assert!(
            decision.contains(needed),
            "{RECORD}: the Decision is missing {needed:?}"
        );
    }
}

#[test]
fn the_decision_gives_the_table_of_terms_whole() {
    let decision = section("Decision");
    for term in [
        "Release",
        "File",
        "Version",
        "Candidate",
        "Latest",
        "Publisher",
        "Withdrawal",
        "Removal",
    ] {
        assert!(
            decision.contains(&format!("| {term} |")),
            "{RECORD}: the table of terms has no row for {term}"
        );
    }
    for column in ["Meaning", "On Radicle", "On GitHub"] {
        assert!(
            decision.contains(&format!("| {column} ")),
            "{RECORD}: the table of terms has no column {column}"
        );
    }
    // The strength of a file's proof differs by forge, and the table must say how.
    assert!(
        decision.contains("BLAKE3"),
        "{RECORD}: the table must say a Radicle file is a BLAKE3 content ID the publisher signed"
    );
}

#[test]
fn the_decision_gives_the_two_rules() {
    let decision = section("Decision");
    for needed in [
        // A served name is bound to its bytes for good.
        "bound to those bytes for good",
        "answers 404",
        "a new version",
        // The project's place in an address is the Hub's to name.
        "the Hub's to name",
        "`gh`",
        "`github`",
    ] {
        assert!(
            decision.contains(needed),
            "{RECORD}: the Decision's two rules are missing {needed:?}"
        );
    }
}

#[test]
fn the_publisher_signs_and_the_hub_signs_nothing() {
    let decision = section("Decision");
    assert!(
        decision.contains("The publisher signs and the Hub signs nothing"),
        "{RECORD}: the Decision must say that the publisher signs and the Hub signs nothing"
    );
}

#[test]
fn the_context_gives_the_operators_three_requirements() {
    let context = section("Context");
    for needed in [
        "2026-11-26",
        "history",
        "final address from the first day",
        "upstream",
    ] {
        assert!(
            context.contains(needed),
            "{RECORD}: the Context is missing {needed:?}"
        );
    }
}

#[test]
fn the_consequences_give_the_delegate_the_github_copy_and_the_service() {
    let consequences = section("Consequences");
    for needed in [
        "delegate",
        "vouches for no bytes",
        "first copy",
        "2026-11-28",
    ] {
        assert!(
            consequences.contains(needed),
            "{RECORD}: the Consequences are missing {needed:?}"
        );
    }
}

#[test]
fn the_record_is_in_american_english() {
    let text = record();
    for british in [
        "authorise",
        "behaviour",
        "colour",
        "licence",
        "organis",
        "recognis",
    ] {
        assert!(
            !text.to_lowercase().contains(british),
            "{RECORD}: holds British spelling {british:?}; ADR 0037 asks for American English"
        );
    }
}
