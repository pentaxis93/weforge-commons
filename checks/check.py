#!/usr/bin/env python3
"""Check the repository: the decision records, documentation links, the README's tables and the tests."""
from datetime import date
from pathlib import Path
import io
import re
import subprocess
import unittest

ROOT = Path(__file__).resolve().parents[1]
LINK = re.compile(r"\[[^]\n]+\]\(([^)\s]+)\)")
FENCE = re.compile(r"^(`{3}|~{3}).*?^\1", re.M | re.S)
CODE = re.compile(r"`[^`\n]*`")
ADR_DIRECTORY = Path("docs/adr")
ADR_NAME = re.compile(r"^(\d{4})-[a-z0-9-]+\.md$")
ADR_TITLE = re.compile(r"^# (\d+)\. \S")
ADR_DATE = re.compile(r"^Date: (\d{4}-\d{2}-\d{2})$", re.M)
ADR_SECTIONS = ["## Status", "## Context", "## Decision", "## Consequences"]
README = Path("README.md")
RID = re.compile(r"rad:z[1-9A-HJ-NP-Za-km-z]+")
# A repository that is not a Radicle repository yet has this in its RID cell.
NONE_YET = "none yet"


def files(*pathspecs):
    """Files git tracks or would track under the pathspecs, skipping what it ignores."""
    listed = subprocess.run(
        ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard",
         "--deduplicate", "--", *pathspecs],
        cwd=ROOT, check=True, stdout=subprocess.PIPE, text=True).stdout
    return sorted(Path(name) for name in listed.split("\0")
                  if name and (ROOT / name).exists())


def documents():
    return files("*.md")


def records():
    """The decision records, oldest first."""
    return files(f"{ADR_DIRECTORY}/") if (ROOT / ADR_DIRECTORY).is_dir() else []


def sections(text, level="## "):
    """Map each heading at the level to the lines under it, up to the next heading at that level."""
    found, current = {}, None
    for line in text.splitlines():
        if line.startswith(level):
            current = line[len(level):].strip()
            found[current] = []
        elif current is not None:
            found[current].append(line)
    return found


def first_word(lines):
    match = re.search(r"[A-Za-z]+", "\n".join(lines))
    return match.group(0) if match else ""


def check_adrs():
    assert (ROOT / ADR_DIRECTORY).is_dir(), f"{ADR_DIRECTORY} is missing"
    adrs = records()
    assert adrs, f"{ADR_DIRECTORY} holds no decision records"
    numbers = []
    for relative in adrs:
        name = ADR_NAME.match(relative.name)
        assert relative.parent == ADR_DIRECTORY and name, \
            f"{relative}: a decision record is named {ADR_DIRECTORY}/NNNN-kebab-title.md"
        number = int(name.group(1))
        numbers.append(number)

        text = (ROOT / relative).read_text()
        lines = text.splitlines()
        title = ADR_TITLE.match(lines[0]) if lines else None
        assert title and int(title.group(1)) == number, \
            f"{relative}: the first line must be '# {number}. Title'"
        headings = [line.rstrip() for line in lines if line.startswith("## ")]
        assert headings == ADR_SECTIONS, \
            f"{relative}: the sections must be {', '.join(ADR_SECTIONS)}, in that order"
        dated = ADR_DATE.search(text)
        assert dated and dated.start() < text.index("\n## Status"), \
            f"{relative}: a 'Date: YYYY-MM-DD' line must come before ## Status"
        try:
            date.fromisoformat(dated.group(1))
        except ValueError:
            raise AssertionError(f"{relative}: {dated.group(1)} is not a date") from None
        assert first_word(sections(text)["Status"]), f"{relative}: the Status section is empty"
    assert numbers == list(range(1, len(numbers) + 1)), \
        f"{ADR_DIRECTORY} must be numbered 0001 upward with no gap or repeat, found " \
        + ", ".join(f"{number:04d}" for number in numbers)
    print(f"Validated {len(adrs)} decision records")


def check_links():
    def links(text):
        return LINK.findall(CODE.sub("code", FENCE.sub("", text)))

    count = 0
    for relative in documents():
        path = ROOT / relative
        for target in links(path.read_text()):
            if "://" in target or target.startswith(("#", "mailto:")):
                continue
            resolved = (path.parent / target.split("#", 1)[0]).resolve()
            assert resolved.exists(), f"{relative}: missing {target}"
            count += 1
    print(f"Validated {count} documentation links")


def tables(readme):
    """Each table in the README, as its section heading, its columns and one dictionary per row."""
    def cells(row):
        return [cell.strip() for cell in row.strip("|").split("|")]

    for heading, lines in readme.items():
        block = []
        for line in lines + [""]:
            if line.startswith("|"):
                block.append(line.strip())
                continue
            if len(block) >= 2 and set(block[1]) <= set("|-: "):
                columns = cells(block[0])
                yield heading, columns, [dict(zip(columns, cells(row))) for row in block[2:]]
            block = []


def check_readme():
    readme = sections((ROOT / README).read_text())

    count = 0
    for heading, columns, rows in tables(readme):
        if "RID" not in columns:
            continue
        for row in rows:
            assert row.get("RID") == NONE_YET or RID.search(row.get("RID", "")), \
                f"{README}: '## {heading}' row {row[columns[0]]!r} carries no rad:z ID"
            count += 1

    decisions = [(columns, rows) for heading, columns, rows in tables(readme)
                 if heading == "Decisions"]
    assert decisions, f"{README}: '## Decisions' has no table with a header separator"
    columns, rows = decisions[0]
    assert columns == ["ADR", "Title", "Status"], \
        f"{README}: the '## Decisions' table has the columns ADR | Title | Status"
    listed = []
    for row in rows:
        targets = LINK.findall(row["ADR"])
        assert len(targets) == 1, f"{README}: Decisions row {row['ADR']!r} must link its record"
        listed.append(Path(targets[0]))
    assert listed == list(reversed(records())), \
        f"{README}: the Decisions table must list every record in {ADR_DIRECTORY}, newest first"
    for row, target in zip(rows, listed):
        status = first_word(sections((ROOT / target).read_text())["Status"])
        assert row.get("Status") == status, \
            f"{README}: the Decisions row for {target.name} says {row.get('Status')!r}, " \
            f"the record says {status!r}"
    print(f"Validated {count} repository rows and {len(listed)} decision rows in {README}")


def check_tests():
    """Run every checks/test_*.py with unittest."""
    suite = unittest.defaultTestLoader.discover(
        str(ROOT / "checks"), pattern="test_*.py", top_level_dir=str(ROOT / "checks"))
    output = io.StringIO()
    result = unittest.TextTestRunner(stream=output, verbosity=1).run(suite)
    assert result.wasSuccessful(), f"the tests failed:\n{output.getvalue()}"
    print(f"Ran {result.testsRun} tests")


def main():
    check_adrs()
    check_links()
    check_readme()
    check_tests()


if __name__ == "__main__":
    main()
