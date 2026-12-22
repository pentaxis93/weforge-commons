# 34. A build ends at its reviewed proposal where its owner merges, and the forge is the record of the owner's verdict

Date: 2026-11-20

## Status

Proposed

It stays Proposed until the feature `owner-merge` is complete, and is
accepted then with
[ADR 0031](0031-a-released-factory-s-defaults-are-cautious-and-its-owner-sets-its-autonomy-in-the-city-s-settings-file.md)
and
[ADR 0033](0033-the-factory-signs-as-itself-on-every-forge-and-on-github-it-is-an-app-its-owner-registers-and-installs.md),
where they are still Proposed. The record decides for both forges. The
factory release builds its Radicle half, and the next release its GitHub half,
so the record is accepted in the next release, when the GitHub half is built.

Amends
[ADR 0020](0020-a-project-names-its-forge-and-the-factory-reaches-it-through-the-forge-contract.md):
the forge contract has thirteen verbs, `comments` and `comment` joining the
eleven.

Amends
[ADR 0031](0031-a-released-factory-s-defaults-are-cautious-and-its-owner-sets-its-autonomy-in-the-city-s-settings-file.md):
when `owner-merge` lands, its consequence that a build which stops at its
proposal is resumed or finished by hand is replaced. Such a build waits, and
its owner's merge, of any shape the forge records, finishes the part with no
hand; on Radicle a rebase or a squash counts once it is pushed to the patch
as a revision.

Amends
[ADR 0032](0032-nothing-is-left-behind-when-work-merges.md):
at an owner's merge, a commit is proven merged by the merged head's descent
from it, and what the merge does not hold is kept by a ref.

Amended 2026-12-21 by
[ADR 0045](0045-weforge-hosts-a-factory-for-each-of-second-wind-s-clients-and-the-operator-s-factory-runs-on-the-same-hosting.md)
and
[ADR 0047](0047-the-weforge-ecosystem-has-no-front-door-and-weforge-does-not-aim-at-mass-adoption.md):
the factory release, which was to build the Radicle half first and leave the
GitHub half to the next release, is replaced by the private city, which
builds to GitHub. When each half is built follows the route, not a release.
The light install of
[ADR 0019](0019-the-factory-s-front-door-is-a-light-install-in-the-adopter-s-own-account-and-the-box-is-its-always-on-form.md),
which this record's consequences name, is superseded.

## Context

[ADR 0031](0031-a-released-factory-s-defaults-are-cautious-and-its-owner-sets-its-autonomy-in-the-city-s-settings-file.md)
has a released factory stop at its reviewed proposal unless its owner turns
the merge on. Without that line in the city's `weforge.toml`, `weforge-forge
merge` refuses with `operator-merge`, and the build waits for its owner. The
feature `factory-definition` builds the refusal and leaves the waiting to the
feature `owner-merge`.

As `factory-definition` builds it, the stop is a park, which is how the
factory reports a failure. A build that stops for its owner:

- **reports a failure.** Its merge step is set `blocked`, the Mayor is mailed
  that a build parked, the card, the city's summary of its work, marks the
  line `parked`, and the build's root closes failed. The session that waits
  for the publish helper waits by polling, which no session can do for days.
- **needs the Mayor's hand at the end.** After the owner merges, the Mayor
  resumes the step, and a session starts to read the forge and confirm what a
  program could have read.
- **accepts a merge only at the tested commit, with passing checks.** An
  owner who pushed a commit to the proposal before merging, or merged over a
  check that had not passed, leaves the Mayor to finish the part by hand.
  Both are the owner's right.
- **has no answer for an owner who does not merge.** An owner may ask for a
  change, or close the proposal, and nothing reads either.

The same stop meets a hand's work, so in a released factory a feature waits
for its owner at least twice: once for its plan, and once for each part.

Gas City's `gastown` pack meets the same need in `pr-merge-reconcile`: the
work carries a record of its pull request, a patrol reads GitHub, and GitHub's
merge commit, not the pull request's head, decides the merge.

The design that answers this is the spec of `owner-merge` in weforge-method
(`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`,
`docs/superpowers/specs/2026-11-17-owner-merge-design.md`), approved by the
operator on 2026-11-17 and revised since for the decisions dated below. It is
recorded here because it binds the pack, the forge contract and every project
a released factory delivers to. It applies these principles:

- The proposal is its owner's. The factory never merges it for them, never
  closes it against them, and never holds their merge to a condition of its
  own.
- The forge is the record of the verdict. A proposal is merged when its forge
  says so, and the factory infers nothing from a branch.
- Waiting is not failing. A wait holds no session, spends nothing and has no
  time limit, and a released factory takes no decision from its owner's
  silence.
- The factory never puts out a change it knows is broken.
- An act is held by the program that performs it, and a judgement is an
  agent's.
- The obligation to dissent holds for every agent, the factory toward its
  owner included.

The courses weighed:

- **Where the wait is held.** *The merge step stays `blocked` and is resumed
  in place by a program once the owner has merged:* it keeps one workflow
  from sling to close, but `blocked` is Gas City's word for work that cannot
  go on, so the card and the sweep would read a park unless each learned an
  exception, and the build's root would still close failed. *The build ends at
  its reviewed proposal, and the work waits:* chosen. Gas City's own build
  ends there in success. *A native gate,* Gas City's `gh:pr`: the operator
  held this feature's plan until the design of the city's watch,
  `native-watch`, had weighed it. That design answered on 2026-11-20 that a
  gate carries one of the wait's jobs, noticing a GitHub merge or close, and
  none of the others: not Radicle, not the owner's word, not the close, and
  not a wait that blocks nothing (weforge-method's
  `docs/superpowers/specs/2026-11-20-native-watch-design.md`, "The gate
  answer").
- **What counts as the owner's merge.** *The tested commit with passing
  checks:* the factory's own merge needs it, but applied to an owner it is a
  condition on their act. *What the forge says, with the difference from what
  was tested recorded:* chosen. The merge stands whatever the factory thinks
  of it, so what is left in the factory's power is to record truthfully what
  was tested and what was merged.
- **How a request for changes is read.** *The forge's review states:* an
  owner asks as often in a plain comment, and a question has no state at all.
  *Everything the owner writes on the proposal, read by an agent:* chosen,
  since telling a request from a question or a thank-you is judgement.
- **Who answers the owner.** *A session of the build:* it could not start
  further work, and judges on a build's models. *The Mayor:* chosen. It holds
  the feature's brief, and adding work and charging a hand are already its
  acts.
- **How a round of further work is worked.** *A task added to the part and
  the convoy slung again:* it would pass every gate a build passes, but it
  rests on what Gas City's convoys do that no one has measured, and an
  outside review of 2026-11-18 found its gravest faults there. *A hand on the
  proposal's branch:* chosen for this release by the operator.

The operator decided these points:

- **After a dissent the factory waits for its owner's answer,** on
  2026-11-17. The other course was to speak and go to work at once. The
  reason: a dissent the work has already overtaken is not a push-back, and a
  better timing cannot be offered for work already done.
- **The factory dissents first,** on 2026-11-17. The operator's reason: the
  obligation to dissent holds for every agent in WeForge, the factory toward
  the owners it works for included. What the factory offers instead must be
  genuinely better; the operator's words are "it has to be better".
- **A request with an objective problem is not made,** on 2026-11-17. The
  operator chose it among three courses, on the liaison's recommendation, and
  gave no reason beyond the choice.
- **No reminder of a waiting proposal in the first release,** on 2026-11-17.
  The other course was a reminder every 72 hours. The reason: the card and
  the briefing are where an owner looks at their city, and every waiting
  proposal is on both; a merge is the ordinary end of every part, and an
  owner who left the merge line off chose to merge by hand. A reminder can be
  offered later as a setting, off until its owner turns it on.
- **Only the owner starts a round,** on 2026-11-17. The other course was
  anyone with write access to the repository. The operator chose the
  liaison's recommendation and gave no reason beyond the choice. The
  liaison's reason: every round is paid from the owner's subscription, and
  the narrow rule is the cautious default, easy to widen later.
- **The record of what an owner wrote is a set of the entries the factory has
  taken notice of,** on 2026-11-17. The other course skipped a mail when the
  newest entry on the proposal was the factory's. The reason: that course can
  lose an owner's entry, as when the owner writes while a round runs and the
  round records its review before the patrol reads.
- **In this release a round is a hand's work, and the convoy round follows
  once a trial has measured it,** on 2026-11-18. The reasons: it keeps
  answering the owner in the first release, takes the unmeasured convoy
  machinery off the release's path, lets a hand see what happened and lets
  the owner talk with it, and the operator's own city merges for itself, so
  only the tests and a drill prove this path.
- **The factory release is Radicle-only,** on 2026-11-20, and GitHub support
  moves to the next release, `owner-merge`'s GitHub half among it. The
  reasons: WeForge loses none of its identity by shipping on Radicle alone;
  the Radicle path works end to end, and the city proves it every day; the
  GitHub side is new machinery; and before the factory ships GitHub with
  confidence, it has to ship on GitHub every day itself.

## Decision

**Where its owner merges, a build ends in success at its reviewed proposal,
and the work waits.** A build reaches that end only through the gates the
factory's own merge needs: the project's checks on the final tree, the
build's review, recorded on the proposal, and the forge's checks passing or
absent. The owner is therefore asked to merge only what the factory would
have merged itself. The refusal `operator-merge` is then the build's end and
not a park. The work waits under a record on the bead it belongs to, a part
or a plan's phase bead, which holds no session, no claimed step and no rig,
and has no time limit. The bead is not `blocked`, and the wait is no phase of
its own: a feature keeps the three phases of
[ADR 0030](0030-a-feature-has-three-phases-and-ends-at-the-merge-and-a-deploy-is-its-own-work.md).
A hand's proposal, and a branch the Mayor proposes, wait the same way. The
card shows every waiting proposal, with how long it has waited, and the owner
is sent no reminder.

**The forge is the record of the owner's verdict.** A proposal is merged when
its forge records it merged, and nothing else is asked: not its head, not its
checks, not how it was merged. A merge the forge records is never refused,
re-opened or left unclosed because of how it was made. Beside the merge the
factory records what it tested: the heads it put on the proposal, the head
that merged, whether the merged tree is the tested tree, and the forge's
checks. A merge is *as tested*, or the record says why not: someone pushed to
the proposal, or the default branch had moved. The difference is information
for the owner and gates nothing.

On GitHub a merge commit, a rebase and a squash all read merged. On Radicle a
patch is merged when Radicle records it so, when the default branch takes a
revision of it; a rebase or a squash pushed to the default branch alone is not
recorded, and the owner records it by pushing it to the patch as a revision.
An owner on Radicle can merge only where one of their own devices' DIDs is
among the repository's delegates and their DIDs alone meet its threshold. The
factory's node stays a delegate, since it publishes to the repository, and
never moves the default branch where its owner merges. A repository that does
not meet the requirement, or whose copy of the default branch on the factory's
node has diverged from the canonical one, is reported, never waited on
silently.

**The step that confirms an owner's merge is the patrol.** An order of the
wake, the city's periodic checks, reads each waiting proposal from its forge,
through the forge contract. At a merge it runs the close, with no session and
no hand. A proposal closed
unmerged is reported to the Mayor once as declined, and nothing is removed:
what the owner wants next, the feature dropped, done another way or left for
later, is theirs to say. Each episode is mailed to the Mayor once, and no mail
carries what the owner wrote. City mail is public and the source repository
may be private. The Mayor reads the owner's wording on the proposal itself,
under that repository's access controls. WeForge Method's
[ADR 0024](https://weforge.build/rad:z2LuffJQq988nTwt4xePkdaD8kpYE/tree/docs/adr/0024-work-that-stops-wakes-the-mayor-by-gas-city-s-events-where-it-fires-them-and-a-sweep-where-it-does-not.md)
records the same boundary for incident mail.

**The factory answers its owner on the proposal, under its own identity.**
Each forge records who wrote an entry, and the factory and its owner sign as
themselves, as
[ADR 0033](0033-the-factory-signs-as-itself-on-every-forge-and-on-github-it-is-an-app-its-owner-registers-and-installs.md)
decides, so the authors tell the factory's words from its owner's, and no
mark is written or read. This record amends no mark of an earlier record,
since no comment carries one; a review keeps the record of
[ADR 0023](0023-a-review-is-recorded-through-the-forge-contract-and-names-itself-as-the-factory-s-own.md)
as ADR 0033 words it. The owner's identities on each forge are named in
the factory's settings. What the owner, or anyone else who could merge,
writes is read and answered; what anyone else writes wakes no one; and only
the owner's word, written from an identity named as theirs or given in their
city, starts further work.
The Mayor reads and answers.

The Mayor weighs a request before it acts:

- **Dissent first.** Where the Mayor has grounds, it says in one comment what
  the factory would do instead and why, and offers only what is genuinely
  better; a preference is not grounds. Dissent is a duty to speak and not a
  veto, so the owner decides. After a dissent the factory waits for its
  owner's answer, and what the owner wrote is held whole: none of it is
  started until they reply.
- **A request with no objective problem is made,** with one comment that says
  what the factory will do.
- **A request with an objective problem is not made.** A problem is objective
  when the factory can show it, so that the owner can check it without
  trusting the factory's judgement. There are three kinds: the change breaks
  the project's checks, shown by the command and its failing output; it has a
  defect the review rejects and its repair could not clear, shown by the
  finding, its place and how it is reached; or it contradicts a constraint
  its owner has stated, shown by the text and where it is written. Anything
  else is at most grounds for dissent. A stated constraint is its owner's to
  change where it is written, and a request that also amends that text is no
  contradiction.

**A round** is one piece of further work on a waiting proposal that its owner
asked for. In this release a hand works it, from the proposal's present head,
adding commits and rewriting none, so that an owner's commits stay beneath
the factory's. Nothing reaches the proposal before it has passed the
project's review practice and its checks on the final tree. The factory
replaces no commit it did not make. The round by the part's convoy follows
once a trial has measured it.

The record decides for both forges. The factory release carries every part of
it that names no forge and the Radicle reading of each verb; the next release
carries the GitHub reading.

## Consequences

A build in a city whose owner merges ends in success, and its rig is free. An
owner's merge, of any shape the forge records, closes the part and removes
what the build left with no hand, and a merge that is not of the tested tree
is accepted and recorded as such. A waiting proposal is on the card and in
every briefing.

[ADR 0020](0020-a-project-names-its-forge-and-the-factory-reaches-it-through-the-forge-contract.md)'s
forge contract has thirteen verbs. `comments` returns what has been written on
a proposal, each entry marked as the factory's, as its owner's and as by
someone who could merge, and `comment` writes one comment under the factory's
identity. Each adapter implements both, as it implements the rest.

[ADR 0031](0031-a-released-factory-s-defaults-are-cautious-and-its-owner-sets-its-autonomy-in-the-city-s-settings-file.md)'s
consequence that a build which stops at its proposal is resumed or finished
by hand ends with this feature: the wait is a state of the work, and its end
is the patrol's.

[ADR 0032](0032-nothing-is-left-behind-when-work-merges.md)'s close proves,
at an owner's merge, that a commit is merged when the merged head is that
commit or descends from it, or the default branch holds it. Where an owner
replaced the proposal's history, so that the merge holds none of the
factory's heads, the close keeps the factory's newest head by a ref in the
rig's repository, `refs/weforge/replaced/<part>`, pushed nowhere, until a
decision to give the commits up is recorded on the part. The close removes
nothing a session or an open task works in, and where a round's work is not
in the merge it records the merge and leaves the part open for the Mayor to
settle that work.

The pack records in its own series how a build ends at its proposal and the
record a wait keeps. The factory's README tells an owner what to expect: that
the factory stops at a reviewed proposal; that merging it in any way the forge
records finishes the part and closing it declines it; that writing on it asks
the factory something, which the factory answers there under its own name;
that the factory says when it disagrees and makes no change it can show to be
broken; and, on Radicle, what a merge needs of the repository's delegates.

The costs taken:

- A wait has no limit, and a feature of several parts pauses at each part's
  merge for as long as its owner takes.
- On Radicle, a rebase or a squash pushed to the default branch without a
  revision of the patch is not seen until the owner pushes it to the patch.
  Nothing on Radicle notifies the owner of a waiting proposal; the card and
  the briefing are where they find it.
- A round's gates are a hand's, held by instruction, where a build's are held
  by programs, until the convoy round is built.
- A light install on Radicle, ADR 0019's front door, whose factory signs
  with its owner's key until the change that builds the install gives it a
  key of its own, reads its proposals' state but not its owner's word.

WeForge's own city sets the merge line, so this path does not run there. The
trial of the feature's plan found a hazard on the merge line's own path
(weforge-method's `docs/superpowers/builds/owner-merge-plan/trial.md`, fact
15): on Radicle, where the factory's node merges and an owner who is a
delegate also merges on their own line, the delegates' copies of the default
branch diverge and the canonical branch stops moving, after which the factory
cannot confirm a merge. That finding is the merge line's, filed in
weforge-method's scope, and with the factory release Radicle-only it lies on
the release's own path.
