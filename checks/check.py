#!/usr/bin/env python3
"""Check the repository: the decision records, documentation links and the README's tables."""
from datetime import date
from pathlib import Path
import re
import subprocess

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
# The README's tables of repositories; each has a RID column.
REPOSITORY_TABLES = ("Members", "Not members", "Dormant", "Retired")
RID = re.compile(r"rad:z[1-9A-HJ-NP-Za-km-z]+")
# vane is listed under Not members because it is not a Radicle repository yet,
# so it alone has no RID; its RID cell reads exactly "none yet".
NO_RID = ("Not members", "vane", "none yet")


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


def table(heading, readme):
    """The README table under the heading, as one dictionary per row keyed by column."""
    assert heading in readme, f"{README} has no '## {heading}' section"
    rows = [line.strip() for line in readme[heading] if line.startswith("|")]
    assert len(rows) >= 2 and set(rows[1]) <= set("|-: "), \
        f"{README}: '## {heading}' has no table with a header separator"

    def cells(row):
        return [cell.strip() for cell in row.strip("|").split("|")]

    columns = cells(rows[0])
    body = [dict(zip(columns, cells(row))) for row in rows[2:]]
    assert body, f"{README}: the '## {heading}' table has no rows"
    return columns, body


def check_readme():
    readme = sections((ROOT / README).read_text())

    count = 0
    for heading in REPOSITORY_TABLES:
        columns, rows = table(heading, readme)
        assert "RID" in columns, f"{README}: the '## {heading}' table has no RID column"
        for row in rows:
            assert (heading, row[columns[0]], row.get("RID")) == NO_RID \
                or RID.search(row.get("RID", "")), \
                f"{README}: '## {heading}' row {row[columns[0]]!r} carries no rad:z ID"
            count += 1

    columns, rows = table("Decisions", readme)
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


def main():
    check_adrs()
    check_links()
    check_readme()


if __name__ == "__main__":
    main()
