use regex::Regex;
use weforge_commons_checks::{
    OrFail, documents, first_word, read, relative, root, sections, tables,
};

const RECORD: &str = "docs/adr/0036-radicle-is-weforge-s-only-source-and-github-holds-read-only-mirrors-of-its-live-repositories.md";

/// The fourteen repositories mirrored, each with its GitHub name, its RID and its visibility.
const MIRRORS: [(&str, &str, &str); 14] = [
    ("weforge-city", "rad:zBHqhkM1cFioJbwsVithywp6wLVx", "public"),
    ("weforge-hub", "rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr", "public"),
    (
        "weforge-commons",
        "rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY",
        "public",
    ),
    (
        "weforge-method",
        "rad:z2LuffJQq988nTwt4xePkdaD8kpYE",
        "public",
    ),
    (
        "weforge-explorer",
        "rad:zfDzx7HXQQjT1x9ue1iMyHsjydQy",
        "public",
    ),
    (
        "weforge-docket",
        "rad:z4De6Hp2tRvKbzFq85uyybQucNnii",
        "public",
    ),
    (
        "weforge-internal",
        "rad:z3dAKigw9d31yebBYECBqDH7nDHEc",
        "private",
    ),
    (
        "weforge-liaison",
        "rad:zuvZcHNYEQ9Zm2wyoqTtVaeTigQB",
        "private",
    ),
    (
        "gazette-works",
        "rad:z3uwKPq1r8VKRzdvFBNmyJbBouZUW",
        "public",
    ),
    (
        "gazette-craft",
        "rad:zHJVYL5q3WW7umfLXAab65pLEB5a",
        "public",
    ),
    (
        "escapewheel.org",
        "rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6",
        "public",
    ),
    (
        "pentaxis93-nix-config",
        "rad:z4CJuBukmtGdmNLCdVSGj5dRAWn5s",
        "public",
    ),
    (
        "pentaxis93.dev",
        "rad:z4ZDkDzcL752P8qzZrQXuUen1Yc8K",
        "public",
    ),
    (
        "prayer-wheel",
        "rad:z3V6mdzcLjXgLXF8PJ9e7HXZFkLJw",
        "public",
    ),
];

/// The record's text with each run of whitespace folded to one space, so that a phrase or a
/// command wrapped across lines still counts.
fn record() -> String {
    let text = read(&root(), RECORD).or_fail();
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The record's text with the paragraph kept, for the checks that read its structure.
fn record_lines() -> String {
    read(&root(), RECORD).or_fail()
}

#[test]
fn the_record_is_titled_dated_and_accepted() {
    let text = record_lines();
    assert_eq!(
        text.lines().next(),
        Some(
            "# 36. Radicle is WeForge's only source, and GitHub holds read-only mirrors of its live repositories"
        )
    );
    assert!(
        text.lines().any(|line| line == "Date: 2026-11-23"),
        "{RECORD}: 'Date: 2026-11-23' is missing"
    );
    let status = sections(&text, "## ")
        .into_iter()
        .find(|(heading, _)| heading == "Status")
        .map(|(_, lines)| first_word(&lines));
    assert_eq!(status.as_deref(), Some("Accepted"));
}

#[test]
fn the_record_names_the_fourteen_mirrors_with_their_rids_and_visibility() {
    let (_, decision) = sections(&record_lines(), "## ")
        .into_iter()
        .find(|(heading, _)| heading == "Decision")
        .expect("ADR 0036 has a Decision section");
    let (columns, rows) = tables(RECORD, "Decision", &decision)
        .or_fail()
        .into_iter()
        .find(|(columns, _)| columns.iter().any(|column| column == "GitHub name"))
        .expect("ADR 0036 lists the GitHub mirrors in a table");
    for column in ["RID", "Visibility"] {
        assert!(
            columns.iter().any(|heading| heading == column),
            "{RECORD}: the mirror table has no {column} column"
        );
    }
    assert_eq!(rows.len(), MIRRORS.len(), "{RECORD}: mirror count");
    for (name, rid, visibility) in MIRRORS {
        let cell = format!("`{rid}`");
        assert!(
            rows.iter().any(|row| row["GitHub name"] == name
                && row["RID"] == cell
                && row["Visibility"] == visibility),
            "{RECORD}: missing mirror {name} with RID {rid}, {visibility}"
        );
    }
    assert!(
        decision
            .join(" ")
            .contains("The fourteen repositories mirrored"),
        "{RECORD}: the Decision must state that fourteen repositories are mirrored"
    );
}

#[test]
fn the_record_names_the_six_left_out() {
    let text = record();
    for left_out in [
        "attics",
        "original database archive",
        "pages proof",
        "tesserine-gazette",
        "weforge-weforge-ops",
        "weforge-infra",
    ] {
        assert!(
            text.contains(left_out),
            "{RECORD}: the repository left out, {left_out}, is missing"
        );
    }
}

#[test]
fn the_record_states_both_limits_of_the_credential() {
    let text = record();
    assert!(
        text.contains("sudo") && text.contains("no-root gate"),
        "{RECORD}: the limit that a session escalating with sudo can read the keys is missing"
    );
    assert!(
        text.contains("snapshots") && text.contains("retention"),
        "{RECORD}: the limit that the host's local snapshots hold the keys is missing"
    );
}

#[test]
fn the_record_gives_the_four_procedures_as_commands() {
    let text = record();
    for command in [
        "bin/nix build .#github-mirrors-list",
        "bin/ops mirror setup --list result <name>",
        "bin/ops mirror setup --check --list result <name>",
        "sudo rm /var/lib/github-mirrors-keys/<name> /var/lib/github-mirrors-keys/<name>.pub /var/lib/github-mirrors-public/<name>.pub",
        "sudo systemctl restart github-mirrors-keys.service",
        "bin/ops mirror setup --replace-key --list result <name>",
        "sudo touch /var/lib/github-mirrors/hold/<name>",
        "sudo rm /var/lib/github-mirrors/hold/<name>",
        "gh repo delete pentaxis93/<name> --yes",
        "A forced `main` recalls nothing",
    ] {
        assert!(
            text.contains(command),
            "{RECORD}: the procedure's step {command:?} is missing"
        );
    }
    assert!(
        text.contains("By hand:"),
        "{RECORD}: a step without a command must be marked as a step by hand"
    );
}

#[test]
fn the_key_replacement_supplies_its_own_list() {
    let text = record();
    let start = text
        .find("- **A key replaced.**")
        .unwrap_or_else(|| panic!("{RECORD}: the key replacement procedure is missing"));
    let end = text[start..]
        .find("- **A mirror stopped.**")
        .map(|offset| start + offset)
        .unwrap_or_else(|| panic!("{RECORD}: the procedure after the key replacement is missing"));
    let procedure = &text[start..end];
    for command in [
        "bin/nix build .#github-mirrors-list",
        "bin/ops mirror setup --replace-key --list result <name>",
    ] {
        assert!(
            procedure.contains(command),
            "{RECORD}: the key replacement must give {command:?} itself, since it \
             cannot rely on the procedure for a mirror added"
        );
    }
}

#[test]
fn the_setup_enables_a_mirror_and_no_switch_follows_it() {
    let text = record();
    assert!(
        text.contains("the operator's setup is what enables it"),
        "{RECORD}: the record must say that the setup enables the mirror"
    );
    assert!(
        !text.contains("enabled last") && !text.contains("entry enabled"),
        "{RECORD}: the record must not end a procedure with a separate switch"
    );
}

#[test]
fn the_record_holds_no_host_address_and_no_key() {
    let text = record_lines();
    for (what, pattern) in [
        ("an IPv4 address", r"\b\d{1,3}(\.\d{1,3}){3}\b"),
        ("a private key", r"-----BEGIN"),
        ("a public key", r"ssh-(ed25519|rsa) AAAA"),
        ("a GitHub token", r"\b(ghp_|github_pat_)"),
    ] {
        assert!(
            !Regex::new(pattern).unwrap().is_match(&text),
            "{RECORD}: holds {what}"
        );
    }
}

#[test]
fn the_readme_says_where_the_source_is_before_it_lists_the_members() {
    let readme = read(&root(), "README.md").or_fail();
    let headings: Vec<String> = sections(&readme, "## ")
        .into_iter()
        .map(|(heading, _)| heading)
        .collect();
    let source = headings.iter().position(|heading| heading == "Source");
    let members = headings.iter().position(|heading| heading == "Members");
    assert!(
        source.is_some() && source < members,
        "README.md: '## Source' must come before '## Members', got {headings:?}"
    );
    let notice = sections(&readme, "## ")
        .into_iter()
        .find(|(heading, _)| heading == "Source")
        .map(|(_, lines)| lines.join(" "))
        .unwrap_or_default();
    for needed in [
        "rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY",
        "https://weforge.build/nodes/seed.weforge.build/rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY",
        "https://seed.weforge.build/z4AwmzGV2fgzyck7sCvy8cwNqeJpY.git",
        "GitHub holds a read-only mirror",
    ] {
        assert!(
            notice.contains(needed),
            "README.md: the '## Source' notice is missing {needed}"
        );
    }
    assert!(
        !mirror_link().is_match(&notice),
        "README.md: the '## Source' notice names the GitHub mirror without linking it"
    );
}

/// The names a mirror on the list takes on GitHub besides the one the table gives: the city's
/// mirror takes `pentaxis93-city` under ADR 0039.
const RENAMED: [&str; 1] = ["pentaxis93-city"];

/// The address of a GitHub mirror on the list, in any form a link would take.
fn mirror_link() -> Regex {
    let names: Vec<String> = MIRRORS
        .iter()
        .map(|(name, _, _)| *name)
        .chain(RENAMED)
        .map(regex::escape)
        .collect();
    Regex::new(&format!(
        r"(?i)(^|[^\w./-])(https?://)?(www\.)?github\.com/pentaxis93/({})(\.git)?([/#?)>\]`'\x22\s,;:]|[.!?](\s|$)|$)",
        names.join("|")
    ))
    .unwrap()
}

/// The dated records of a change's day, which keep the links they were written with.
const DATED: [&str; 3] = [
    "docs/superpowers/specs/",
    "docs/superpowers/plans/",
    "docs/evidence/",
];

#[test]
fn no_document_links_a_github_mirror() {
    let root = root();
    let pattern = mirror_link();
    for path in documents(&root).or_fail() {
        let name = relative(&root, &path);
        if DATED.iter().any(|dated| name.starts_with(dated)) {
            continue;
        }
        let text = read(&root, &path).or_fail();
        if let Some(found) = pattern.find(&text) {
            panic!(
                "{name}: links the GitHub mirror {:?}; a shared link points to WeForge: \
                 the Explorer page or the seed's clone address",
                found.as_str().trim_end()
            );
        }
    }
}

#[test]
fn a_mirror_link_is_found_in_each_of_its_forms() {
    let pattern = mirror_link();
    for text in [
        "<https://github.com/pentaxis93/weforge-commons>",
        "[mirror](https://github.com/pentaxis93/escapewheel.org)",
        "https://github.com/pentaxis93/weforge-hub.git",
        "see https://github.com/pentaxis93/prayer-wheel/tree/main",
        "https://github.com/pentaxis93/weforge-method",
        "its mirror at https://github.com/pentaxis93/gazette-works.",
        "`https://github.com/pentaxis93/weforge-docket`",
        "github.com/pentaxis93/pentaxis93.dev, and",
        "https://github.com/pentaxis93/pentaxis93-city",
    ] {
        assert!(pattern.is_match(text), "{text:?} was not found");
    }
    for text in [
        "https://github.com/pentaxis93/sigil-workings",
        "https://github.com/pentaxis93/weforge-commons-attic",
        "https://example.org/github.com/pentaxis93/weforge-commons",
        "https://notgithub.com/pentaxis93/weforge-commons",
        "https://github.com/radicle-dev/radicle-explorer",
        "https://github.com/pentaxis93/weforge-commons.example",
        "`gh repo delete pentaxis93/<name> --yes`",
    ] {
        assert!(!pattern.is_match(text), "{text:?} was taken for a mirror");
    }
}

/// The text of one `## ` section of the record, its whitespace folded to single spaces.
fn record_section(heading: &str) -> String {
    let (_, lines) = sections(&record_lines(), "## ")
        .into_iter()
        .find(|(name, _)| name == heading)
        .unwrap_or_else(|| panic!("{RECORD}: the {heading} section is missing"));
    lines
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn the_record_keeps_shared_links_on_weforge() {
    let status = record_section("Status");
    for needed in [
        "Amended 2026-12-19 by the change `weforge-links`",
        "No shared link to a repository WeForge serves points to its GitHub mirror.",
        "Their reason: WeForge is the forge the city supports",
    ] {
        assert!(
            status.contains(needed),
            "{RECORD}: the amendment of 2026-12-19 in Status is missing {needed:?}"
        );
    }
    let consequences = record_section("Consequences");
    for needed in [
        "the seed's anonymous clone address",
        "without linking the mirror",
    ] {
        assert!(
            consequences.contains(needed),
            "{RECORD}: the rule for the Source section in Consequences is missing {needed:?}"
        );
    }
    assert!(
        !consequences.contains("and its mirror's address"),
        "{RECORD}: the Source section no longer gives the mirror's address"
    );
}
