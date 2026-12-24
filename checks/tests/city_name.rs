use weforge_commons_checks::{OrFail, first_word, read, root, sections};

const RECORD: &str = "docs/adr/0039-the-city-is-its-operator-s-and-is-named-for-them.md";

/// The record's text with each run of whitespace folded to one space, so that a phrase wrapped
/// across lines still counts.
fn record() -> String {
    record_lines()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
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
        Some("# 39. The city is its operator's and is named for them")
    );
    assert!(
        text.lines().any(|line| line == "Date: 2026-11-29"),
        "{RECORD}: 'Date: 2026-11-29' is missing"
    );
    let status = sections(&text, "## ")
        .into_iter()
        .find(|(heading, _)| heading == "Status")
        .map(|(_, lines)| first_word(&lines));
    assert_eq!(status.as_deref(), Some("Accepted"));
}

#[test]
fn the_context_gives_the_operators_decision_and_the_records_it_amends() {
    let context = section("Context");
    for needed in [
        "2026-11-29",
        "17:40 UTC",
        "ADR 0024",
        "ADR 0036",
        "`weforge-city`",
        "rigs that belonged to other projects",
    ] {
        assert!(
            context.contains(needed),
            "{RECORD}: the Context is missing {needed:?}"
        );
    }
}

#[test]
fn the_work_determines_the_number_of_cities_and_the_operator_gives_this_city_its_name() {
    let decision = section("Decision");
    for needed in [
        "2026-12-15",
        "the work determines how many cities an operator runs",
        "a project may have a city of its own",
        "readers can tell whose city it is",
        "`pentaxis93`",
        "the operator's handle",
        "configuration",
        "supervisor's registry",
        // The planning store's identifiers do not move.
        "`wf`",
        "part of every bead's ID",
    ] {
        assert!(
            decision.contains(needed),
            "{RECORD}: the Decision is missing {needed:?}"
        );
    }
}

#[test]
fn the_decision_names_the_repository_with_its_reasons() {
    let decision = section("Decision");
    for needed in [
        "`pentaxis93-city`",
        "Radicle and on GitHub",
        "keeps its Radicle ID",
        // The three reasons of the plan's Decision 6.
        "the operator's city repository",
        "profile repository",
        "`-city` naming pattern",
    ] {
        assert!(
            decision.contains(needed),
            "{RECORD}: the Decision's account of the repository's name is missing {needed:?}"
        );
    }
}

#[test]
fn the_decision_keeps_the_machines_name_for_one_reason() {
    let decision = section("Decision");
    for needed in [
        "keeps the name `weforge`",
        "`factory-machine`",
        "2026-11-18",
        "because it runs WeForge, the factory",
    ] {
        assert!(
            decision.contains(needed),
            "{RECORD}: the Decision's account of the machine's name is missing {needed:?}"
        );
    }
}

#[test]
fn the_consequences_keep_membership_a_separate_decision() {
    let consequences = section("Consequences");
    for needed in [
        "`city-name`",
        "CONTRIBUTING.md",
        "README",
        "remains a WeForge member is a separate decision",
        "ADR 0024 lists the repository among WeForge's operations",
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

/// The text of one record's `## Status` section, with its whitespace folded.
fn status_of(path: &str) -> (String, String) {
    let text = read(&root(), path).or_fail();
    let lines = sections(&text, "## ")
        .into_iter()
        .find(|(name, _)| name == "Status")
        .map(|(_, lines)| lines)
        .unwrap_or_else(|| panic!("{path}: the section '## Status' is missing"));
    let folded = lines
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    (first_word(&lines), folded)
}

#[test]
fn the_two_records_it_amends_say_so_under_their_status() {
    const AMENDMENT: &str = "Amended 2026-11-29 by \
        [ADR 0039](0039-the-city-is-its-operator-s-and-is-named-for-them.md):";
    for (path, first, name) in [
        (
            "docs/adr/0024-weforge-s-repositories-are-arranged-by-offer-and-the-factory-is-one-repository.md",
            "Accepted",
            "`pentaxis93-city`",
        ),
        (
            "docs/adr/0036-radicle-is-weforge-s-only-source-and-github-holds-read-only-mirrors-of-its-live-repositories.md",
            "Accepted",
            "`pentaxis93-city`",
        ),
    ] {
        let (word, status) = status_of(path);
        assert_eq!(word, first, "{path}: the Status's first word must stay");
        assert!(
            status.contains(AMENDMENT),
            "{path}: the Status lacks the line '{AMENDMENT} ...'"
        );
        assert!(
            status.contains(name),
            "{path}: the Status's amendment does not name {name}"
        );
    }
}
