#!/usr/bin/env python3
"""Mirror the planning store onto Radicle, and publish its export on main.

This is the one bridge from the Beads hub, where every machine's Dolt history meets, to
this repository on Radicle, and the only writer of the store's JSONL export.

    mirror_beads.py [--root PATH] sync     sync the store, reclaim dead leases, mirror refs/dolt/data
    mirror_beads.py [--root PATH] export   commit a changed export to main and push it, never forced
"""
import argparse
import os
from pathlib import Path
import subprocess
import sys

RECLAIM_GRACE = "16h"
EXPORT_PATH = ".beads/issues.jsonl"
REMOTE = "rad"
BRANCH = "main"
AUTHOR = "WeForge beads mirror"
EMAIL = "git@pentaxis93.dev"
SUBJECT = "Export the planning store"
DOLT_REF = "refs/dolt/data"
# bd sync's exit statuses: 0 synced, 3 transient (retry next tick); 1, 2 and 4 need attention.
SYNC_OK, SYNC_TRANSIENT = 0, 3


def run(root, *command, check=True, **kwargs):
    print("+", " ".join(command), flush=True)
    return subprocess.run(command, cwd=root, check=check, **kwargs)


def sync(root: Path) -> int:
    synced = run(root, "bd", "sync", check=False).returncode
    if synced == SYNC_TRANSIENT:
        print("bd sync: transient, retrying next tick", flush=True)
    elif synced != SYNC_OK:
        return synced
    run(root, "bd", "reclaim", "--older-than", RECLAIM_GRACE)
    hub = run(root, "bd", "config", "get", "sync.remote", stdout=subprocess.PIPE,
              text=True).stdout.strip().removeprefix("git+")
    run(root, "git", "fetch", hub, f"+{DOLT_REF}:{DOLT_REF}")
    run(root, "git", "push", REMOTE, f"+{DOLT_REF}:{DOLT_REF}")
    return 0


def export(root: Path) -> int:
    head = run(root, "git", "symbolic-ref", "--short", "HEAD", stdout=subprocess.PIPE,
               text=True).stdout.strip()
    if head != BRANCH:
        print(f"not on {BRANCH}; export skipped", flush=True)
        return 0
    run(root, "git", "fetch", REMOTE)
    run(root, "git", "reset", "--hard", f"{REMOTE}/{BRANCH}")
    run(root, "bd", "export", "-o", EXPORT_PATH)
    changed = run(root, "git", "status", "--porcelain", "--", EXPORT_PATH,
                  stdout=subprocess.PIPE, text=True).stdout.strip()
    if not changed:
        return 0
    identity = {"GIT_AUTHOR_NAME": AUTHOR, "GIT_AUTHOR_EMAIL": EMAIL,
                "GIT_COMMITTER_NAME": AUTHOR, "GIT_COMMITTER_EMAIL": EMAIL}
    run(root, "git", "add", "--", EXPORT_PATH)
    run(root, "git", "-c", f"user.name={AUTHOR}", "-c", f"user.email={EMAIL}", "commit",
        "-m", SUBJECT, "--", EXPORT_PATH, env={**os.environ, **identity})
    if run(root, "git", "push", REMOTE, f"HEAD:refs/heads/{BRANCH}", check=False).returncode:
        print(f"{BRANCH} moved; export left for the next tick", flush=True)
    return 0


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[1],
                        help="the store's checkout (default: the checkout holding this script)")
    parser.add_argument("command", choices=["sync", "export"])
    args = parser.parse_args(argv)
    return {"sync": sync, "export": export}[args.command](args.root)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
