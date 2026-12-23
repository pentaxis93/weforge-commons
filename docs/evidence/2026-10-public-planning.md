# WeForge's planning in its issues, October 2026

Record of the change that placed WeForge's public planning in its issues and
removed references to the operator's planning record from the public members.
It belongs to the
spec (`docs/superpowers/specs/2026-10-29-public-planning-design.md` at `93b5e31`), the
plan (`docs/superpowers/plans/2026-10-29-public-planning.md` at `93b5e31`) and
[ADR 0007](../adr/0007-weforge-s-work-is-planned-in-its-issues.md).
Its home issue is `e0fb966b449ff68cbc7435dce1f3bd70c84b46da` in
weforge-commons. The commands and results below come from the execution notes
and ledger; they describe the completed work before this evidence was written.
Steps 1–8 name the execution commits before reshape; Step 9 names the merged
documents commit.

The work ran on 2026-10-29 on the development host under the Radicle identity
babbie (`did:key:z6Mkj8Xj5E73628Jhxv2JgTkhWqPod7LNqZsiw9JP5kC6JBD`),
with `rad` 1.10.3. The session reached mani over ssh to confirm the edited
Radicle objects there.

## Step 1: The approved spec

The spec was marked approved and committed with the plan as `b7fa224` on
`public-planning`. `python3 checks/check.py` passed: 6 decision records,
51 links, 18 repository rows and 6 decision rows.

Ruling P1 kept the running notes outside the repository's delivered documents,
in the ignored execution workspace, so the later staging of earlier evidence
could not commit the notes. This file is the public account written from them.
Ruling R9 retained the plan's original instruction about the notes' location
as a record of what was planned; P1 records what was done instead. Ruling P4
required the session attribution trailer on every commit. Under Ruling P5,
the controller committed the spec's approval and performed the Radicle actions;
implementers handled document content and its commits.

## Step 2: The search terms

The terms file is in weforge-internal at
`operations/public-search-terms.md`, merged as `8609dbe`. Its contents are
not reproduced here. Patch `a5fdb0a5dc00db1e107edfe57fa3b1b1d7d2f087`
carried it; reshape also added the `operations/` entry to that repository's
README. `git diff --check` was clean. A scratch copy supplied the searches.

## Step 3: The home issue

Home issue `e0fb966b449ff68cbc7435dce1f3bd70c84b46da` was opened with the
label `public-planning`. Its body had no search match, and synchronization
reached three seeds. The operator confirmed that their own records had been
updated. The home issue remained open for the final evidence and closure.

## Step 4: Contributor conventions

Commit `0e4d705` replaced the former planning document with `CONTRIBUTING.md`.
`python3 checks/check.py` passed with 6 decision records and 51 links.
Ruling R3 made the short-name example name `public-planning` directly, so a
contributor could understand it without this session's context. Ruling R2
allowed this work to proceed while the terms-file review ran, since the work
was in separate repositories.

## Step 5: Sessions started in Commons

Commit `8af00ec` rewrote `AGENTS.md` around the two kinds of session: one
brainstorms a change, and one works a change homed here.
`python3 checks/check.py` passed. Ruling R4 allowed the next task to proceed
during this task's review because its files were distinct; any fix waited
until the other implementer had finished to avoid a shared-index conflict.

## Step 6: ADR 0007

Commit `9fedea1` added and indexed ADR 0007, recording that WeForge's work is
planned in its issues. `python3 checks/check.py` validated 7 decision records.

## Step 7: Earlier decisions

Commit `eea885d` amended ADRs 0001, 0003, 0005 and 0006 in place, with dated
Status notes. Ruling P3 followed the files' actual sections and the plan's
line locations where the spec's section names differed; the intended content
was the same. Review found that ADR 0001's retained Decision referred to a
reason the amended Context no longer supplied. Ruling R6 restored that
historical reason in a neutral sentence, committed as `8ee68b0`, without
changing the retained Decision. `python3 checks/check.py` passed.

Ruling R10 retained the historical reasons for privacy in ADR 0001's Decision
and ADR 0006's Context. They name no record or tool, describe superseded
decisions, and were left under the spec's requirement to preserve decisions.
That judgment was raised to the caller.

## Step 8: Earlier change records

Commit `b81028e` edited six earlier records and reworded one generic phrase in
this change's spec. Ruling R1 required that last edit so the spec itself
would add no search match; it describes a terminal element in neutral words.
`python3 checks/check.py` passed.

## Step 9: The documents patch and review fixes

Patch `7e159f3de6714ff0f00f76289e0bca8e69111e7c` carried the Commons
documents and merged as `1b5134fb2b3cd458333ed475cb32fcacfd63f0a8`.
Each implementation commit had a task review. The whole-branch review then
reported 2 Important and 11 Minor findings, with no Critical finding.

Ruling R8 put all 13 findings into one fix wave, including an item title from
the operator's planning record that the terms search did not catch, and
wording that made ADR 0007 state positive rules. Commit `7119045` addressed
the findings. The fix also exposed another item title split across lines in
the earlier ecosystem-repository evidence, near line 140. A search with
whitespace normalized found that occurrence alone across the six members'
main revisions and the three change branches. Ruling R13 included its
removal in the same wave, as follow-up commit `da8e452`. Scoped re-review
reported 14 addressed, none open, and no new breakage.

Reshape folded `8ee68b0`, `7119045` and `da8e452` into the commits whose
files they completed. The resulting tree equalled the reviewed tree at
`da8e452`; an accepting review was recorded. At each of the six resulting
commits, `python3 checks/check.py` passed with 7 decision records, 64 links,
18 repository rows and 7 decision rows. The main checkout was advanced and
the home issue was updated.

One Minor finding was deferred: ADR 0007 describes the spec becoming public
with the patch, while `CONTRIBUTING.md` qualifies that statement for private
homes. It was outside the fix wave's scope and was raised to the caller.

## Step 10: Current Radicle text

Ruling R5 moved this work ahead of the documents patch's merge because the
objects could be edited independently. Ruling P2 made the full search govern
the scope, including objects beyond the plan's initial list. Searching current
text through `rad cob show` covered 16 objects: descriptions, comments,
revision descriptions and review summaries, excluding earlier edit entries.

| Object | ID | Edit |
| --- | --- | --- |
| Issue | `640b342337ad315a02452afcfcc2abdc6064b13a` | `rad issue edit -d` |
| Issue | `c34ff32a5ed3ed3861d883e1af8d8e14934fd3ad` | `rad issue edit -d` |
| Patch | `31ae2406d93f000f77b5793803724c51f71726c0` | `rad patch edit -m` |
| Patch | `347aa18539e80a0a644f9447976e2d892c4d9cf6` | `rad patch edit -m` |
| Patch | `d064561aa27f9008e115012cec37945b85e9be6a` | `rad patch edit -m` |
| Patch review summary | `1fff64442258103aae643c14d810774691fe1a29` | `rad cob update` with `review.edit` |

The patch descriptions were edited without `--revision`, which would have
folded the title into the description. The review summary needed
`rad cob update`: `rad patch review` keeps one review per author and revision.
An additional review operation containing the replacement text was recorded
first, but the object's state ignores it; the explicit edit changed the
existing summary.

Re-search found only two generic matches: comment `7c27cd8` on issue
`640b342` and patch `13dc8c4`, both naming weforge-work's historical Spec Kit
ledger, a Git file. `rad sync --announce` synchronized with two seeds. The
seed's HTTP API and `ssh mani rad cob show` returned the edited text for all
six objects. Each object's history retains the earlier text; this change
edited current text rather than erasing history.

## Step 11: pentaxis93-nix-config

Sub-issue `260cc217688370ee29215025a33a835774d62976` in
pentaxis93-nix-config (`rad:z4CJuBukmtGdmNLCdVSGj5dRAWn5s`) carried the
label `sub-issue` and named the home issue in its first line. Patch
`f1d57410befd80cfd346d9df55495e954f37a6ad` merged as
`098f6a399d9012e7136555c212b345b710f4b33d`; the sub-issue was solved and
the home issue updated.

`tests/run --quick`, with `WEFORGE_INFRA_EXTRA_CHECKOUT=worktree` and `NIX`
from weforge-infra, reported all checks passed. Its output also contained
pre-existing dependency diagnostics: a manifest/metadata skip and a resolver
warning, alongside dirty-tree warnings. These were deferred to the repository
owner. Ruling R7 allowed this part and the docket part to run alongside
Commons work because each used a separate repository and worktree.

## Step 12: weforge-docket

Sub-issue `476e6f6491d6300150fe480fb08e031b45883fb5` in weforge-docket
(`rad:z4De6Hp2tRvKbzFq85uyybQucNnii`) carried the label `sub-issue` and
named the home issue in its first line. Patch
`bd432a90dc9b93642dfbd59f31c2a2c932992f4f` merged as
`10d8dd55eda2e470db9b0b278debdb6b6c612497`; the sub-issue was solved and
the home issue updated.

`cargo fmt --check` and, on rerun, `cargo clippy --all-targets -- -D warnings`
exited 0. The first clippy attempt ran out of disk space during the concurrent
Nix build. The rerun used `CARGO_TARGET_DIR` on `/tmp`; the test attempt
could not link because that filesystem also lacked space. `cargo test` is
recorded as not run, not as a pass. Ruling R12 allowed delivery with fmt and
clippy passing and that explicit limit because the patch changed one Markdown
file and no Rust code.

## Step 13: The completion search

After the three public patches merged, the completion search ran on
2026-10-29 against the six repositories below. For each repository it fetched
Radicle refs with `git fetch rad`, then searched the fetched main tree:

```sh
git grep -n -i -E -f <terms> rad/main
git grep -n -E '<identifier-pattern>' rad/main
```

The terms came from weforge-internal `operations/public-search-terms.md`,
merged as `8609dbe`. Ruling R14 added a search with whitespace normalized
for multi-word terms spanning line breaks, since line-based grep missed the
residue found during the fix wave. Ruling R11 also required reading for item
titles and indirect references to the operator's planning record that a terms
search cannot identify.

The object search covered every issue and patch's current text through
`rad cob show`: descriptions, comments, revision descriptions and review
summaries, excluding earlier edit entries. The counts distinguish matching
tree lines from objects containing matches.

| Repository | Main | Term lines | Identifier lines | Split matches | Objects searched | Objects with matches |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| weforge-commons | `1b5134f` | 25 | 0 | 0 | 17 | 2 |
| weforge | `451da68` | 4 | 0 | 0 | 42 | 1 |
| weforge-docket | `10d8dd5` | 0 | 0 | 0 | 16 | 0 |
| weforge-explorer | `df17201` | 39 | 1 | 0 | 20 | 3 |
| gazette-works | `42f9ff8` | 12 | 0 | 0 | 57 | 4 |
| pentaxis93-nix-config | `098f6a3` | 10 | 0 | 0 | 7 | 0 |

Every remaining match was judged generic:

- **weforge-commons:** tree matches concern weforge-work's historical Spec Kit
  ledger and its own planning document, weforge-method's own planning
  document, the old Commons repository's own planning document, reusing that
  repository, and a spec's Status field. Object matches are comment `7c27cd8`
  on issue `640b342` and patch `13dc8c4`, both naming the historical ledger.
- **weforge:** tree matches concern the CLI's own planning document and links
  to it, plus an HTTP response's first line in test support. Patch `21bf466`
  names the client's own planning document, a Git file.
- **weforge-docket:** neither the tree nor current object text matched.
- **weforge-explorer:** tree matches concern CSS and component visual styles
  and variants, incidental bytes in a lockfile hash and a PNG, and the test
  fixture at `crates/radicle-httpd/src/api/v1/repos/job.rs:163`. The fixture
  accounts for the single identifier-pattern match. Patch `1055ca1` has two
  Codex session identifiers in its review summary; neither identifies an
  entry in the operator's planning record. Patch `be9818a` names
  weforge-cli's own planning document. Patch `a76ef9a` describes removing a
  sentence in weforge-explorer's `docs/upstream.md` about how to size patches.
  Ruling R15 judged it generic because it names no record, tool or structure;
  the brainstorm's audit had reached the same judgment.
- **gazette-works:** tree matches concern Gazette's own planning document,
  edits to it and CSS focus-ring styles. The four matching objects concern
  Gazette's own planning document.
- **pentaxis93-nix-config:** tree matches concern the terminal prompt
  component, its checks and its port, plus an incidental lockfile hash
  sequence. No current object text matched.

The completion search found nothing referring to the operator's planning
record. Ruling R16 required this evidence itself to add zero term matches,
including when it describes generic results; it therefore describes them
without repeating the matching text.

## Step 14: The operator's own records

The brainstorm session updated the operator's own records. The operator
confirmed this on 2026-10-29.

## Left for the operator

The host disk containing `/var/mnt/scratch` and `/` reached 100% during the
nix-config check. `~/.local/share/weforge-infra` held about 19 GB, mostly a
Nix store. The session did not garbage-collect that shared infrastructure.
Space needs attention before the unrun docket tests can be completed.

The nix-config dependency diagnostics and the deferred ADR 0007 wording
finding remain with their owners. The historical-reason judgment under
Ruling R10 was also raised to the caller.

At this evidence-writing handoff, publication of the evidence patch and
closure of the home issue remain. The execution ledger records both
sub-issues solved; the final closure step calls for confirming their state,
merging the evidence, and only then closing the home issue.
