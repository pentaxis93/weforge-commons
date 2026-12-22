# 42. weforge-commons and gazette-craft take the MIT License, and weforge-infra takes none while it is private

Date: 2026-12-20

## Status

Accepted

Amended 2026-12-22 by [ADR 0048](0048-pentaxis93-city-takes-the-mit-license-and-gazette-works-names-pentaxis93-as-its-copyright-holder.md): pentaxis93-city, the city's repository, takes the MIT License too, and gazette-works names pentaxis93 as its copyright holder.

## Context

Until 2026-12-20, weforge-commons and gazette-craft, both public on Radicle,
carried no license, so a reader could do nothing with their text beyond what
copyright allows without one. Most of WeForge's public repositories already
carried the MIT License: weforge-hub, weforge-method, docket, and
gazette-works. weforge-explorer keeps the licenses of Radicle Explorer, the
upstream it tracks. weforge-infra, which declares WeForge's hosts, is private
on Radicle and carries none.

Both repositories hold working texts. weforge-commons holds its decision
records, its contributing documents, and a small Rust program that checks
them. gazette-craft holds the newsroom's charter, its reader page, its
interview brief, its skills, and its exercises. Agents run these texts, and
people adapt them.

escapewheel.org (`rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6`) chose its licenses on
2026-12-18, in two parts: its content, such as the faces and the entries,
under Creative Commons Attribution 4.0 International (CC BY 4.0), and its
code, the craft's programs included, under MIT, as its own ADR 0039 records. That split was the other form
on hand for these repositories.

## Decision

On 2026-12-20 the operator decided that weforge-commons and gazette-craft
each take the MIT License, with pentaxis93 as the copyright holder, worded as
weforge-method's `LICENSE` is. weforge-infra takes no license while it is
private on Radicle; if it is ever made public, its license comes back to the
operator to decide.

The reason is the operator's. Both repositories hold working texts, which
agents run and people adapt, so a software license fits them, as it fits
weforge-method, which is mostly Markdown too. escapewheel.org's split, MIT
for code and CC BY 4.0 for content, answers creative works, which these
repositories do not hold. One license across the WeForge repositories is the
simplest to explain.

## Consequences

- weforge-commons and gazette-craft each carry the MIT License's text in
  `LICENSE` at the root, and each README's License section names it, where a
  reader looks for a repository's license. weforge-commons' `checks` crate
  declares `license = "MIT"` in its manifest.
- gazette-craft takes the change by its own contribution path, a patch based
  on Gazette's `main`, as its `AGENTS.md` describes.
- A change that makes weforge-infra public asks the operator for its license
  before the repository is published.
- This record decides no other repository's license. The repositories it
  does not name keep what they carry.
