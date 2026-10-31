# The planning store

This directory holds the tracked configuration of WeForge's planning store, a
[Beads](https://github.com/gastownhall/beads) store in which every change in
flight is an epic and its work is beads.
[ADR 0012](../docs/adr/0012-weforge-s-work-is-planned-in-its-beads.md) records
the decision.

`config.yaml` names the hub through which WeForge's machines sync the store
with `bd sync`, and `metadata.json` names the database. The database itself
is not tracked: its history is published in this repository as the ref
`refs/dolt/data`, and `issues.jsonl`, when present, is an export refreshed
hourly. [CONTRIBUTING.md](../CONTRIBUTING.md#reading-the-planning-store) shows
how to read the store and rebuild it, with `bd` 1.3.2 and Dolt 2.6.2.

`PRIME.md` is the text `bd prime` prints to every session at its start, in
place of Beads' default: what this store holds, the commands for each moment
of a change's loop, and what each priority means.
