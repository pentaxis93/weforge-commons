# WeForge's planning store

This is WeForge's Beads store, the planning surface for WeForge's work. Every
change in flight is an epic labelled with its slug; beneath it, one part per
repository the change lands in, an epic labelled `member:<repository>`; beneath
each part, one task per task of the change's plan. Epics and parts are
containers; tasks are the work you claim. Your `BEADS_ACTOR` is your session's
name, so the store shows who holds what.

WeForge Method and the repository's `AGENTS.md` govern how you work; this text
gives the store's side of it.

## Finding your work

- Told a slug: `bd list --label <slug> -t epic --no-parent` finds the change's
  epic, whose description is its brief;
  `bd list --label <slug> --label member:<repository>` finds your repository's
  part; `bd ready --parent <part> --exclude-type epic` lists its ready tasks.
  Work as the stage you are in directs.
- Told nothing: `bd ready --exclude-type epic` lists the ready tasks in priority
  order. Propose what you would take and why, and claim once the operator
  agrees.

## The loop

1. Brainstorm, at the priority the operator gives, P2 when no slot is open:
   `bd create "<title>" -t epic -l <slug> -p <N> -d "<brief>"`. Started from an
   issue, add `--external-ref "<repository> issue <full id>"`. Waiting on
   another change: `bd dep add <this epic> <other epic>`.
2. Plan, a part per repository, its description saying in full what the part
   changes there and what completes it:
   `bd create "<title>" -t epic --parent <epic> -l member:<repository> -p <N> -d "<the part's change and what completes it>"`.
   A task per plan task:
   `bd create "<title>" --parent <part> --no-inherit-labels -l <slug> -p <N>`.
   Where order matters: `bd dep add <later> <earlier>`.
3. Execute: `bd ready --parent <part> --exclude-type epic`, or `--parent <epic>`
   when one session works every part. Claim a task as it starts,
   `bd update <id> --claim`; close it as it completes,
   `bd close <id> --reason "<what was done>"`.
4. Work you notice: file it at once. This change's work goes beneath its part
   at the epic's priority,
   `bd create "<title>" --parent <part> --no-inherit-labels -l <slug> --deps discovered-from:<id> -p <N>`;
   other work is `bd create "<title>" --deps discovered-from:<id> -p 3`.
5. Merge: each issue the part's beads name as external references closes as
   solved. The part closes once its patch has merged and the last task beneath
   it is closed, by the ship or by whoever closes that task, since `bd`
   refuses to close a bead with open children:
   `bd list --label <slug> --label member:<repository>` then
   `bd close <part> --reason "Merged as <commit>"`.
6. Last part closed: check the brief's completion condition against the
   evidence, close each issue the epic carries as an external reference that is
   still open as solved, close the epic with the evidence's path in the reason, and
   recommend the next change for the slot.
7. Before the session ends: `bd sync`. Run it also before and after a claim and
   after a close.

## Priority is capacity

The operator works two changes at a time, one per focus slot.

| Priority | Meaning |
| --- | --- |
| P0 | Broken; preempts the slots |
| P1 | In a focus slot; at most two changes |
| P2 | Planned; next when a slot opens |
| P3 | Filed and waiting; give it to a new epic or standalone bead |
| P4 | Parked |

`bd` gives a new bead P2 unless told otherwise, so every create names its
priority. Every bead under an epic carries the epic's priority. When a change
enters a slot, its epic and open beads move together:
`bd update <epic> -p 1` and
`bd list --label <slug> -n 0 --json | jq -r '.[].id' | xargs -n1 bd update -p 1`.
Whether a slot is open is the operator's word.

## Issues and public text

Issues are the door for anyone outside WeForge's sessions. A bead that answers
an issue names it with `--external-ref`; one comment on the issue says it is
taken up under the slug and closes when the work lands. The issue closes when
the work that answers it merges, or at once when the answer is a decision or a
comment.

Public text, in documents, commits, patches and comments, names a change by its
slug, and bead IDs stay in the store.
