"""Insert a merged pull request into the README 'Recent updates' block."""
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

block = text[i + len(START):j]
entries = [line for line in block.splitlines() if line.startswith("- ")]
if any(f"(#{number}, " in line for line in entries):
    print(f"PR #{number} is already listed.")
    sys.exit(0)

entries.insert(0, f"- {title} (#{number}, `{branch}`)")
entries = entries[:LIMIT]

new_text = text[:i + len(START)] + "\n" + "\n".join(entries) + "\n" + text[j:]
with open(PATH, "w", encoding="utf-8", newline="\n") as f:
    f.write(new_text)
print(f"Added PR #{number}.")
