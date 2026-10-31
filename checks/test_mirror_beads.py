"""Tests for scripts/mirror_beads.py, run against throwaway git repositories and a stub bd."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import textwrap
import unittest

SCRIPT = Path(__file__).resolve().parents[1] / "scripts" / "mirror_beads.py"
IDENTITY = {
    "GIT_AUTHOR_NAME": "Fixture", "GIT_AUTHOR_EMAIL": "fixture@example.invalid",
    "GIT_COMMITTER_NAME": "Fixture", "GIT_COMMITTER_EMAIL": "fixture@example.invalid",
}

STUB = textwrap.dedent("""\
    #!{python}
    import os, subprocess, sys, tempfile
    args = sys.argv[1:]
    with open(os.environ["STUB_LOG"], "a") as log:
        log.write(" ".join(args) + "\\n")
    if args[:3] == ["config", "get", "sync.remote"]:
        print("git+file://" + os.environ["STUB_HUB"])
    elif args[:1] == ["sync"]:
        sys.exit(int(os.environ.get("STUB_SYNC_EXIT", "0")))
    elif args[:1] == ["export"]:
        if os.environ.get("STUB_RACE") == "1":
            with tempfile.TemporaryDirectory() as racer:
                run = lambda *a: subprocess.run(["git", *a], cwd=racer, check=True,
                                                capture_output=True)
                run("clone", os.environ["STUB_RAD"], ".")
                run("commit", "--allow-empty", "-m", "Race")
                run("push", "origin", "HEAD:main")
        with open(args[args.index("-o") + 1], "w") as out:
            out.write(os.environ.get("STUB_EXPORT", "{{}}\\n"))
""")


class MirrorBeadsTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        base = Path(self.tmp.name)
        self.hub, self.rad, self.checkout = base / "hub.git", base / "rad.git", base / "checkout"
        self.log = base / "bd.log"
        bin_dir = base / "bin"
        bin_dir.mkdir()
        stub = bin_dir / "bd"
        stub.write_text(STUB.format(python=sys.executable))
        stub.chmod(0o755)
        self.env = {
            **{k: v for k, v in os.environ.items() if not k.startswith(("GIT_", "BEADS_"))},
            **IDENTITY,
            "HOME": str(base), "GIT_CONFIG_GLOBAL": os.devnull, "GIT_CONFIG_NOSYSTEM": "1",
            "PATH": f"{bin_dir}{os.pathsep}{os.environ['PATH']}",
            "STUB_LOG": str(self.log), "STUB_HUB": str(self.hub), "STUB_RAD": str(self.rad),
        }
        self.git("init", "--bare", "-b", "main", str(self.hub))
        self.git("init", "--bare", "-b", "main", str(self.rad))
        seed = base / "seed"
        self.git("init", "-b", "main", str(seed))
        self.git("-C", str(seed), "commit", "--allow-empty", "-m", "Dolt data")
        self.git("-C", str(seed), "push", str(self.hub), "HEAD:refs/dolt/data")
        (seed / ".beads").mkdir()
        (seed / ".beads" / "config.yaml").write_text("prefix: wf\n")
        self.git("-C", str(seed), "add", ".beads")
        self.git("-C", str(seed), "commit", "-m", "Start")
        self.git("-C", str(seed), "push", str(self.rad), "HEAD:main")
        self.git("clone", str(self.rad), str(self.checkout))
        self.git("-C", str(self.checkout), "remote", "rename", "origin", "rad")

    def tearDown(self):
        self.tmp.cleanup()

    def git(self, *args):
        return subprocess.run(["git", *args], env=self.env, check=True, capture_output=True,
                              text=True).stdout.strip()

    def mirror(self, command, **env):
        return subprocess.run([sys.executable, str(SCRIPT), "--root", str(self.checkout), command],
                              env={**self.env, **env}, capture_output=True, text=True)

    def calls(self):
        return self.log.read_text().splitlines() if self.log.exists() else []

    def rad_ref(self, ref):
        found = subprocess.run(["git", "-C", str(self.rad), "rev-parse", "--verify", "-q", ref],
                               env=self.env, capture_output=True, text=True)
        return found.stdout.strip() or None

    def test_sync_mirrors_hub_ref(self):
        result = self.mirror("sync")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIsNotNone(self.rad_ref("refs/dolt/data"))
        self.assertEqual(self.rad_ref("refs/dolt/data"),
                         self.git("-C", str(self.hub), "rev-parse", "refs/dolt/data"))

    def test_sync_reclaims_with_grace(self):
        self.mirror("sync")
        calls = self.calls()
        self.assertIn("reclaim --older-than 16h", calls)
        self.assertLess(calls.index("sync"), calls.index("reclaim --older-than 16h"))

    def test_sync_conflict_halts(self):
        result = self.mirror("sync", STUB_SYNC_EXIT="2")
        self.assertEqual(result.returncode, 2)
        self.assertEqual(self.calls(), ["sync"])
        self.assertFalse(any(call.startswith("reclaim") for call in self.calls()))
        self.assertIsNone(self.rad_ref("refs/dolt/data"))

    def test_sync_transient_goes_on(self):
        result = self.mirror("sync", STUB_SYNC_EXIT="3")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("transient", result.stdout)
        self.assertEqual(self.rad_ref("refs/dolt/data"),
                         self.git("-C", str(self.hub), "rev-parse", "refs/dolt/data"))

    def test_export_commits_changed_export(self):
        before = self.rad_ref("main")
        result = self.mirror("export", STUB_EXPORT='{"id": "x"}\n')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.git("-C", str(self.rad), "rev-parse", "main^"), before)
        self.assertEqual(
            self.git("-C", str(self.rad), "log", "-1", "--format=%an <%ae>|%cn <%ce>|%s", "main"),
            "WeForge beads mirror <git@pentaxis93.dev>|WeForge beads mirror <git@pentaxis93.dev>"
            "|Export the planning store")
        self.assertEqual(
            self.git("-C", str(self.rad), "diff-tree", "--no-commit-id", "--name-only", "-r",
                     "main"),
            ".beads/issues.jsonl")

    def test_export_unchanged_makes_no_commit(self):
        before = self.rad_ref("main")
        self.mirror("export", STUB_EXPORT='{"id": "x"}\n')
        result = self.mirror("export", STUB_EXPORT='{"id": "x"}\n')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.git("-C", str(self.rad), "rev-list", "--count", f"{before}..main"),
                         "1")

    def test_export_skips_off_main(self):
        self.git("-C", str(self.checkout), "switch", "-c", "planning-beads")
        before = self.rad_ref("main")
        result = self.mirror("export", STUB_EXPORT='{"id": "x"}\n')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("not on main", result.stdout)
        self.assertEqual(self.rad_ref("main"), before)

    def test_export_race_leaves_commit_for_next_tick(self):
        before = self.rad_ref("main")
        result = self.mirror("export", STUB_EXPORT='{"id": "x"}\n', STUB_RACE="1")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("main moved", result.stdout)
        racing = self.rad_ref("main")
        self.assertNotEqual(racing, before)
        self.assertEqual(self.git("-C", str(self.rad), "log", "-1", "--format=%s", "main"), "Race")
        again = self.mirror("export", STUB_EXPORT='{"id": "x"}\n')
        self.assertEqual(again.returncode, 0, again.stderr)
        self.assertEqual(self.git("-C", str(self.rad), "rev-parse", "main^"), racing)
        self.assertEqual(self.git("-C", str(self.rad), "log", "-1", "--format=%s", "main"),
                         "Export the planning store")


if __name__ == "__main__":
    unittest.main()
