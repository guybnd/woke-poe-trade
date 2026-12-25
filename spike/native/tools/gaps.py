"""What is left and what Windows proved, by name, from GAPS.md: python3 tools/gaps.py [commit of an earlier GAPS.md].
With --areas also the counts by area."""
import subprocess
import sys
from collections import Counter
from pathlib import Path

STATES = ["done", "written, not connected", "being built", "missing", "unclear"]
AREAS = ["price check", "price check extras", "settings", "sign-in", "screen reads", "loot filter", "auto strictness", "other windows", "stash and character",
         "game log and sessions", "Trades and Net worth", "toolbar during play", "actions in the game", "new league items", "installer and updates", "everything else"]

LISTS = ["being written", "waiting to merge", "switched off", "missing", "needs a try on Windows"]

def read(text):
    lines = text.splitlines()
    start = next(i for i, l in enumerate(lines) if l.startswith(("| Name |", "| Feature |")))
    names = [c.strip() for c in lines[start].strip("|").split("|")]
    return [dict(zip(names, (c.strip() for c in l[1:-1].split("|")), strict=True)) for l in lines[start + 2:] if l.startswith("|")]

here = Path(__file__).parent.parent
rows = read((here / "GAPS.md").read_text())
assert len(rows) == 174, len(rows)
assert all(r["State"] in STATES and r["Area"] in AREAS and (r["List"] in LISTS) == (r["State"] != "done") for r in rows)
assert len({r["Name"] for r in rows}) == len(rows)

def line(some):
    n = Counter(r["State"] for r in some)
    # A row is only marked "being built" when a branch holds code for it; the merge branch as owner means it is in already.
    own = sum(r["State"] == "being built" and r["Who has it"].startswith(("native-", "claude/")) for r in some)
    return " / ".join(str(n[s]) for s in STATES) + f" = {len(some)} [{own}]"

def game(r): return " (PoE 1)" if r["PoE 2"] == "-" else " (PoE 2)" if r["PoE 1"] == "-" else ""
def how(r): return next((k for k in ("yes", "told", "partly", "fails") if r["Proven on Windows"].startswith(k)), "no" if r["State"] == "done" else "not built")
done = [r for r in rows if r["State"] == "done"]
print(f"{len(done)} of {len(rows)} done. Proven on Windows: {sum(how(r) == 'yes' for r in rows)} by result files, {sum(how(r) == 'told' for r in rows)} more as reported, partly {sum(how(r) == 'partly' for r in rows)}, not tried {sum(how(r) == 'no' for r in rows)}, not built {sum(how(r) == 'not built' for r in rows)}, fails {sum(how(r) == 'fails' for r in rows)}")
for name in LISTS:
    some = [r for r in rows if r["List"] == name]
    print(f"\n## {name} ({len(some)})")
    for r in some: print(f"- {r['Name']}{game(r)}: {r['Left']}. {r['Owner']}")
print("\n# On Windows")
for k, title in [("yes", "proven, by result files"), ("told", "proven as reported, no file yet"), ("partly", "partly"), ("fails", "fails"), ("no", "not tried"), ("not built", "not built")]:
    print(f"## {title}: " + ", ".join(r["Name"] + game(r) + ("" if r["State"] == "done" else "*") for r in rows if how(r) == k))
print("* not done yet")

old = next((a for a in sys.argv[1:] if not a.startswith("--")), None)
if old:
    before = {}
    for r in read(subprocess.run(["git", "show", f"{old}:./GAPS.md"], cwd=here, capture_output=True, text=True, check=True).stdout): before[r.get("Name") or r["Feature"]] = r
    print(f"\n# Since {old}")
    for r in rows:
        b = before.get(r["Name"]) or before.get(r["Feature"])
        if not b: print(f"new: {r['Name']}"); continue
        was, now = b.get("List") or b["State"], r["List"]
        if was != now: print(f"{r['Name']}: {was} -> {now}")
        if how(b) != how(r): print(f"{r['Name']}: on Windows {how(b)} -> {how(r)}. {r['Proven on Windows']}")
if "--areas" not in sys.argv: sys.exit()

print(" / ".join(STATES), "[being built, with code on its own branch]")
print("all:", line(rows))
for a in AREAS: print(f"{a}:", line([r for r in rows if r["Area"] == a]))
proven = lambda a, how: sum(r["State"] == "done" and r["Area"] in a and r["Proven on Windows"].startswith(how) for r in rows)
for name, a in [("all", AREAS)] + [(a, [a]) for a in AREAS]: print(f"done and proven on Windows, {name}: {proven(a, 'yes')}, partly {proven(a, 'partly')}, fails {proven(a, 'fails')}")
