# WeForge's work is planned in its issues

Date: 2026-10-29. Status: approved by the operator on 2026-10-29. Home: weforge-commons. Short name: `public-planning`.

## Intent

WeForge's public repositories describe WeForge's planning as happening in the
operator's own planning record, which is private, and describe how that record
works. Two members' committed specs and plans go further and name the operator's
planning tool, carry identifiers of entries inside it, and reproduce its
structure.

The operator wants nothing in WeForge's public repositories to point at their
private life or their private tools in any way. The operator's planning record
orders the operator's own work, as any contributor's does, and is not WeForge's
business. WeForge is an open source project, and its work is planned where any
open source project's is: in its issues, which anyone may pick up or open in
whatever order they choose.

This change makes the public documents say that and removes every reference to
the operator's planning record from the public members' `main` and from their
Radicle issues and patches. The operator's own records take over what the public
documents drop. This is the first change to carry its brief in its home issue,
which is the convention it introduces.

## Goals

- After the change, a search of `main` in every public member, and of the
  current descriptions and comments of their issues and patches, for the terms
  that referred to the operator's planning record and for the identifier
  pattern of its entries, finds nothing that refers to it.
- A stranger finds the conventions a contributor needs in the place any open
  source project keeps them, `CONTRIBUTING.md`, with nothing missing that
  `docs/planning.md` stated: one home per change, home issues and sub-issues,
  where decisions are recorded, how a change arrives in a member, and how to
  file an issue here.
- The decision is recorded as an ADR here, since it binds every member, and
  the ADRs that stated the old arrangement, the superseded ADR 0001 included,
  are brought into line.
- The spec, plan and evidence records of earlier changes stay on `main` as
  records, with the references removed.
- A change's handover brief lives in its home issue, so shaped work is visible
  to anyone.

## Non-goals

- Rewriting history. The references stay in `main`'s history in every public
  member and on every node that replicated them, and a Radicle collaborative
  object keeps every earlier revision of a description; this change limits
  what the current `main` and the current descriptions say.
- The DMCA designated agent in weforge-explorer's terms, which names the
  operator. It is required to be public for now and is a legal arrangement to
  replace when the operator chooses, not a reference to remove.
- The operator's personal email address as the author of three commits on
  `main` in weforge and gazette-works. Only a history rewrite removes it; it
  is accepted and noted nowhere.
- Changing WeForge Method or its Superpowers integration.
- Deciding whether WeForge is a distribution. That question is the operator's
  and stays open.

## Anti-goals

- This change's own spec, plan, evidence, issue and patch descriptions name
  the operator's planning tool, reproduce an identifier from it, quote its
  contents or describe how it works. They describe the references in neutral
  terms, as this document does, so the completion search stays clean.
- Deleting the earlier records from `main` to avoid editing them. The records
  of how WeForge Commons came to be stay.
- A public or local file that tells sessions here about the operator's own
  routine. The operator starts those sessions, and the operator's own records
  instruct them.

## Constraints

- `python3 checks/check.py` passes: every Markdown link resolves, every ADR
  keeps its form (`# N. Title`, a `Date:` line before `## Status`, the four
  sections), and the README's ADR index lists every record, newest first,
  with its status. On `main` today, `docs/planning.md` is linked from
  `AGENTS.md`, `README.md`, ADR 0005 (Consequences) and ADR 0006 (twice, in
  Consequences); no other ADR links to it. Backticked mentions in the earlier
  specs, plans and evidence are not links, and stay as records.
- Radicle patches to `main`; the change is done once its patch is merged.
- [ADR 0003](../../adr/0003-one-home-repository-per-change.md): one home,
  which is this repository; parts elsewhere are sub-issues under
  [ADR 0004](../../adr/0004-a-sub-issue-is-worked-from-its-home.md). ADR 0003
  leaves to each change's home issue whether one session works every part
  from the home or each repository's own session takes its part; for this
  change, one session works every part from the home.
- The repository's ADRs follow Nygard's form. The reference library's reading
  on the ADR lifecycle: ADRs are immutable; a later decision supersedes an
  earlier one and links back to it (library record, 1). What it gave is kept
  privately in
  `pentaxis93-library: citations/weforge-commons/2026-10-29-public-planning-design.md`.
  ADR 0006 already cites this. This change departs from it in four records,
  and the new ADR says why.
- weforge-internal's rule: nothing in it may be copied into a public
  repository, issue or page.

## Approaches

Three were considered.

**A. One change from here, records edited in place.** Chosen. The home is this
repository, with sub-issues in pentaxis93-nix-config and weforge-docket, all
worked by one session from the home. `CONTRIBUTING.md` replaces
`docs/planning.md`; `AGENTS.md` keeps only WeForge's rules; a new ADR records
the decision. Earlier specs, plans and evidence stay as records and lose the
references. In ADRs 0001, 0003, 0005 and 0006, the sentences that state the old
arrangement are replaced with the new one and a dated note says so. Trade-off:
it bends immutability in four records. The operator chose it because
immutability protects the record of a decision, and a pointer to the
operator's private tool was never part of any decision; the record stays
complete, which is what makes a public repository worth trusting.

**B. Remove the records instead of editing them.** Delete the two spec and plan
pairs and both evidence files of 2026-10-27 and 2026-10-28 from `main`, and
supersede ADRs 0005 and 0006 wholesale. Fewer edits, but it loses the record of
how WeForge Commons came to be and leaves two superseded ADRs whose decisions
still hold. Rejected.

**C. Rewrite history.** Needs the delegates to re-sign a new canonical head in
three repositories and every node pruned, while every existing clone keeps the
objects. High cost, no real gain. Ruled out.

## The design

### CONTRIBUTING.md replaces docs/planning.md

A new `CONTRIBUTING.md` at the repository root holds what a contributor needs,
and `docs/planning.md` is deleted; no stub is left, and every link to it is
updated (the README, `AGENTS.md`, ADR 0005 and ADR 0006). It opens by stating
how WeForge is planned, then carries the surviving sections of
`docs/planning.md` with their ADR links:

1. **How WeForge is planned.** WeForge's work is planned in its issues. Each
   member's issues hold its work, and this repository's issues hold the work
   that spans members or concerns the ecosystem itself. Anyone may pick up an
   issue, open one, or send a patch, in whatever order they choose; how a
   contributor orders their own work is their own affair, and WeForge Method
   names no planning tool. Git holds each change's record: its issues, spec,
   plan, patches and evidence.
2. **One home per change**, as `docs/planning.md` states it, with the
   sentence about where the home is first written now pointing at the home
   issue: the home issue names the home as soon as it is known, and the
   brainstorm's approved spec confirms it. The paragraph about who closes the
   home issue loses its sentences about updating the operator's record; a
   change that spans repositories is finished when its home issue is closed.
   The existing rule about a home that moves stays: the first issue is closed
   as routed to the new home issue, or relabelled a sub-issue of it when its
   repository still has a part.
3. **Home issues and sub-issues**, unchanged.
4. **Where decisions are recorded**, unchanged.
5. **How a change arrives**, unchanged except its link to `AGENTS.md`.
6. **Filing an issue here**, unchanged, plus two paragraphs:
   - **A change's brief is its home issue's body.** A change's issue has two
     moments. Anyone may open it before a brainstorm, stating the problem or
     the request and what would complete it; a fresh session can brainstorm
     the change from that issue alone. When the brainstorm ends, the session
     records in the same issue, with `rad issue edit`, what the design
     settled: the home, the parts in each repository and their order, the
     completion condition, and the spec's path on its branch in the home. When
     the brainstorm started from a direct request and no issue exists, the
     session opens the home issue then, with the same content. The spec
     becomes public with the change's patch; until then the brief stands on
     its own.
   - **A change has a short name.** Two or three words in kebab case, chosen
     when the change is shaped. It is the change's branch name, the stem of
     its spec's and plan's filenames after the date, and a label on its home
     issue, so that the same name means the same change in Git and in Radicle.
     This change's is `public-planning`.

Everything in `docs/planning.md` that described the operator's planning record
or how it works is dropped, including the section "Where planning happens".

### AGENTS.md keeps WeForge's rules

The section "Sessions started here" is rewritten. It keeps what is WeForge's
rule, from [ADR 0005](../../adr/0005-a-change-is-designed-from-weforge-ecosystem.md):
a change is designed from here because a session here reaches every member and
can split a change or settle its home; a session in a member works a change
already placed there and brings it back here when it reaches other
repositories; the brainstorm writes the approved spec into the home's checkout
on a branch named for the change, or here when the home does not exist yet;
and planning and execution start in a fresh session in the home, on the spec's
branch, which is this repository's project instruction and takes precedence
over the Method's Superpowers integration for sessions started here.

It describes two kinds of request instead of three. A session here either
brainstorms a change, from a request or from its issue, and ends at the
approved spec, having recorded the brief in the home issue as `CONTRIBUTING.md`
describes (updating the issue when it exists, opening it when it does not); or
it works a change whose home is this repository. The paragraph that names the
operator's planning record and the kind of session that chose the next change
there are dropped, as is the sentence in the repository's first paragraph that
calls this the "public planning home"; it is the public commons. The first
paragraph's link goes to `CONTRIBUTING.md`.

### ADR 0007: WeForge's work is planned in its issues

A new record, `docs/adr/0007-weforge-s-work-is-planned-in-its-issues.md`,
status Accepted, indexed first in the README.

- **Context.** ADR 0001 and ADR 0006 placed WeForge's planning in the
  operator's own planning record, outside WeForge, and the public documents
  here described how it worked; ADR 0005 defined the sessions here by it. The
  operator's requirement that nothing public point at their private life; the
  open source convention that a project is planned in its issues; and the
  observation that the operator's record is one contributor's ordering of the
  work, not the project's plan.
- **Decision.** WeForge's work is planned in its issues, as the CONTRIBUTING
  section above states. A change's brief is its home issue's body, and a
  change has a short name. How a contributor orders their own work is their
  own, and WeForge's public documents name no planning tool and describe none.
  The decisions of ADR 0005 (a change is designed from here; the session
  boundary at the approved spec) and ADR 0006 (ecosystem decisions are public,
  in weforge-commons) stand; what this record replaces is their statements
  about the operator's planning.
- **Consequences.** `CONTRIBUTING.md` and `AGENTS.md` as above. ADRs 0001,
  0003, 0005 and 0006 are amended in place, which this record justifies:
  ADR 0006 cites the reading on immutability (library record, 1), and
  immutability protects the record of a decision; the amended sentences
  described where the operator kept their own notes, which was never a
  decision of this repository's, and each amended record carries a dated note
  naming this ADR. The earlier specs, plans and evidence here, and the
  descriptions of this repository's issues and patches, lose their references
  and stay as records. The same is done in pentaxis93-nix-config and
  weforge-docket under sub-issues of this change's home issue. The operator's own records take over what the public documents
  drop.

### Amendments to ADRs 0001, 0003, 0005 and 0006

Each amended record gains one sentence at the end of its Status section, in
the form `Amended 2026-10-29 by [ADR 0007](…): <what changed>.`, and the
amended sentences read as follows.

- **ADR 0001**, Context: the paragraph that says where the planning that works
  happens, that only the operator and the agents write there, and that it is
  private and stays so, and the later sentences that contrast the operator's
  private planning with a public commons, are rewritten to say that the
  operator's own planning is the operator's and outside WeForge. The record
  stays Superseded; the amendment changes no decision.
- **ADR 0003**, Decision: the sentence that says where the home is first
  written, naming the operator's record, becomes: the home is written in the
  home issue as soon as it is known, and the brainstorm's approved spec
  confirms it.
- **ADR 0005**, Decision: the first three paragraphs become: a change is
  designed from weforge-commons; the brainstorm starts here, in a fresh
  session, from a request or from the change's issue; it settles the home as
  part of the design, writes the approved spec into the home's checkout on a
  branch named for the change (here, when the home does not exist yet),
  records the brief in the home issue, updating it when it exists and opening
  it when it does not, and ends without starting planning. The fourth and
  fifth paragraphs stay. Consequences: the first paragraph names the brief and
  then the spec as the handover artifacts, the brief being the home issue;
  the last paragraph links `CONTRIBUTING.md` instead of `docs/planning.md`.
  The title and filename keep "weforge-ecosystem", as records do.
- **ADR 0006**, Context: the sentences saying the planning that is nobody
  else's business lives in the operator's record, which stays private, become:
  how any contributor orders their own work is their own and outside WeForge.
  The sentence about the deleted issue says it quoted private planning.
  Consequences: the sentence that says where the operator's planning stays
  becomes: the private work of running WeForge stays in weforge-internal, and
  a contributor's own planning stays theirs. Its two links to
  `docs/planning.md` go to `CONTRIBUTING.md`.

### The earlier records here

The specs `docs/superpowers/specs/2026-10-27-ecosystem-planning-repository-design.md`
and `docs/superpowers/specs/2026-10-28-weforge-commons-design.md`, the plans
`docs/superpowers/plans/2026-10-27-ecosystem-planning-repository.md` and
`docs/superpowers/plans/2026-10-28-weforge-commons.md`, and the evidence files
`docs/evidence/2026-10-ecosystem-repository.md` and
`docs/evidence/2026-10-weforge-commons.md` are edited so that no line refers
to the operator's planning record: its name, the name of the tool, the
identifiers of its entries, its structure, its rules, quoted lines from it,
and the tool calls that read or wrote it. A sentence that only reported such a
step is rewritten to say the operator's own records were updated, or removed
when nothing else remains of it. A plan task whose whole subject was the
operator's record becomes a one-line note that the step was the operator's
own. The records keep everything else.

### The completion search

The completion test is one search, run over every tracked file on `main` in
each public member and over the current description and comments of each of
its issues and patches (`rad issue show`, `rad patch show`), case insensitive,
for a fixed list of terms and for the identifier pattern
`[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}`. It passes when
nothing it finds refers to the operator's planning.

The list of terms is itself a reference to the record, so it is not written in
any public place. It lives in weforge-internal, the private home for the work
of running WeForge, at `operations/public-search-terms.md`, written by the
brainstorm session of 2026-10-29 from the audit of that day: the name of the
tool, the word the public documents used for the record, and the words for its
mechanics, each with a note of the generic uses that are not hits (a CSS
property in weforge-explorer, a terminal element in pentaxis93-nix-config).
The home issue points at that file by repository and path. The builder reads
the terms there, runs the search, and records in this change's evidence that
it was run, in which repositories, and that it found nothing, without
reproducing the terms.

On 2026-10-29 the identifier pattern matches, across all six public members'
`main`, only identifiers of the operator's record: twelve here and one in
pentaxis93-nix-config; no tracked file holds a disk, filesystem or service
identifier of that shape. A new match after the change is therefore a hit.

The home issue lists each file to edit with its line numbers as of a named
commit of that repository's `main`, so that the numbers stay meaningful while
the builder edits.

### Radicle issues and patches

On 2026-10-29 the search found, here, two closed issues and three merged
patches whose root descriptions refer to the operator's record in passing, and
no hit in any comment or later revision; it found nothing in any other public
member's issues or patches (one hit in weforge-explorer is a CSS badge style).
The five descriptions are edited with `rad issue edit` and `rad patch edit` to
the same standard as the documents. An edit changes the local node's copy of
the object, so after editing the builder runs `rad sync --announce` for this
repository and confirms on another node, or through the seed's HTTP API, that
the current descriptions there read as edited. The object's history keeps the
earlier text, and the records of this change say so.

### Parts in other members

Two sub-issues, labelled and worded under ADR 0004, each stating its part in
full so that it could be worked from its repository alone, both worked by the
home's session:

- **pentaxis93-nix-config**: its plan of 2026-10-28 carries, in one task, an
  identifier of an entry in the operator's record and an instruction that
  refers to the record's own rules; its design spec of the same date refers to
  the operator's record in nine places and numbers the work by the record's
  own grouping in some forty lines. The part removes the references and the
  numbering, so that each affected sentence stands on its own. The sentences
  that give the month in which the operator's other machines join lose the
  month and keep that they join later: the timing is the operator's, not the
  hosts'. This is the design's call.
- **weforge-docket**: its design spec of 2026-10-24 refers to the operator's
  planning in four places and quotes a position held there. The part rewrites
  those sentences to stand on their own.

Each part's completion test is the same search in that repository.
weforge-explorer, weforge and gazette-works have no references to remove.

### The operator's own records

The operator's own records take over what the public documents drop. The
brainstorm session of 2026-10-29 updates them itself, as its last act after
the spec is approved, because it has the operator's access and the content in
hand; the plan carries no task for it, and the home issue lists it as a part
already done. The public records of this change say only that the operator's
own records were updated.

### The home issue

The brainstorm session opens the home issue here before it ends, labelled
`public-planning`, with the brief as its body: the purpose, the parts in each
repository with the files and line numbers to edit as of a named commit, the
parts already done, the order, the completion condition with the pointer to
the search terms in weforge-internal, and the spec's path on the
`public-planning` branch. The sub-issues in pentaxis93-nix-config and
weforge-docket are opened by the session that works them, each naming the
home issue by its full ID.

## Left to the builder

- The exact wording of `CONTRIBUTING.md`, `AGENTS.md`, ADR 0007 and the
  amendments, within what this document fixes.
- The order of tasks, and whether the sub-issues are worked before or after
  the home's patch, provided the home issue closes last.
- Whether each earlier record is edited line by line or a paragraph is
  rewritten, judged by what keeps the record readable.
- The patch description.
