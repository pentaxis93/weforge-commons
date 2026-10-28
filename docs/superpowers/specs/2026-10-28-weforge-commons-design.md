# WeForge Commons: the ecosystem's record goes public

Date: 2026-10-28. Status: approved by the operator on 2026-10-28. Home:
this repository, which the change renames weforge-commons.

## Intent

On 2026-10-28 the Gazette's front page reported that four public WeForge
projects now direct their coding agents to a private repository for the
decisions that bind them: "Neither [the contribution guide] nor the agents'
instructions explains a public route to amend the authoritative shared record
or request access", and the public copy of the auto-update rule "names its
private copy as authoritative". The report is accurate. The four public
members (weforge, weforge-explorer, docket, gazette-works) carry the sentence
that names weforge-ecosystem, a private repository, as the record, and so do
the three private ones (weforge-infra, weforge-method, weforge-internal). ADR
0001 saw the pointer problem and answered it only for rules an outsider must
obey, which public documents were to restate; the record itself, its
reasoning and the route to change it stayed private. That answer was also
only half built: two of the four public members have no `CONTRIBUTING.md`,
and one of the "public documents" ADR 0004 names, the Method's
`weforge:radicle` skill, lives in weforge-method, which is private.

The operator's judgment on reading the report: the reason for keeping the
planning repository private no longer holds. The private planning that ADR
0001 protects lives in the operator's outline, which stays private. What this
repository holds is what the members share: the decision records, the list of
members, the description of how WeForge plans, and the specs, plans and
evidence of changes whose subject is the ecosystem. Nothing in it is private.
An audit on 2026-10-28 of every tracked file found no credential, address,
hostname or infrastructure detail; the only private fact is the Radicle ID of
weforge-internal in the members list, which is an identifier and opens
nothing. The repository's Radicle storage holds one branch, `main`; the
design branch of a later change exists only in the local checkout. The
repository is therefore a commons, and the operator wants it named one.

A repository's issues, patches and reviews publish with it. This repository
has three issues and nine patches, all by babbie. Two issues and every patch
describe the work recorded on `main`. The third, b574f029 "Proposed ADRs from
weforge-work's roadmap ledger", closed and declined, summarises seven
proposals against the outline's strategy and quotes fragments of it. It is
deleted before the repository goes public, as The repository below records.

This design makes the ecosystem's record public under the name
weforge-commons, records the decision as an ADR that supersedes ADR 0001's
privacy clause, gives the pointer in every member a public target, and
retires the dormant first attempt at a commons.

## Goals

- The authoritative record of every decision that binds more than one
  WeForge repository is readable by anyone, at the place the members point
  to, with its reasoning.
- Anyone can propose a shared decision, or a change to one, by the ordinary
  route: an issue or a patch on the public repository.
- Every reference to the record in a member, public or private, names a
  repository the reader can open.
- One repository is called WeForge Commons. The first attempt at one is
  retired by the existing precedent, its history kept.

## Non-goals

- Carrying anything from the old weforge-commons into the new. Its
  Collaboration Protocol 0.1.0, its Spec Kit constitution and skills, and its
  open patch and issue stay in the attic's history.
- Making the outline, weforge-internal or any other private thing public. The
  outline keeps every level of the operator's planning; weforge-internal
  keeps the private work of running WeForge.
- Deciding now whether conventions WeForge publishes for outside use, such as
  a protocol, live here too. ADR 0001 sent them to "a public commons"; this
  repository is now one, and whether such an artifact belongs here or in a
  home of its own is decided when one exists.
- A reply to the Gazette, a contributor-relations process, or any machinery
  beyond the ordinary Radicle issue and patch.
- Changing the Method's Superpowers integration or the outline's rules.
- Making weforge-method public. ADR 0004 counts the Method's `weforge:radicle`
  skill among the public documents that state the sub-issue rule, and the
  Method is a private repository: its skills reach the operator's hosts, not
  outside readers. This change closes that gap without touching the
  Method's visibility: `docs/planning.md` here already states the rule in
  full, in "Home issues and sub-issues", and becomes public with the
  repository; ADR 0006 names it as the public statement of the rule.

## Anti-goals

- A second copy of any record. The public copy of ADR 0002 in weforge stays
  marked moved and keeps pointing at the record here; nothing new is
  mirrored.
- A rule written as a prohibition. The ADR and the planning page say what
  goes here and where private things live, not what is forbidden.
- Exposing what has not been audited. Everything in the repository's Radicle
  storage publishes with it: every ref, issue, patch and review, not only
  the tree on `main`. The audit above is repeated over all of it by the plan
  immediately before the identity revision that makes the repository
  public, and the revision is irreversible in effect.

## Constraints

- A Radicle identity revision (name, description, visibility) needs a
  majority of the three delegates to accept it: babbie proposes and mani
  accepts, whatever the threshold says. Two revisions are needed, one per
  repository.
- ADRs are immutable. ADR 0001 to 0005 keep their text, including the name
  weforge-ecosystem and the word private; a Status note on ADR 0001 says
  what superseded it. The Method's ADR 0014 and weforge's ADR 0001 and 0002
  likewise keep their text; weforge's two Status notes change, because a
  Status is the one part of a record that moves.
- The members' checkouts sit beside this one on the development host, and a
  session started here reaches every member by path.
- Retirement follows the precedent of weforge-work-attic: the repository is
  renamed with the `-attic` suffix, its description says what replaced it,
  and its README's first paragraph says it is retired and where the current
  thing is.
- The seed's registry accepts public repositories only, so registration
  follows the visibility change, through `weforge init --existing`.
- The sub-issue convention of ADR 0004 governs every part in another
  repository. The Docket part landed on 2026-10-27, so a labelled issue in a
  member Docket serves is skipped.
- This repository's `checks/check.py` validates the ADR series, the README's
  tables and every Markdown link; the README change must pass it.
- Gazette reports on the public members; the change will be reported, and
  every part of it is public work.

## What the library says

Consulted through the `library` skill on 2026-10-28; checksums verified
against the cards.

- Andrew Harmel-Law, *Facilitating Software Architecture* (9781098151867,
  `facilitatingsoftwarearchitecture.epub`, sha256 17614a48),
  `OEBPS/ch08.html#ch08_transparency_for_social_cohesion_and_trust_1728359502820964`,
  "Transparency for Social Cohesion and Trust", read in full. Transparency
  around decisions is what lets anyone influence the many small decisions
  that drift a system, and trust is built by watching decision power
  exercised in the open; the forum is open "so that anyone in the
  organization can attend". Also
  `OEBPS/ch06.html#ch06_introducing_architecture_decision_records_1728364283183110`,
  "Introducing Architectural Decision Records", read in full: ADRs are
  immutable and superseded rather than rewritten, and the series as a group
  "tell[s] an essential story of a software system, steps and missteps
  alike".
- Tanusree McCabe, *Fundamentals of Enterprise Architecture*
  (`fundamentalsofenterprisearchitecture.epub`, sha256 f63f8a35),
  `OEBPS/ch04.html#ch04_distribute_transparent_to_find_1721833294243264`
  "Distribute: Transparent to Find" and
  `#ch04_distribute_single_source_of_truth_1721833294243290` "Distribute:
  Single Source of Truth", both read in full. Architecture information must
  be findable where a reader would look, "if someone has to go hunting ...
  the information is not transparent enough"; there is one authoritative
  source, and a copy elsewhere should be "encouraged to contribute ... to the
  official source of truth and link to it". That is the defect the Gazette
  found: weforge's public copy of ADR 0002 links to a source nobody outside
  can read.
- Sam Newman, *Building Microservices*, 2nd edition
  (`buildingmicroservices2ndedition.epub`, sha256 b5de62e5),
  `OEBPS/ch15.html#idm45699524963712` "Internal Open Source" with its three
  subsections, read in full. The shape of the proposal route: core
  committers stay the owners, anyone else "make[s] the change yourself and
  send[s] them a pull request", and the owners accept the cost of
  gatekeeping. Newman's caution that a service is opened to outside patches
  once its core is stable applies: the series has five records and a settled
  form.

These passages support the choice; they do not make it. The operator's
reason is that the privacy had no purpose left.

## Approaches

Two decisions were taken in the brainstorm, each from three alternatives.

**Where the public record lives.** The operator chose A.

- **A. Make this repository public.** The record, its reasoning and the
  proposal route become readable in one step; the ID every member already
  cites is kept. Costs an identity revision, a superseding ADR, and a
  wording change in every pointer.
- **B. Keep this repository private and publish the decisions in a public
  commons.** Keeps the planning home private, but creates two copies of
  every record, which is the "private copy is authoritative" confusion the
  Gazette reported, and the proposal route still ends in a private
  repository.
- **C. Keep this repository private and finish the mitigation ADR 0001
  promised**, a `CONTRIBUTING.md` in every public member stating each
  binding rule and a route to propose a change. Smallest change; the
  critique stands as written.

**Which repository becomes WeForge Commons.** The operator chose A.

- **A. This one, renamed and made public.** Keeps the ID that seven members'
  `AGENTS.md`, weforge's two Status notes, the Method's ADR 0014, the
  sub-issue convention and the outline's decision lines already cite, and
  under which the live home issues exist. The old weforge-commons retires as
  weforge-commons-attic.
- **B. The old weforge-commons, emptied and refilled.** Keeps the ID that
  app.radicle.xyz links, but inherits a history and name that mislead (the
  reason ADR 0001 rejected adapting weforge-proposals) and forces a change
  of ID everywhere the current one is cited.
- **C. Keep both names**, this repository public as weforge-ecosystem and the
  old Commons dormant. Cheapest, but two public repositories then claim to
  be what WeForge shares.

The old weforge-commons was examined before the second decision. Created
2026-09-03 under the Spec Kit regime, it holds a MUST-rule constitution, a
`.specify` tree and Spec Kit skills for both harnesses, an `AGENTS.md` that
names weforge-work as its planning space, Collaboration Protocol 0.1.0 (about
4,600 lines of specification, 2,100 conformance fixture files and two Python
evaluators that nothing in the ecosystem consumes), one open patch on a branch
the checkout still sits on, and one open issue that is a defect against the
Method's reshape skill. Dormant since 2026-09-24. Nothing in it is carried
forward.

## The design

### The repository

The repository's Radicle identity changes in one revision: name
`weforge-commons`, visibility public, description "WeForge Commons: the
decisions, members and planning conventions the WeForge ecosystem shares".
The ID `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY` and the three delegates are
unchanged. Once public, a delegate registers it with the seed from the
checkout with `weforge init --existing rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, so
it is seeded and appears in the directory, and mani and oreb seed it, which
the operator has had open since 2026-10-27.

Before the revision, the plan repeats the audit over everything the storage
holds, in babbie's Radicle storage for the repository under `rad path`: the
refs `git ls-remote rad` lists, the whole history behind each of them with
`git log --all --full-history -p`, so commit messages and past diffs are
read and not only the tips' trees, and every issue, patch and review,
searched for credentials, addresses, hostnames and infrastructure detail and
read for fragments of the outline. The result is recorded in the evidence
file. The audit of 2026-10-28 over `main`'s full history found only
weforge-internal's Radicle ID, which stays: the members list records the
rule's answers, and a private repository's ID opens nothing. Patch 276bbf2,
an open duplicate of a merged patch, is archived.

Issue b574f029 is deleted before the revision, by the operator's decision of
2026-10-28, and before the repository is seeded anywhere it is not already:
`rad issue delete` on babbie removes the issue's ref, and a fetch transfers
only what a ref reaches, so the deletion is what keeps the text from
leaving babbie. Mani and oreb are checked for a copy of the issue and, if
one is found, it is deleted there too; nothing seeds the repository on mani,
oreb or the seed until the check is clean. The objects behind the deleted
ref stay in babbie's storage until pruned; pruning them is housekeeping
done with git's own tools while the node is stopped, or left, since no fetch
reaches them, and the evidence says which. A search for a distinctive phrase
from the issue across every ref and every collaborative object, on each
node, confirms the result. Editing the issue was not an option, because an
edit adds to an issue's history and the original text publishes with it;
publishing it as it is was declined, because the fragments are the
outline's thinking, which this change leaves private. The decision the
issue recorded, that the seven proposals were declined, is already in the
outline, and the decision line there is rewritten to say the issue was
removed before the repository went public.

The local checkout holds a branch the storage does not, `nix-config-design`,
with its worktree: the approved spec of "Create the configuration repository
with Babbie as its first host", staged here under ADR 0005 until
pentaxis93-nix-config exists. It is the kind of spec the home boundary above
sends to a private home while its content is private, and it stays a local
branch, never pushed to `rad` or opened as a patch here, until it moves to
its own repository. The audit's scope is the storage; the plan says so, and
says the branch is left alone.

The checkout directories on the development host are renamed to match,
`weforge-ecosystem` to `weforge-commons` and `weforge-commons` to
`weforge-commons-attic`, so that a session started in the Commons finds the
members by path as before and the attic is not mistaken for the Commons. The
rename happens between sessions, after the executing session has ended and
before the next session starts in either directory, because a session
renaming the directory it runs in loses its working directory and the
harness keeps writing to the old path. It is host work: the two `mv`
commands, `git worktree repair` for the worktrees attached to each
(`nix-config-design` and the branch of this change are attached to this
one), the worktrees directory under `/var/mnt/scratch/worktrees` renamed to
match, and the harness's per-project memory directory, whose name derives
from the checkout's path, moved with it. The outline's bullets that send the
next session to `weforge-ecosystem, branch nix-config-design` are rewritten
to the new path.

### ADR 0006

`docs/adr/0006-ecosystem-decisions-are-public-in-weforge-commons.md`, titled
"Ecosystem decisions are public, in weforge-commons", supersedes ADR 0001 in
two of its parts, the repository's name and its privacy, and carries the rest
forward unchanged: the ADR series in Nygard's form, each repository's own
series, the Method's series, and the sentence every member carries. ADR 0001's
Status becomes "Superseded by ADR 0006 on <date>", linking the record, with
the rest of its text untouched.

Its Context tells what happened: the Gazette's report of 2026-10-28 and what
it found; the reason ADR 0001 gave for privacy and why it does not apply to
what the repository holds; the audit; the library passages above; and the
alternatives, both decisions' B and C, in the Context where a reader tempted
to reopen them will look.

Its Decision:

- The ecosystem's planning repository is public and is named
  weforge-commons, WeForge Commons. It holds what the members share and
  anyone may read: the decision records that bind more than one repository,
  the list of members, the description of how WeForge plans, and the spec,
  plan and evidence of each change whose home it is.
- The operator's planning stays in the outline, and the private work of
  running WeForge stays in weforge-internal. A thing that is nobody else's
  business has a home in one of those; the Commons is where a thing goes
  once it is everyone's.
- A decision is proposed by the ordinary route: an issue here, or a patch
  that adds a record. Anyone may open either; the delegates accept.
- Every member's `AGENTS.md` carries the sentence: "Decisions that bind more
  than one WeForge repository are recorded in weforge-commons
  (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), a public repository; a change that
  touches such a decision cites the record there or proposes one."
- A member's public documents still state the rules its own contributors
  must follow, because a contributor reads the member, and link the record
  here. The record is the source; the member's document is where the reader
  looks. The sub-issue rule of ADR 0004 is stated publicly in
  `docs/planning.md` here, "Home issues and sub-issues".
- A reference to the record gives a reader a way to reach it: the Radicle
  ID, and in a document a contributor reads, the clone command and the
  Explorer page,
  `https://weforge.build/nodes/seed.weforge.build/rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`,
  because a bare ID resolves only for someone who already knows WeForge's
  seed.
- What makes this repository a change's home, now that it is public: the
  change's subject is what the members share, a convention every member
  adopts, a release that sequences them, a migration across them, as ADR
  0003 says. A change whose substance is private infrastructure or the
  private work of running WeForge has its home in weforge-infra or
  weforge-internal, even when it touches more than one repository, and its
  spec, plan and evidence stay there. A spec staged on a branch here while
  its home does not exist yet, as ADR 0005 allows, is for a public home.

Its Consequences name every document the change touches, listed under Parts
below, and say that ADRs 0001 to 0005 and the Method's ADR 0014 keep the
name weforge-ecosystem and the word private as the history they are, and
that the name in their titles and text, ADR 0005's title included, now
refers to weforge-commons.

### This repository's documents

- `README.md`: the opening paragraph says what WeForge Commons is, that it is
  public, who reads it (anyone reading or contributing to a member, the
  operator, the operator's agents), how to reach it (the clone command and
  the Explorer page) and how to propose a decision. The
  Members table gains a Visibility column, so a reader knows which members
  they can open; the Not members table is unchanged; the Dormant section
  goes; the Retired table gains weforge-commons-attic, retired on the date
  the attic revision is accepted, replaced by weforge-commons; the Decisions
  index gains 0006 and marks 0001 superseded. Every "weforge-ecosystem"
  that means the repository today becomes "weforge-commons"; the name stays
  in the Retired table's "Replaced by" cells for weforge-proposals and
  weforge-work-attic as history, with the ID that makes it resolvable. The
  Not members table already lists gazette, the record Gazette's key writes,
  registered with WeForge since 2026-10-24; it stays as it is.
- `AGENTS.md`: the first paragraph names the repository weforge-commons and
  drops "a private repository" from the pointer sentence; the rest is
  unchanged.
- `docs/planning.md`: "Where decisions are recorded" replaces the paragraph
  on the private repository with the public route: anyone can read the
  record and propose one, and a member's public documents state the rules
  its contributors must follow and link the record. "One home per change"
  gains the boundary from ADR 0006: a change whose substance is private has
  a private home. "Home issues and sub-issues" keeps the rule and drops its
  last sentence, which says a home here is out of reach of nodes without
  access. The name changes throughout. "Where planning happens" is
  unchanged: the outline is private and stays so.
- `checks/check.py` changes only if the README's new column needs it.

### Parts in other repositories

Each is a sub-issue of the home issue here, by ADR 0004, and lands after the
ADR is on `main` here and the identity revision is accepted, so that every
pointer, once changed, names a repository that exists under that name.

1. **weforge-commons, the old one** (`rad:z6k5SHCkrAeE5ZMJiURaLvBkEN3c`),
   first, so the name is free before this repository takes it. One identity
   revision: name `weforge-commons-attic`, description "Retired first attempt
   at a public commons, replaced by weforge-commons". Its README's first
   paragraph becomes the retirement notice in the attic form, pointing at
   `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, and the two sentences in its
   `AGENTS.md` that name weforge-ecosystem as its planning space are
   rewritten to say the repository is retired and the Commons is at that ID.
   Its eleven open patches, ten of them from September with heads that never
   reached `main`, are archived; its open issue, a reshape defect, is refiled
   in weforge-method and closed here with the new issue's ID. The checkout's
   branch is left as it is; the part is worked from `rad/main` in a
   worktree.
2. **weforge** (`rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr`): the `AGENTS.md`
   sentence; the Status of its ADR 0001 ("Superseded by weforge-commons ADR
   0001 ... a public repository; see weforge-commons ADR 0006") and of its
   ADR 0002 ("Moved to weforge-commons ADR 0002 ..., a public repository, on
   2026-10-27, still in force. The text stays here ...; the moved copy is
   the record."). The text under Status is untouched. Its `CONTRIBUTING.md`
   gains the sentence for contributors: where the decisions that bind more
   than one WeForge repository are recorded, with the ID, the clone command
   and the Explorer page, and that anyone may propose one there.
3. **weforge-method** (`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`): the sentence in
   `AGENTS.md`, `loader/README.md` and
   `methodologies/superpowers/README.md`, and wherever the connect step or
   the `weforge:radicle` skill gives it to a repository; the builder finds
   every occurrence of the ID. ADR 0014 keeps its text. The change reaches
   the host as the Method's changes do.
4. **docket** (`rad:z4De6Hp2tRvKbzFq85uyybQucNnii`),
   **weforge-explorer** (`rad:zfDzx7HXQQjT1x9ue1iMyHsjydQy`),
   **gazette-works** (`rad:z3uwKPq1r8VKRzdvFBNmyJbBouZUW`),
   **weforge-infra** (`rad:z4UfkCMB1pmskpWMQUutj8yr7aLF3`),
   **weforge-internal** (`rad:z3dAKigw9d31yebBYECBqDH7nDHEc`): the
   `AGENTS.md` sentence. Each repository's own check runs. The three public
   ones also carry the contributors' sentence of part 2 in the document a
   contributor reads: weforge-explorer in its `CONTRIBUTING.md`; docket and
   gazette-works, which have none, in a short contributing paragraph of
   their `README.md`. Writing them a full contribution guide is not part of
   this change.
5. **weforge-proposals** (`rad:z4W72hnr2d1xZ7k1cN7RGWYywep9k`, public, retired)
   and **weforge-work-attic** (`rad:z5FC16HK8tZVyRCmuugFxsAwsUiU`, private,
   retired): the retirement notice in each README says the planning moved to
   weforge-ecosystem, "a private repository". It is rewritten to name
   weforge-commons at the same ID, public. weforge-proposals is public, so
   its notice has the Gazette's defect exactly; weforge-work-attic's is
   rewritten so that it is true. Neither is a member; each is worked from
   `rad/main` in a worktree, and weforge-proposals' flake check runs.

### The outline

The change is an item under WeForge › Development, "Make the ecosystem's
record public as WeForge Commons (home: weforge-commons)", with its
decision lines and one status line. By the operator's decision of
2026-10-28 it takes the visible focus slot: its mirror replaces the mirror of
"Resolve Gazette's repository boundaries" under Current focus › Execution
priorities, and the decision line there is rewritten to say so. "Resolve
Gazette's repository boundaries" keeps its status line and its place under
Gazette; it loses only its mirror, and it is a candidate again at the next
refill, chosen by the outline's rule like any other. Under "Create the
ecosystem planning repository", the decision line that says the repository
is private, and the one that says weforge-commons stays dormant and cites
issue b574f029, are rewritten to today's truth with a pointer to this item,
the second saying the issue was removed before the repository went public.
Every other node that states weforge-ecosystem as current fact is rewritten
by the outline's snapshot rule; those found on 2026-10-28, besides the
item's own decision lines that say "weforge-ecosystem's AGENTS.md" and "a
session started in weforge-ecosystem": the ADR 0001 line under WeForge
command and seed, which also says "(private)"; the ADR 0002 citations under
Reliable autonomous development, under Gazette › Permanent publication ›
Have the Gazette guest follow gazette-works' trunk, and in the cockpit
branch's handover brief; "No weforge-ecosystem record filed" under Resolve
Gazette's repository boundaries; and the two bullets under Create the
configuration repository that send the next session to the
`nix-config-design` branch here. The builder searches the outline for the
name and the ID before and after. Whoever closes the last part rewrites the
status line, removes the mirror and refills the slot by the outline's rule.

The brainstorm that wrote this design creates the item, its decision and
status lines and the mirror once the design is approved, and before planning
starts.

### Order and completion

The home issue here lists the parts in this order: first the audit, the
deletion of issue b574f029 and the archiving of patch 276bbf2, so that
nothing else happens in the repository while the issue is still in it;
then the attic revision, so the name is free and its date known; then the
documents here (one patch: ADR 0006, README, AGENTS.md, planning.md, this
spec on `main`), which can then state the attic's retirement date as a
fact; then this repository's identity revision, registration and seeding;
then the seven member parts and the two retired repositories' notices, in
any order; then the outline; then the evidence file. One session works
every part from the home, as the ecosystem repository's own change was
worked. The README's word "public" is written one step ahead of the
revision that makes it true, and the evidence patch, last, records the
revision's acceptance. The checkout rename follows the session, as The
repository above says.

The change is complete when: ADR 0006 is on `main` here and the README
indexes it; the identity revision naming the repository weforge-commons and
public is accepted; the repository is registered with the seed and listed in
the directory at weforge.build; the attic revision is accepted and its README
says so and its patches are archived; every member's `AGENTS.md`, weforge's
two Status notes, the Method's three documents and the two retirement
notices carry the new sentence or note, merged to their `main`; the outline
is rewritten as above; and
`docs/evidence/2026-10-weforge-commons.md` on `main` records each step with
its command and observed result, including the audit and both revision IDs.

## Left to the builder

- The exact wording of ADR 0006 and the README's opening, within the
  decisions above.
- Whether the README's Visibility column needs a change to `check.py`, and
  the change if so.
- The command sequence for each identity revision and for registration, and
  how mani's acceptance is obtained; the evidence records what was run.
- The sub-issue bodies, each stating the local change in full as ADR 0003
  requires.
- The audit's search terms; at least credentials, IP addresses, hostnames,
  tailnet and storage details, and sops references.
- Renaming the checkout directories and moving the harness's memory
  directory, or reporting it as left to the operator if the session cannot.
