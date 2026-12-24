"""What is left to prove on Windows: writes WINDOWS-LIST.md and windows-list.json from the parts below and the names in GAPS.md.
python3 tools/windows_list.py [--part]   (--part: rows not sorted yet are only listed; without it they stop the script)
A part: P(row, who, games, run, steps, proof, needs, tail, name, leaves). `tail` names a second part of the same row, `name` is the id a check
of tools/test already has; `leaves` is what a pass does not show, so the row still needs its other parts. Ids never change."""
import json
import re
import sys
from pathlib import Path

WHO = {"test": "a", "script": "b", "person": "c", "guy": "d"}
GROUPS = {"a": "needs no Windows test", "b": "can be scripted", "c": "needs a person at the laptop", "d": "needs the real game or Guy's sign-in"}
RUNS, PARTS = {}, []
# These start the app without a title or let it write a filter: only a build that has this commit stops itself before a real folder.
GUARDED, GUARD = {"import", "filter-in-game", "desktop"}, "da4ffb2eb"

def R(run, start): RUNS[run] = start
def slug(t): return re.sub(r"[^a-z0-9]+", "-", t.lower()).strip("-")
def P(row, who, games, run, steps, proof, needs="", tail="", name="", leaves=""):
    PARTS.append(dict(id=name or slug(row) + (f"/{tail}" if tail else ""), row=row, who=who, games={"both": [1, 2], "1": [1], "2": [2]}[games], run=run, steps=steps, proof=proof, needs=needs, leaves=leaves))

exec((Path(__file__).parent / "windows_parts.py").read_text())

part, sys.argv = "--part" in sys.argv, [sys.argv[0], "--areas"]
import contextlib, io
with contextlib.redirect_stdout(io.StringIO()):
    import gaps
for p in PARTS:
    if p["run"] in GUARDED: p["needs"] = f"a build with {GUARD}" + (f"; {p['needs']}" if p["needs"] else "")
left = {r["Name"]: r for r in gaps.rows if gaps.how(r) != "yes"}
names = {p["row"] for p in PARTS}
assert not names - left.keys(), f"proven already, or no such row: {sorted(names - left.keys())}"
assert len({p["id"] for p in PARTS}) == len(PARTS), "an id twice"
assert all(p["run"] in RUNS and p["who"] in WHO for p in PARTS), [p["id"] for p in PARTS if p["run"] not in RUNS]
for p in PARTS:
    r = left[p["row"]]
    of = [g for g, c in ((1, "PoE 1"), (2, "PoE 2")) if r[c] != "-"]
    assert set(p["games"]) <= set(of), p["id"]
missing = [n for n in left if n not in names]
if missing and not part: sys.exit(f"{len(missing)} not in the list: {', '.join(missing)}")

rows = {}
for p in PARTS: rows.setdefault(p["row"], []).append(p)
group = {n: max(WHO[p["who"]] for p in ps) for n, ps in rows.items()}
for n, ps in rows.items():
    played = {g for p in ps for g in p["games"]}
    # Of a partly proven row only what's left is listed, so a game can be done already.
    assert gaps.how(left[n]) == "partly" or played == {g for g, c in ((1, "PoE 1"), (2, "PoE 2")) if left[n][c] != "-"}, f"{n}: a game is left out"
count = {g: sum(v == g for v in group.values()) for g in GROUPS}
here = Path(__file__).parent.parent
(here / "windows-list.json").write_text(json.dumps(dict(runs={r: (f"Only with a build that has {GUARD}. " if r in GUARDED else "") + s for r, s in RUNS.items()}, parts=[p | {"group": group[p["row"]]} for p in PARTS], not_sorted_yet=missing), indent=1, ensure_ascii=False) + "\n")

games = lambda p: "both" if len(p["games"]) == 2 else f"PoE {p['games'][0]}"
out = ["# What is left to prove on Windows", "",
       "Made by `tools/windows_list.py` from `tools/windows_parts.py`; `windows-list.json` is the same for a script. Change the parts, not this file. Every row of GAPS.md that isn't proven on Windows is in one group: the hardest its parts need. Ids never change. A row counts as proven only when all its parts passed in each game they name; \"What it leaves open\" says what a pass doesn't show.", "",
       "| Group | Rows |", "|---|---|"] + [f"| {g}: {t} | {count[g]} |" for g, t in GROUPS.items()] + [f"| not sorted yet | {len(missing)} |"] * bool(missing) + [""]
if missing: out += ["Not sorted yet: " + ", ".join(missing) + ".", ""]
for g, t in GROUPS.items(): out += [f"**{g}** ({count[g]}): " + ", ".join(n for n in rows if group[n] == g) + ".", ""]
cell = lambda t: t.replace("|", "\\|")
for run, start in RUNS.items():
    some = [p for p in PARTS if p["run"] == run]
    if not some: continue
    if run in GUARDED: start = f"**Only with a build that has {GUARD}**: an older one can touch the real user's folders. " + start
    out += [f"## Run `{run}`", "", start, "", "| Id | Row | Group | Games | Who | Steps | What proves it | What it leaves open | Needs first |", "|---|---|---|---|---|---|---|---|---|"]
    out += ["| " + " | ".join(cell(c) for c in (f"`{p['id']}`", p["row"], group[p["row"]], games(p), p["who"], p["steps"] or "none", p["proof"], p["leaves"] or "", p["needs"] or "nothing")) + " |" for p in some] + [""]
(here / "WINDOWS-LIST.md").write_text("\n".join(out).rstrip() + "\n")
print(count, "not sorted yet:", len(missing))
for p in PARTS:
    if p["who"] == "guy": print("guy:", p["row"], "|", games(p), "|", p["steps"], "|", p["proof"])
