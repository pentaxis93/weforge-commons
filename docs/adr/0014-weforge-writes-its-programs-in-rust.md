# 14. WeForge writes its programs in Rust

Date: 2026-11-03

## Status

Accepted

Amended 2027-01-02: the operator decided that Rust stays the default, with one
standing exception for Blood, the language Bloodshot is built on. A program
may be written in Blood where a specific tool built on it, such as Bloodshot
for films, makes a better artifact than WeForge would get otherwise. The
ground for the exception is that tool, not that the result is something to
look at. The operator's reason for keeping Rust the default is cost: learning
Blood takes about twice the tokens, a figure from a trial of one small program
written three times in each language. A use inside the exception need not be
raised with the operator first. Any other language, and any other use of
Blood, is still raised with the operator before its code is written.

One edge is not the operator's word. As the liaison and the operator's
planning project read the decision, a program that only helps to make such an
artifact, for instance one that sends or checks a film, stays in Rust.

## Context

WeForge is a Rust shop, and the rule has been applied without being recorded.
Gazette's runtime was rebuilt in Rust and its Python removed, by gazette-works'
design of 2026-09-27, which gave the reason: "Rust gives WeForge one stack
across its repositories", with records and hand-overs as types the compiler
checks, explicit control of processes and signals, and "a single static binary
that runs a cycle without an interpreter or a checkout." weforge-infra's
private-cloud rebuild of 2026-10-19 replaced its Python tooling with Rust,
under the first of its foundations: "Rust, not Python, for every program
WeForge writes." Its radicle-releases design of 2026-11-01 chose to port a
vendored Python script rather than edit it, because "the shop's rule is to
raise any other language before code is written."

The rule lived in those designs alone, and no session that plans a change
elsewhere reads them. On 2026-11-03 an inventory of the new Babbie found
Python written by WeForge in the pilot's own stack and beneath it: the WeForge
pack's bridge, forge adapter and move command; the repository checks of
weforge-commons and weforge-method; the
helpers that set the session actor and merge Codex's settings; the agent
shortcuts; and `python3` and `uv` installed for every user. None of it was
chosen over Rust. weforge-method's first check was a short script in 2026-09;
weforge-commons' check copied it, "no dependencies, the form weforge-method's
`checks/check.py` uses"; the mirror followed the check, and the pack's bridge
is the mirror cut down. Each plan's Tech Stack line repeated the one before.
The gascity-pilot plan specified three Python programs on 2026-11-01, the day
the radicle-releases design rejected one Python script on the same guest.

The same inventory found Python that WeForge runs but did not write:
Gas City's packs validate a build's artifacts and turn a plan's tasks into
beads with Python scripts, and borgbackup, podman-compose and NixOS's own
`nixos-rebuild-ng` are Python programs. A rule about the language WeForge
writes in does not reach those.

A rule that binds every WeForge repository is recorded here, by
[ADR 0001](0001-ecosystem-decisions-live-in-weforge-ecosystem.md), and a
change that touches it cites this record.

## Decision

Rust, not Python, for every program WeForge writes. Prefer established tools,
NixOS modules and libraries where they fit. Write the logic that connects them
to WeForge's needs, choosing the combination with the least total maintenance
burden. Count integration code, error handling, testing and dependency upkeep;
a smaller dependency count alone is no goal.

A program is any code that decides something: a script, a check, a test, a
hook, a helper an activation runs, and an inline one-liner as much as a file.
Not programs: Nix expressions, configuration, and Markdown. Shell is fine for
gluing tools together; logic of its own belongs in Rust. The rule is judged,
not measured: WeForge is a Rust shop, and no check enforces the line.

Any other language is raised with the operator before its code is written.
The design that uses it records the operator's decision, the language and the
reason, and its plan names this record beside its Tech Stack.

Programs WeForge runs but does not write are outside this rule, whatever
their language. Their interpreters come in as their own dependencies, not as
tools installed for everyone.

Python that WeForge has written is not kept by this record. It is ported to
Rust by a change of its own, one per repository or program, filed from the
inventory of 2026-11-03; a change that must alter such a program before its
port is filed raises it with the operator, as for any other language.

## Consequences

A session that writes a plan finds the rule here and in
[CONTRIBUTING.md](../../CONTRIBUTING.md), which names this record where a plan
chooses its Tech Stack.

The Python written so far becomes work: the WeForge pack's bridge, forge and
move command; the checks of weforge-commons and weforge-method; the helpers
and shortcuts in pentaxis93-nix-config; and the Python in the other members.
Each repository's checks become a Rust program, so a repository that has held
only Markdown gains a Cargo manifest for its check.

The new Babbie no longer installs `python3` and `uv` for every user once
nothing of WeForge's needs them. Gas City's packs still need `python3` on the
supervisor's `PATH` for their build checks and the Mayor's task conversion,
and it is provided there as Gas City's dependency until upstream changes.

The WeForge Method plugin, which served sessions started by hand, is retired
with its Python rather than ported: sessions start through the weforge city,
whose WeForge pack carries the Method's skills, as the operator decided on
2026-11-03 in the `rust-shop` design. Nothing then reads
`.weforge/method.toml`, and WeForge Method is no longer a `.weforge/` service.
This amends [ADR 0010](0010-a-service-file-carries-an-enabled-switch.md) in
place, withdrawing its Consequences paragraph that began "WeForge Method's
route reads `enabled` from `.weforge/method.toml`", whose route, member
declarations and migration are overtaken, and
[ADR 0009](0009-a-repository-turns-a-weforge-service-on-in-its-weforge-directory.md),
withdrawing `method.toml` from its list of service files and its sentence
"WeForge Method's `method.toml` already conforms." ADR 0010's switch still
governs Pages, CI and Docket. Each repository removes its `method.toml` in its
part of `rust-shop`.

Rust's toolchain, compile times and the Rust crates WeForge depends on are the
cost taken, against one stack, checked types and binaries that run without an
interpreter or a checkout.
