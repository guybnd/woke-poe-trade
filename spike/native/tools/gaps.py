"""Counts the table in GAPS.md, by state and by area: python3 tools/gaps.py"""
from collections import Counter
from pathlib import Path

STATES = ["done", "written, not connected", "being built", "missing", "unclear"]
AREAS = ["price check", "price check extras", "settings", "sign-in", "screen reads", "loot filter", "auto strictness", "other windows", "stash and character",
         "game log and sessions", "Trades and Net worth", "toolbar during play", "actions in the game", "new league items", "installer and updates", "everything else"]

lines = (Path(__file__).parent.parent / "GAPS.md").read_text().splitlines()
start = next(i for i, l in enumerate(lines) if l.startswith("| Feature |"))
names = [c.strip() for c in lines[start].strip("|").split("|")]
rows = [dict(zip(names, (c.strip() for c in l[1:-1].split("|")), strict=True)) for l in lines[start + 2:] if l.startswith("|")]
assert len(rows) == 129, len(rows)
assert all(r["State"] in STATES and r["Area"] in AREAS for r in rows)

def line(some):
    n = Counter(r["State"] for r in some)
    # A row is only marked "being built" when a branch holds code for it; the merge branch as owner means it is in already.
    own = sum(r["State"] == "being built" and r["Who has it"].startswith("native-") for r in some)
    return " / ".join(str(n[s]) for s in STATES) + f" = {len(some)} [{own}]"

print(" / ".join(STATES), "[being built, with code on its own branch]")
print("all:", line(rows))
for a in AREAS: print(f"{a}:", line([r for r in rows if r["Area"] == a]))
proven = lambda a, how: sum(r["State"] == "done" and r["Area"] in a and r["Proven on Windows"].startswith(how) for r in rows)
for name, a in [("all", AREAS)] + [(a, [a]) for a in AREAS]: print(f"done and proven on Windows, {name}: {proven(a, 'yes')}, partly {proven(a, 'partly')}, fails {proven(a, 'fails')}")
