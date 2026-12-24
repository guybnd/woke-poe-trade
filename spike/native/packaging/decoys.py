#!/usr/bin/env python3
"""Shows that the test app leaves a player's real files alone, in Wine on Linux.

  decoys.py put <wine prefix>                 decoy files where the real ones are on a player's PC
  decoys.py put <wine prefix> named           the same, and the made-up settings name all of them: filter folders, logs, game settings, Path of Building
  strace -f -qq -e trace=%file,getdents64 -o <log> wine ...   what is tried out; no wineserver may run before it
  decoys.py look <wine prefix> <log> [text]   each text has to be in an opened path: that part ran; ends with 1 when one was opened, asked about or changed

Every call of every process that names a decoy or its folder counts, also one
that only asks whether it is there.
"""
import hashlib, json, os, re, sys
from pathlib import Path

LOGIN = "DECOY-LOGIN"
def decoys(prefix):
    c = Path(prefix) / "drive_c"
    user = c / "users" / os.environ.get("USER", "guy")
    here = Path(__file__).resolve().parent
    config = json.loads((here / "../crates/made-up/pc/config.json").read_text())
    config["commands"].append({"text": "/decoy", "hotkey": None, "send": True})
    config = json.dumps(config)
    app = {"apt-data/config.json": config, "apt-data/woke-app.json": '{"game":"poe2"}', "woke-docs/loot-filter/history.json": "{}", "login.bin": LOGIN, "web/EBWebView/Default/Cookies": LOGIN, "loot/poe1/settings.json": "{}", "loot/poe2/settings.json": "{}"}
    games = user / "Documents" / "My Games"
    return {
        user / "AppData/Roaming/woke-poe-trade": app, user / "AppData/Local/woke-native-spike": app, c / "GitHub/woke/native-data": app, c / "GitHub/woke/native-data-2": app,
        user / "AppData/Local/Programs/woke-poe-trade": {"Woke PoE Trade.exe": "DECOY"},
        games / "Path of Exile": {"production_Config.ini": "[ACTION_KEYS]\nx=65\n", "my.filter": "Show # DECOY\n"},
        games / "Path of Exile 2": {"poe2_production_Config.ini": "[ACTION_KEYS]\nx=65\n", "my.filter": "Show # DECOY\n"},
        user / "Documents/Path of Building": {"Settings.xml": "<PathOfBuilding/>", "Builds/mine.xml": "<PathOfBuilding/>"},
        user / "Documents/Path of Building (PoE2)": {"Settings.xml": "<PathOfBuilding2/>", "Builds/mine.xml": "<PathOfBuilding2/>"},
        c / "Program Files (x86)/Grinding Gear Games/Path of Exile": {"logs/Client.txt": "2026/01/01 00:00:00 1 a [INFO Client 1] : DECOY\n"},
        c / "Program Files (x86)/Grinding Gear Games/Path of Exile 2": {"logs/Client.txt": "2026/01/01 00:00:00 1 a [INFO Client 1] : DECOY\n"},
    }
def state(d):
    return {str(p.relative_to(d)): (p.lstat().st_mtime_ns, p.lstat().st_ino, hashlib.sha256(p.read_bytes()).hexdigest() if p.is_file() else "") for p in sorted(d.rglob("*"))} if d.is_dir() else None

what, prefix = sys.argv[1], sys.argv[2]
kept = Path(prefix) / "decoys.json"
if what == "put":
    docs = Path(prefix) / "drive_c/users" / os.environ.get("USER", "guy") / "Documents"
    assert docs.parent.is_dir(), f"{docs.parent} isn't this Wine's user"
    # Wine leads it to the real one of whoever runs this.
    if docs.is_symlink(): docs.unlink()
    all_ = {}
    for d, files in decoys(prefix).items():
        for name, text in files.items():
            f = d / name
            assert not f.exists(), f"{f} is there already"
            f.parent.mkdir(parents=True, exist_ok=True)
            f.write_text(text)
        all_[str(d)] = state(d)
    kept.write_text(json.dumps(all_))
    if sys.argv[3:] == ["named"]:
        # The app leaves settings that are there already.
        win = lambda p: "C:\\" + str(p.relative_to(Path(prefix) / "drive_c")).replace("/", "\\")
        one, two = docs / "My Games/Path of Exile", docs / "My Games/Path of Exile 2"
        logs = [Path(prefix) / f"drive_c/Program Files (x86)/Grinding Gear Games/{g}/logs/Client.txt" for g in ("Path of Exile", "Path of Exile 2")]
        c = json.loads((Path(__file__).resolve().parent / "../crates/made-up/pc/config.json").read_text())
        c["clientLog"], c["gameConfig"] = win(logs[0]), win(one / "production_Config.ini")
        c["woke"].setdefault("poe2", {}).update(clientLog=win(logs[1]), gameConfig=win(two / "poe2_production_Config.ini"))
        w = next(w for w in c["widgets"] if w["wmType"] == "woke-loot-filter")
        w["folder"], w["byGame"]["poe1"]["folder"] = win(two), win(one)
        assert w["fieldsGame"] == "poe2"
        c["widgets"].append({"wmId": 990, "wmType": "woke-pob-builds", "wmTitle": "", "wmWants": "hide", "wmZorder": None, "wmFlags": [], "buildsDir": win(docs / "Path of Building/Builds"), "activeBuild": "mine.xml"})
        at = Path(prefix) / "drive_c/users" / os.environ.get("USER", "guy") / "AppData/Local/woke-native-test-pc/AppData/Roaming/woke-poe-trade/apt-data/config.json"
        at.parent.mkdir(parents=True)
        at.write_text(json.dumps(c))
        print("the made-up settings name the real folders")
    print(sum(len(s) for s in all_.values()), "decoys in", len(all_), "folders")
else:
    before, bad = json.loads(kept.read_text()), 0
    for d, was in before.items():
        if json.loads(json.dumps(state(Path(d)))) != was: bad += 1; print("CHANGED", d)
    names = [re.compile(re.escape(str(Path(d).relative_to(Path(prefix) / "drive_c"))) + r'(?=[/"\\]|$)', re.I) for d in before]
    seen, lines = {}, 0
    for line in open(sys.argv[3], errors="replace"):
        lines += 1
        flat = line.replace("\\\\", "/")
        for n in names:
            if n.search(flat): seen.setdefault(re.sub(r"^\d+\s+", "", flat).strip()[:230], 0); seen[re.sub(r"^\d+\s+", "", flat).strip()[:230]] += 1; break
    for s, n in list(seen.items())[:40]: print(f"TOUCHED {n}x {s}")
    # A run that never got far enough proves nothing.
    ran = {n: sum(1 for l in open(sys.argv[3], errors="replace") if n in l and "open" in l) for n in ["Programs/woke-native-test/", *sys.argv[4:]]}
    for n, k in ran.items():
        print(f"{k} opened: {n}")
        if not k: bad += 1; print("NOT RUN: nothing of it was opened")
    print(f"{lines} calls looked at; {sum(seen.values())} touched a decoy; {bad} folders changed")
    if lines < 1000: print("That is too few: was it traced at all?"); bad += 1
    sys.exit(1 if bad or seen else 0)
