use regex::Regex;
use weforge_commons_checks::{OrFail, documents, read, relative, root};

/// A link to one of the GitHub mirrors that ADR 0036 lists.
fn mirror() -> Regex {
    Regex::new(
        r"(?i)(^|[^\w./-]|//)(www\.)?github\.com/pentaxis93/(weforge-(city|hub|commons|method|explorer|docket|internal|liaison)|gazette-(works|craft)|escapewheel\.org|pentaxis93-(nix-config|city)|pentaxis93\.dev|prayer-wheel)(\.git)?([^\w.-]|\.(\s|$)|$)",
    )
    .unwrap()
}

/// What no document here may hold.
fn secrets() -> [(&'static str, Regex); 4] {
    [
        (
            "an IPv4 address",
            r"\b(25[0-5]|2[0-4]\d|1?\d?\d)(\.(25[0-5]|2[0-4]\d|1?\d?\d)){3}\b",
        ),
        ("a private key", r"-----BEGIN"),
        ("a public key", r"ssh-(ed25519|rsa) AAAA"),
        ("a GitHub token", r"\b(ghp_|github_pat_)"),
    ]
    .map(|(what, pattern)| (what, Regex::new(pattern).unwrap()))
}

#[test]
fn no_document_links_a_github_mirror_or_holds_a_host_address_or_a_key() {
    let root = root();
    for path in documents(&root).or_fail() {
        let name = relative(&root, &path);
        let text = read(&root, &path).or_fail();
        // A dated spec keeps the links it was written with.
        assert!(
            name.starts_with("docs/superpowers/specs/") || !mirror().is_match(&text),
            "{name}: links a GitHub mirror, where the Explorer page or the seed's clone address belongs (ADR 0036)"
        );
        for (what, pattern) in secrets() {
            assert!(!pattern.is_match(&text), "{name}: holds {what}");
        }
    }
}

#[test]
fn a_mirror_link_and_an_address_are_found_and_their_likes_are_not() {
    for link in [
        "see [it](https://github.com/pentaxis93/weforge-commons.git)",
        "github.com/pentaxis93/prayer-wheel/tree/main",
        "at https://github.com/pentaxis93/gazette-works.",
        "https://www.github.com/pentaxis93/weforge-hub",
    ] {
        assert!(mirror().is_match(link), "{link}");
    }
    for link in [
        "https://github.com/pentaxis93/",
        "https://github.com/pentaxis93/sigil-workings",
        "https://github.com/pentaxis93/weforge-commons-attic",
        "https://github.com/gastownhall/beads",
        "https://example.org/github.com/pentaxis93/weforge-commons",
        "https://example.org/www.github.com/pentaxis93/weforge-commons",
    ] {
        assert!(!mirror().is_match(link), "{link}");
    }
    let [(_, address), ..] = secrets();
    assert!(address.is_match("ssh root@192.0.2.17"));
    assert!(!address.is_match("version 1.2.3.400"));
}
