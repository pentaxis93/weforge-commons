//! Tests for CONTRIBUTING.md's planning conventions, which .beads/PRIME.md carried until the Gas City pilot.
use regex::Regex;
use std::fs;
use weforge_commons_checks::root;

fn contributing() -> String {
    fs::read_to_string(root().join("CONTRIBUTING.md")).unwrap()
}

/// The section 'How WeForge is planned', its whitespace collapsed.
fn planning() -> String {
    let text = contributing();
    let start = text.find("## How WeForge is planned").unwrap();
    let end = start + 1 + text[start + 1..].find("\n## ").unwrap();
    text[start..end]
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn assert_in(needle: &str, haystack: &str) {
    assert!(haystack.contains(needle), "{needle:?} not found");
}

#[test]
fn test_the_planning_section_names_the_moments() {
    let text = planning();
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
    let text = planning();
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
        &planning(),
    );
}

/// An edge across scopes gates nothing, and a part in a rig has no parent to inherit the slug from.
#[test]
fn test_a_part_in_a_rig_carries_the_slug_without_a_parent() {
    assert_in(
        r#"bd create "<title>" -t epic -l <slug> -l member:<repository> -p <N> -d "<"#,
        &planning(),
    );
}

#[test]
fn test_a_session_outside_a_rig_names_the_city() {
    assert_in("gc bd --city ~/cities/weforge", &planning());
}

/// bd defaults a new bead to P2, which here means planned and next.
#[test]
fn test_every_create_command_gives_its_priority() {
    let creates = Regex::new(r#"`([^`]*\bcreate "[^`]*)`"#).unwrap();
    let priority = Regex::new(r"-p (<N>|\d)").unwrap();
    let text = planning();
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
    assert!(pattern.is_match(&planning()));
}

/// bd list stops at 50 rows and -s open,in_progress skips blocked and deferred beads.
#[test]
fn test_the_priority_move_reaches_every_open_bead() {
    let text = planning();
    assert_in("bd list --label <slug> -n 0 --json", &text);
    assert!(!text.contains("-s open,in_progress"));
}

#[test]
fn test_the_slot_cap_counts_changes_not_parts() {
    assert_in("at most two changes", &planning());
}

#[test]
fn test_the_change_s_own_discovered_work_goes_beneath_its_part() {
    assert_in(
        r#"bd create "<title>" --parent <part> --no-inherit-labels -l <slug> --deps discovered-from:<id> -p <N>"#,
        &planning(),
    );
}

/// bd refuses to close a bead with open children, and a part's last task may be no patch.
#[test]
fn test_a_part_closes_with_its_last_task_after_its_patch_merges() {
    let text = planning();
    assert_in(
        "once its patch has merged and the last task beneath it is closed",
        &text,
    );
    assert_in("whoever closes that task", &text);
}

/// A migrated epic carries retired issues that are closed already.
#[test]
fn test_the_epic_s_close_resolves_only_the_open_issues_the_epic_answers() {
    assert_in(
        "closes the issues the epic itself answers that are still open",
        &planning(),
    );
}
