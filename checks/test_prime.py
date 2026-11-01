"""Tests for .beads/PRIME.md, the text bd prime prints to every WeForge session at its start."""
from pathlib import Path
import unittest

PRIME = Path(__file__).resolve().parents[1] / ".beads" / "PRIME.md"


class PrimeTextTests(unittest.TestCase):
    def test_the_prime_text_is_short_and_names_the_moments(self):
        text = PRIME.read_text()
        self.assertLess(len(text.encode()), 5000)
        for phrase in ("bd list --label <slug> -t epic --no-parent", "bd ready",
                       "--exclude-type epic", "--claim", "bd close", "discovered-from",
                       "--external-ref", "bd sync", "P0", "P4", "slug"):
            self.assertIn(phrase, text)

    def test_a_session_works_its_own_repository_s_part(self):
        text = PRIME.read_text()
        self.assertIn("bd list --label <slug> --label member:<repository>", text)
        self.assertIn("bd ready --parent <part> --exclude-type epic", text)

    def test_every_create_command_gives_its_priority(self):
        """bd defaults a new bead to P2, which here means planned and next."""
        creates = [line for line in PRIME.read_text().splitlines() if "bd create" in line]
        self.assertTrue(creates)
        for line in creates:
            self.assertRegex(line, r"-p (<N>|\d)", line)

    def test_a_part_carries_its_own_specification(self):
        self.assertRegex(PRIME.read_text(), r"-l member:<repository> -p <N> -d \"<")

    def test_the_priority_move_reaches_every_open_bead(self):
        """bd list stops at 50 rows and -s open,in_progress skips blocked and deferred beads."""
        text = PRIME.read_text()
        self.assertIn("bd list --label <slug> -n 0 --json", text)
        self.assertNotIn("-s open,in_progress", text)

    def test_the_slot_cap_counts_changes_not_parts(self):
        self.assertIn("at most two changes", PRIME.read_text())

    def test_the_change_s_own_discovered_work_goes_beneath_its_part(self):
        self.assertIn("bd create \"<title>\" --parent <part> --no-inherit-labels -l <slug> "
                      "--deps discovered-from:<id> -p <N>", PRIME.read_text())

    def test_a_part_closes_with_its_last_task_after_its_patch_merges(self):
        """bd refuses to close a bead with open children, and a part's last task may be no patch."""
        text = " ".join(PRIME.read_text().split())
        self.assertIn("once its patch has merged and the last task beneath it is closed", text)
        self.assertIn("whoever closes that task", text)

    def test_the_epic_s_close_resolves_only_the_open_issues_the_epic_answers(self):
        """A migrated epic carries retired issues that are closed already."""
        self.assertIn("each issue the epic carries as an external reference that is still open",
                      " ".join(PRIME.read_text().split()))

    def test_the_prime_text_leaves_remotes_and_tools_to_the_method(self):
        text = PRIME.read_text().lower()
        for word in ("remote", "push", "pull", "todowrite"):
            self.assertNotIn(word, text)


if __name__ == "__main__":
    unittest.main()
