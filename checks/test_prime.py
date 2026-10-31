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

    def test_the_prime_text_leaves_remotes_and_tools_to_the_method(self):
        text = PRIME.read_text().lower()
        for word in ("remote", "push", "pull", "todowrite"):
            self.assertNotIn(word, text)


if __name__ == "__main__":
    unittest.main()
