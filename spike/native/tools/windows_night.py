"""The laptop's next run, in order: for each row that isn't proven, the parts that settle it and what a pass makes of it, then one command a group.
python3 tools/windows_night.py            (short text; from windows-list.json, GAPS.md and tools/test/parts, so run windows_list.py first)
A pass makes a row proven when nothing else of it is left: no part unwritten, none for a person or Guy. LEFT says what no part shows."""
import json
import re
from pathlib import Path

here = Path(__file__).parent
said = json.loads((here.parent / "windows-list.json").read_text())
tests = "\n".join(f.read_text() for f in (here / "test/parts").glob("*.mjs"))
written = lambda i: re.search(rf"""['"`]{re.escape(i)}['"`]""", tests)
# Only some of a row's parts are left, or they go by other ids than the row's: these, and nothing else of it.
ONLY = {
    "Reload filter": "filter-in-the-game-folder",
    "League choice": "league-choice/settings", "Dock cards": "dock-cards/hovers", "Overlay on the game": "hung-play", "Sites in tools": "sites-in-two-windows",
    "Filter in Ctrl + Space": "filter-in-ctrl-space", "Other tool windows": "forbidden-pairs", "Regex and search tools": "jewel-searcher timeless-seeds", "PoE 1 tool windows": "poe-1-tool-windows",
    "Tips and tours": "tips-and-tours/map", "Uniques by name": "uniques-by-name/search", "Essence scan": "essence-scan/settings-words", "Net worth": "",
    "Taken key warning": "campaign-wrong-log", "Notes over the game": "small-toolbar-bits/undo-and-arrows", "Look settings": "", "Dock while playing": "", "Expedition Solver": "", "Price alerts in Windows": "", "Travel and whispers": "",
    "Taking over your settings": "", "Path of Building files": "", "Filter warnings": "filter-warnings/older", "Chat lines": "trades", "Tool data": "pop-ups-with-no-tool-open", "Price check window": "price-check-window/circle", "Ready note": "", "App notices": "", "Reminders": "",
}
LEFT = {
    "Look settings": "the text that is cut off, and own colours on the icons, by eye", "Taking over your settings": "a person looks at the picture of the price graph with My checks", "Sites in tools": "the signed-in trade site, Guy's", "Net worth": "a real account, Guy's",
    "Overlay on the game": "the real game, Guy's",
    "Work with no tool open": "sounds, by ear",
    "Ready note": "a start with the game behind another window, not written yet", "App notices": "the notice of a waiting update, in an installed app (try-all.exe)", "Reminders": "Reset overlay key in the menu by the clock, by hand",
}
NOTHING = {"Not needed in native": "nothing to test: it lists what only Electron needed"}
rows, unbuilt = {}, []
for l in (here.parent / "GAPS.md").read_text().split("\n"):
    c = [x.strip() for x in l.split("|")]
    if len(c) > 12 and c[1] not in ("Name", "") and not c[1].startswith("-"):
        if c[5] == "done": rows[c[1]] = c[11]
        else: unbuilt.append(f"- {c[1]}: {c[14]}")
groups = [("Failing", "fails"), ("Not tried", "no"), ("Partly, one run from proven", "partly"), ("Partly, a run is not enough", "partly")]
kind = lambda v: "fails" if v.startswith("fails") else "partly" if v.startswith("partly") else "yes" if v.startswith("yes") else "no"
def look(row):
    parts = [p for p in said["parts"] if p["row"] == row]
    run = ONLY[row].split() if row in ONLY else [p["id"] for p in parts if p["who"] == "script" and written(p["id"])]
    left = [LEFT[row]] if row in LEFT else []
    # What an ONLY row has left is said by LEFT, not by its other parts.
    for p in parts:
        if row in ONLY and p["who"] == "script" or written(p["id"]): continue
        if p["who"] == "script" and p["run"] == "install": left.append("try-all.exe") if "try-all.exe" not in left else None
        elif p["who"] == "script": left.append(f"no part yet: {p['id']}")
        elif p["who"] == "person": left.append(f"a person at the laptop: {p['id']}")
        elif p["who"] == "guy" and row not in LEFT: left.append(f"Guy in the real game: {p['id']}")
        elif p["who"] == "test" and row not in NOTHING: left.append("cargo test, no window")
    return run, left
for title, how in groups:
    out, ids = [], []
    for row in (r for r, v in rows.items() if kind(v) == how):
        run, left = look(row)
        if how == "partly" and (bool(run) and not left) != ("one run" in title): continue
        gone = [i for i in run if not written(i)]
        run = [i for i in run if i not in gone]
        ids += [i for i in run if i not in ids]
        makes = NOTHING.get(row) or ("a pass makes it proven" if run and not left and not gone else f"{'a pass makes it partly; left: ' if run else 'needs '}{'; '.join(left + [f'{i} is on no joined branch' for i in gone])}")
        out.append(f"- {row}: {', '.join(run) + '; ' if run else ''}{makes}")
    print(f"\n{title} ({len(out)})", *out, sep="\n")
    if ids: print(f"node tools/test/run.mjs --only {','.join(ids)}")
print(f"\nNot built, so nothing to run yet ({len(unbuilt)})", *unbuilt, sep="\n")
