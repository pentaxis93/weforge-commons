use std::fs;
use weforge_commons_checks::{OrFail, documents, links, read, relative, root};

#[test]
fn every_relative_link_resolves() {
    let root = root();
    let mut count = 0;
    for path in documents(&root) {
        let text = read(&root, &path).or_fail();
        for target in links(&text) {
            if target.contains("://") || target.starts_with('#') || target.starts_with("mailto:") {
                continue;
            }
            let without_anchor = target
                .split_once('#')
                .map_or(target.as_str(), |(file, _)| file);
            let resolved = path.parent().unwrap_or(&root).join(without_anchor);
            assert!(
                resolved.exists(),
                "{}: missing {target}",
                relative(&root, &path)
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

#[test]
fn a_file_that_is_not_utf8_fails_with_its_path() {
    let tree = tempfile::tempdir().unwrap();
    fs::create_dir_all(tree.path().join("docs")).unwrap();
    fs::write(tree.path().join("docs/notes.md"), [0xFF_u8]).unwrap();
    assert_eq!(
        read(tree.path(), "docs/notes.md"),
        Err("docs/notes.md: the file is not UTF-8 text".to_string())
    );
}

#[test]
fn a_file_that_cannot_be_read_fails_with_its_path() {
    let tree = tempfile::tempdir().unwrap();
    let message = read(tree.path(), "docs/absent.md").expect_err("docs/absent.md does not exist");
    // What follows the path is the operating system's account of the error.
    assert!(
        message.starts_with("docs/absent.md: ") && message.len() > "docs/absent.md: ".len(),
        "{message}"
    );
}
