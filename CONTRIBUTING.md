# Contributing to WeForge

WeForge develops in many public repositories on Radicle, its members, which
[README.md](README.md) lists. Anyone may open an issue or send a patch in any of
them, in whatever order they choose, and the repository's delegates accept it.
This page holds the conventions that span the members. A record in
[docs/adr/](docs/adr/) decides each one, and governs where this page differs.

## Filing an issue here

File an issue in the member it concerns. File it here when it asks for a change
to the commons itself, such as a decision, a member, or a convention, when it
spans several members, or when you cannot tell which member it concerns.
Whoever takes an issue of the last kind finds the repository where the fix
lands, records your report there in full, and closes the issue with the
repository's name and the slug of the work.

Use `rad issue open` in a checkout of the repository. The title states the work
or the problem. The body says what is wanted and what completes it, so that
someone who has only the issue can begin.

An open issue is one not yet answered. It closes when the work lands, or at
once when a decision or a comment answers it. When WeForge's own sessions take
an issue, they say so on it and give it the
[slug](docs/adr/0008-a-change-s-slug-names-it-in-every-tool.md) of the work as
a label; you need none to open one.

## Sending a patch

Commit your change in a checkout made with `rad clone`, and send it with
`git push rad HEAD:refs/patches`. Radicle's
[user guide](https://radicle.dev/guides/user#working-with-patches) says how to
update a patch. A member's `AGENTS.md` names the checks a change must pass and,
under `## Branches`, how a change lands there. Work is saved once it is on
`main` of the member's home on Radicle, or in an open patch there that says when
it lands
([ADR 0054](docs/adr/0054-work-is-saved-on-main-of-its-canonical-home-or-in-an-open-proposal-there-and-each-member-s-branches-card-says-how.md)).

Use American English, with the serial comma, in public text, as
[ADR 0037](docs/adr/0037-the-operator-s-public-text-is-in-american-english.md)
decides; each project sets its own register. WeForge writes its programs in
Rust ([ADR 0014](docs/adr/0014-weforge-writes-its-programs-in-rust.md)).

## Continuous integration

No WeForge service runs a repository's checks today. Run them yourself before
you send a patch. A repository that wants them run names its seed as `seed`
under `[hub]` in `.weforge/config.toml`, sets `enabled = true` in
`.weforge/ci.toml`, both on its default branch, and keeps its plan in
`.radicle/ambient.yaml`; the seed's registry must also entitle it.
[ADR 0009](docs/adr/0009-a-repository-turns-a-weforge-service-on-in-its-weforge-directory.md),
[ADR 0010](docs/adr/0010-a-service-file-carries-an-enabled-switch.md), and
[ADR 0021](docs/adr/0021-a-project-s-config-toml-names-its-forge-in-forge-and-its-hub-in-hub.md)
decide the form.

## Where decisions are recorded

A decision that binds more than one WeForge repository is a record here. One
that binds a single repository is a record in its own `docs/adr/`, and one about
WeForge Method is in the Method's series.
[ADR 0006](docs/adr/0006-ecosystem-decisions-are-public-in-weforge-commons.md)
says why. Propose a record, or a change to one, by an issue or a patch here. A
design that departs from a record proposes its replacement first.

A record is a file `NNNN-kebab-title.md` in Michael Nygard's form. Numbers run
in sequence and are never reused: a plan names its record by title, and the
patch takes the next free number when it is written, and again if that number
is taken before it merges. A superseded record stays, marked so, with a link to
the one that replaces it. A record that binds outside contributors names the
public documents that must state its rule, and the work that accepts the record
updates them.

To cite a record of this repository from another, give its number, this
repository's ID, and its path, as in weforge-commons ADR 0003
(`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`,
`docs/adr/0003-one-home-repository-per-change.md`). Where a contributor will
read it, add `rad clone rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY` and the Explorer page
<https://weforge.build/nodes/seed.weforge.build/rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY>.

## Naming a website's repository

A repository that is a website's source is named by the site's domain, such as
`pentaxis93.dev`.
[ADR 0035](docs/adr/0035-a-website-s-repository-is-named-by-its-domain.md) says
how to rename one.

## How WeForge is planned

This is how WeForge's own sessions work, and a contributor needs none of it. The
skill `weforge-method.loop`, the file `skills/loop/SKILL.md` in weforge-method
(`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`), says how a feature runs from its opening
to its merge, who reviews it, and what its slug is. `weforge-method.forge`,
beside it, says how a session works a patch or an issue. The records in
[docs/adr/](docs/adr/) say why.

The planning store is not published
([ADR 0061](docs/adr/0061-the-city-does-not-publish-its-planning-store.md)).
What was planned up to 2 November 2026 can be read in a clone of this
repository, with `git show 557ceeb:.beads/issues.jsonl`.
