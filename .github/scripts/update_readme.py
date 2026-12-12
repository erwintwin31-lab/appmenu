"""Insert a merged pull request into the README 'Recent updates' block.

PENDING_README (optional): path to the README of the open bot branch. Its
entries are kept, so entries that are not on main yet are not lost when the
branch is rebuilt from main.
"""
import os
import re
import sys

PATH = "README.md"
START = "<!-- recent-updates:start -->"
END = "<!-- recent-updates:end -->"
LIMIT = 10

text = open(PATH, encoding="utf-8").read()
i = text.find(START)
j = text.find(END)
if i < 0 or j < 0 or j < i:
    print("::warning::Recent-updates markers not found in README.md; nothing changed.")
    sys.exit(0)

title = " ".join(os.environ["PR_TITLE"].split()).replace("`", "'")[:100]
number = os.environ["PR_NUMBER"]
branch = os.environ["PR_BRANCH"]
if not re.fullmatch(r"[A-Za-z0-9._/\-]+", branch):
    branch = "unknown"


def block_entries(source):
    a = source.find(START)
    b = source.find(END)
    if a < 0 or b < 0 or b < a:
        return []
    return [line for line in source[a + len(START):b].splitlines() if line.startswith("- ")]


def entry_number(line):
    m = re.search(r"\(#(\d+), ", line)
    return m.group(1) if m else line


def sort_key(line):
    n = entry_number(line)
    return int(n) if n.isdigit() else 0


entries = []
pending = os.environ.get("PENDING_README")
sources = [text]
if pending and os.path.exists(pending):
    sources.insert(0, open(pending, encoding="utf-8").read())
seen = set()
for source in sources:
    for line in block_entries(source):
        if entry_number(line) not in seen:
            seen.add(entry_number(line))
            entries.append(line)

if number in seen:
    print(f"PR #{number} is already listed.")
else:
    entries.append(f"- {title} (#{number}, `{branch}`)")
# Newest first. PR numbers grow over time, so the order does not depend on
# which copy of the README an entry came from.
entries = sorted(entries, key=sort_key, reverse=True)[:LIMIT]
if entries == block_entries(text):
    print("README unchanged.")
    sys.exit(0)

new_text = text[:i + len(START)] + "\n" + "\n".join(entries) + "\n" + text[j:]
with open(PATH, "w", encoding="utf-8", newline="\n") as f:
    f.write(new_text)
print(f"README now lists {len(entries)} entries.")
