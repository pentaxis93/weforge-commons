//! Tests for what CONTRIBUTING.md says of planning.
use weforge_commons_checks::{OrFail, read, root};

fn contributing() -> String {
    read(&root(), "CONTRIBUTING.md").or_fail()
}

#[test]
fn test_a_bead_that_answers_an_issue_names_it() {
    assert!(contributing().contains("--external-ref"));
}
