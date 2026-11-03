use std::fs;
use weforge_commons_checks::{documents, links, root};

#[test]
fn every_relative_link_resolves() {
    let root = root();
    let mut count = 0;
    for path in documents(&root) {
        let text = fs::read_to_string(&path).unwrap();
        for target in links(&text) {
            if target.contains("://") || target.starts_with('#') || target.starts_with("mailto:") {
                continue;
            }
            let without_anchor = target.split('#').next().unwrap();
            let resolved = path.parent().unwrap().join(without_anchor);
            assert!(
                resolved.exists(),
                "{}: missing {target}",
                path.strip_prefix(&root).unwrap().display()
            );
            count += 1;
        }
    }
    assert!(count > 0, "no documentation link was checked");
}

#[test]
fn documents_are_found_without_git() {
    let tree = tempfile::tempdir().unwrap();
    let base = tree.path();
    for name in [
        "README.md",
        "docs/guide.md",
        "target/skipped.md",
        ".beads/skipped.md",
    ] {
        let path = base.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "text\n").unwrap();
    }
    fs::write(base.join("notes.txt"), "text\n").unwrap();
    assert!(!base.join(".git").exists());
    assert_eq!(
        documents(base),
        vec![base.join("README.md"), base.join("docs/guide.md")]
    );
}

#[test]
fn links_leave_out_code_spans_and_fences() {
    let text = "[a](one.md) `[b](two.md)`\n```\n[c](three.md)\n```\n~~~\n[d](four.md)\n~~~\n[e](five.md#x)\n";
    assert_eq!(links(text), vec!["one.md", "five.md#x"]);
}
