"""Tests for CONTRIBUTING.md's planning conventions, which .beads/PRIME.md carried until the Gas City pilot."""
from pathlib import Path
import re
import unittest

CONTRIBUTING = Path(__file__).resolve().parents[1] / "CONTRIBUTING.md"


def planning():
    """The section 'How WeForge is planned', its whitespace collapsed."""
    text = CONTRIBUTING.read_text()
    start = text.index("## How WeForge is planned")
    end = text.index("\n## ", start + 1)
    return " ".join(text[start:end].split())


class PlanningTextTests(unittest.TestCase):
    def test_the_planning_section_names_the_moments(self):
        text = planning()
        for phrase in ("bd list --label <slug> -t epic --no-parent", "bd ready",
                       "--exclude-type epic", "--claim", "bd close", "discovered-from",
                       "bd sync", "P0", "P4", "slug"):
            self.assertIn(phrase, text)

    def test_a_session_works_its_own_repository_s_part(self):
        text = planning()
        self.assertIn("bd list --label <slug> --label member:<repository>", text)
        self.assertIn("bd ready --parent <part> --exclude-type epic", text)

    def test_a_bead_that_answers_an_issue_names_it(self):
        self.assertIn("--external-ref", CONTRIBUTING.read_text())

    def test_the_epic_is_written_in_the_city_s_scope(self):
        self.assertIn('gc bd --city ~/cities/weforge create "<title>" -t epic', planning())

    def test_a_part_in_a_rig_carries_the_slug_without_a_parent(self):
        """An edge across scopes gates nothing, and a part in a rig has no parent to inherit the slug from."""
        self.assertIn('bd create "<title>" -t epic -l <slug> -l member:<repository> -p <N> -d "<',
                      planning())

    def test_a_session_outside_a_rig_names_the_city(self):
        self.assertIn("gc bd --city ~/cities/weforge", planning())

    def test_every_create_command_gives_its_priority(self):
        """bd defaults a new bead to P2, which here means planned and next."""
        creates = re.findall(r"`([^`]*\bcreate \"[^`]*)`", planning())
        self.assertTrue(creates)
        for command in creates:
            self.assertRegex(command, r"-p (<N>|\d)", command)

    def test_a_part_carries_its_own_specification(self):
        self.assertRegex(planning(), r"-l member:<repository> -p <N> -d \"<")

    def test_the_priority_move_reaches_every_open_bead(self):
        """bd list stops at 50 rows and -s open,in_progress skips blocked and deferred beads."""
        text = planning()
        self.assertIn("bd list --label <slug> -n 0 --json", text)
        self.assertNotIn("-s open,in_progress", text)

    def test_the_slot_cap_counts_changes_not_parts(self):
        self.assertIn("at most two changes", planning())

    def test_the_change_s_own_discovered_work_goes_beneath_its_part(self):
        self.assertIn("bd create \"<title>\" --parent <part> --no-inherit-labels -l <slug> "
                      "--deps discovered-from:<id> -p <N>", planning())

    def test_a_part_closes_with_its_last_task_after_its_patch_merges(self):
        """bd refuses to close a bead with open children, and a part's last task may be no patch."""
        text = planning()
        self.assertIn("once its patch has merged and the last task beneath it is closed", text)
        self.assertIn("whoever closes that task", text)

    def test_the_epic_s_close_resolves_only_the_open_issues_the_epic_answers(self):
        """A migrated epic carries retired issues that are closed already."""
        self.assertIn("closes the issues the epic itself answers that are still open", planning())


if __name__ == "__main__":
    unittest.main()
