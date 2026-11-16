//! Tests for CONTRIBUTING.md's planning conventions, which .beads/PRIME.md carried until the Gas City pilot.
use regex::Regex;
use weforge_commons_checks::{OrFail, read, root};

fn contributing() -> String {
    read(&root(), "CONTRIBUTING.md").or_fail()
}

/// The section 'How WeForge is planned' of the text, from its heading to the next line that
/// begins with `## `, or to the end of the text when none follows, its whitespace collapsed.
fn planning(text: &str) -> Result<String, String> {
    let start = text
        .find("## How WeForge is planned")
        .ok_or("CONTRIBUTING.md: the section '## How WeForge is planned' is missing")?;
    let section = &text[start..];
    let end = section[1..]
        .find("\n## ")
        .map_or(section.len(), |next| next + 1);
    Ok(section[..end]
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" "))
}

/// The planning section of this repository's CONTRIBUTING.md.
fn section() -> String {
    planning(&contributing()).or_fail()
}

fn assert_in(needle: &str, haystack: &str) {
    assert!(haystack.contains(needle), "{needle:?} not found");
}

#[test]
fn test_the_planning_section_names_the_moments() {
    let text = section();
    for phrase in [
        "bd list --label <slug> -t epic --no-parent",
        "bd ready",
        "--exclude-type epic",
        "--claim",
        "bd close",
        "discovered-from",
        "bd sync",
        "P0",
        "P4",
        "slug",
    ] {
        assert_in(phrase, &text);
    }
}

#[test]
fn test_a_session_works_its_own_repository_s_part() {
    let text = section();
    assert_in("bd list --label <slug> --label member:<repository>", &text);
    assert_in("bd ready --parent <part> --exclude-type epic", &text);
}

#[test]
fn test_a_bead_that_answers_an_issue_names_it() {
    assert_in("--external-ref", &contributing());
}

#[test]
fn test_the_epic_is_written_in_the_city_s_scope() {
    assert_in(
        r#"gc bd --city ~/cities/weforge create "<title>" -t epic"#,
        &section(),
    );
}

/// An edge across scopes gates nothing, and a part in a rig has no parent to inherit the slug from.
#[test]
fn test_a_part_in_a_rig_carries_the_slug_without_a_parent() {
    assert_in(
        r#"bd create "<title>" -t epic -l <slug> -l member:<repository> -p <N> -d "<"#,
        &section(),
    );
}

#[test]
fn test_a_session_outside_a_rig_names_the_city() {
    assert_in("gc bd --city ~/cities/weforge", &section());
}

/// bd defaults a new bead to P2, which here means beside the route, so a bead
/// created without its priority lands off the route unnoticed.
#[test]
fn test_every_create_command_gives_its_priority() {
    let creates = Regex::new(r#"`([^`]*\bcreate "[^`]*)`"#).unwrap();
    let priority = Regex::new(r"-p (<N>|\d)").unwrap();
    let text = section();
    let commands: Vec<&str> = creates
        .captures_iter(&text)
        .map(|c| c.get(1).unwrap().as_str())
        .collect();
    assert!(!commands.is_empty());
    for command in commands {
        assert!(priority.is_match(command), "{command}");
    }
}

#[test]
fn test_a_part_carries_its_own_specification() {
    let pattern = Regex::new(r#"-l member:<repository> -p <N> -d "<"#).unwrap();
    assert!(pattern.is_match(&section()));
}

/// bd list stops at 50 rows and -s open,in_progress skips blocked and deferred beads.
#[test]
fn test_the_priority_move_reaches_every_open_bead() {
    let text = section();
    assert_in("bd list --label <slug> -n 0 --json", &text);
    assert!(!text.contains("-s open,in_progress"));
}

/// ADR 0027: priority orders the queue and counts nothing, so P1 has no limit and no slot is left.
#[test]
fn test_priority_orders_the_queue_and_counts_nothing() {
    let text = section();
    assert_in("Priority orders the queue", &text);
    assert_in("P1 has no limit", &text);
    assert!(!text.to_lowercase().contains("slot"));
}

#[test]
fn test_the_change_s_own_discovered_work_goes_beneath_its_part() {
    assert_in(
        r#"bd create "<title>" --parent <part> --no-inherit-labels -l <slug> --deps discovered-from:<id> -p <N>"#,
        &section(),
    );
}

/// bd refuses to close a bead with open children, and a part's last task may be no patch.
#[test]
fn test_a_part_closes_with_its_last_task_after_its_patch_merges() {
    let text = section();
    assert_in(
        "once its patch has merged and the last task beneath it is closed",
        &text,
    );
    assert_in("whoever closes that task", &text);
}

/// The step that confirms a merge removes what the work left, as ADR 0032 decides.
#[test]
fn test_the_ship_removes_what_the_work_left() {
    let text = section();
    assert_in("`weforge-close`", &text);
    assert_in(
        "](docs/adr/0032-nothing-is-left-behind-when-work-merges.md)",
        &text,
    );
}

/// A part left open at its merge for a task no patch delivers closes with that task.
#[test]
fn test_a_part_left_open_for_a_deploy_closes_with_the_merge_in_the_reason() {
    let text = section();
    assert_in("such as a deploy", &text);
    assert_in("with the merge in the reason", &text);
}

/// A migrated epic carries retired issues that are closed already.
#[test]
fn test_the_epic_s_close_resolves_only_the_open_issues_the_epic_answers() {
    assert_in(
        "closes the issues the epic itself answers that are still open",
        &section(),
    );
}

#[test]
fn test_the_planning_section_may_come_last() {
    let middle = "# Contributing\n\n## How WeForge is planned\n\nbd ready\n\n## Next\n\nOther.\n";
    assert_eq!(
        planning(middle),
        Ok("## How WeForge is planned bd ready".to_string())
    );
    let last = "# Contributing\n\n## Earlier\n\nOther.\n\n## How WeForge is planned\n\nbd ready\n";
    assert_eq!(
        planning(last),
        Ok("## How WeForge is planned bd ready".to_string())
    );
}

#[test]
fn test_a_missing_planning_section_fails_with_its_message() {
    assert_eq!(
        planning("# Contributing\n\n## Other\n\nText.\n"),
        Err("CONTRIBUTING.md: the section '## How WeForge is planned' is missing".to_string())
    );
}
