use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use weforge_commons_checks::{OrFail, documents, links, read, records, relative, root};

/// A temporary tree holding the files, each with its text.
fn tree_with(files: &[(&str, &str)]) -> tempfile::TempDir {
    let tree = tempfile::tempdir().unwrap();
    for (name, text) in files {
        let path = tree.path().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    tree
}

#[test]
fn every_relative_link_resolves() {
    let root = root();
    let mut count = 0;
    for path in documents(&root).or_fail() {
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
    let tree = tree_with(&[
        (".gitignore", "target/\n.beads/\n"),
        ("README.md", "text\n"),
        ("docs/guide.md", "text\n"),
        ("target/skipped.md", "text\n"),
        (".beads/skipped.md", "text\n"),
        ("notes.txt", "text\n"),
    ]);
    let base = tree.path();
    assert!(!base.join(".git").exists());
    assert_eq!(
        documents(base),
        Ok(vec![base.join("README.md"), base.join("docs/guide.md")])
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

#[test]
fn the_walk_follows_the_gitignore_files_of_the_tree() {
    let tree = tree_with(&[
        (".gitignore", "target/\n.beads/\n"),
        ("docs/.gitignore", "drafts/\n"),
        ("README.md", "text\n"),
        ("docs/guide.md", "text\n"),
        (".github/guide.md", "text\n"),
        (".git/skipped.md", "text\n"),
        ("docs/.git/skipped.md", "text\n"),
        ("target/skipped.md", "text\n"),
        (".beads/skipped.md", "text\n"),
        ("docs/drafts/skipped.md", "text\n"),
    ]);
    let base = tree.path();
    symlink("..", base.join("docs/loop")).unwrap();
    symlink("../README.md", base.join("docs/linked.md")).unwrap();
    assert_eq!(
        documents(base),
        Ok(vec![
            base.join(".github/guide.md"),
            base.join("README.md"),
            base.join("docs/guide.md"),
        ])
    );
}

#[test]
fn the_walk_applies_no_other_source_of_ignore_rules() {
    // Each source sits where it would take effect if the walk applied it. The `.gitignore`
    // above the root also holds `[z-a]`, which the crate cannot parse, so the walk fails if it
    // so much as reads that file.
    let outer = tree_with(&[
        (".gitignore", "*.md\n[z-a]\n"),
        ("tree/.git/info/exclude", "docs/guide.md\n"),
        ("tree/.ignore", "README.md\n"),
        ("tree/README.md", "text\n"),
        ("tree/docs/guide.md", "text\n"),
    ]);
    let base = outer.path().join("tree");
    assert_eq!(
        documents(&base),
        Ok(vec![base.join("README.md"), base.join("docs/guide.md")])
    );
}

#[test]
fn a_gitignore_the_walk_cannot_parse_fails_both_walks() {
    // `[z-a]` is a range that runs backwards, which the crate rejects. It would read a lone `[`
    // as itself, without an error.
    let tree = tree_with(&[(".gitignore", "[z-a]\n"), ("README.md", "text\n")]);
    for found in [documents(tree.path()), records(tree.path())] {
        let message = found.expect_err("the walk reports the pattern");
        assert!(message.starts_with(".gitignore: "), "{message}");
    }
}

#[test]
fn a_directory_the_walk_cannot_read_fails_both_walks() {
    let tree = tree_with(&[("README.md", "text\n"), ("docs/locked/guide.md", "text\n")]);
    let locked = tree.path().join("docs/locked");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
    // The mode binds every account but root. Where the directory stays readable the test cannot
    // make the error and asserts nothing; compute runs the tests as an account other than root.
    let readable = fs::read_dir(&locked).is_ok();
    let found = [documents(tree.path()), records(tree.path())];
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
    if readable {
        return;
    }
    for found in found {
        let message = found.expect_err("the walk reports the directory");
        assert!(message.starts_with("docs/locked: "), "{message}");
    }
}
