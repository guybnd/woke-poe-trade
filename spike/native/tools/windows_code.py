"""Which proofs in GAPS.md are of code that was replaced since. Read by windows_list.py.
A proven or partly proven row names the runs that showed it. Its things below are what draws it or does it: a file under crates/,
or one of the names of crates/app/src/features.rs, the windows and icons the app draws itself. A thing is new to a run when
the build of that run didn't have it, or when more than half of the file was written since. Then the row is partly proven, and says so.
A new run of the part, named in the row, makes it proven again; nothing needs to be taken out here."""
import re
import subprocess
from functools import cache
from pathlib import Path

here = Path(__file__).parent.parent
FEATURES = "crates/app/src/features.rs"
# The build of a run whose folder doesn't name it. Where only the time is known, the last commit joined before it.
# The run of 20261225-174121 is filed under 8b56d9909 but ran the program of f2af9e7f0.
RUNS = {"8b56d9909": "f2af9e7f0", "new-tip-2026-12-25": "43e6086d1", "round-4a-2026-12-25": "5b20f2d1f", "morning-2026-12-25": "5b20f2d1f", "night-2-2026-12-25/round3c-list1": "81ff48c31",
        "night-3-2026-12-25": "81ff48c31", "script-2026-12-25": "c33845f13", "browser-ends": "c14c18fc4", "joined-4e1f87c1d": "43e6086d1"}

CODE = {}
def C(row, things, parts, unless=""):
    """`parts`: those of tools/test that show these things. `unless`: runs the row names that didn't show them."""
    CODE.setdefault(row, []).append((things.split(), parts.split(), set(unless.split())))

# Settings' own pages.
C("Price check settings", "SettingsWindow choices/src/lib.rs", "price-check-settings")
C("Price check switches", "SettingsWindow choices/src/lib.rs", "price-check-switches")
C("Look settings", "SettingsWindow ui/src/look.rs app/src/overlay/looks.rs", "look-settings look-settings/motion")
C("Picking a new hotkey", "SettingsWindow", "picking-a-new-hotkey")
C("Tips and tours", "SettingsWindow ui/src/tips.rs", "tips-and-tours tips-and-tours/map")
C("Filter settings page", "SettingsWindow filter-ui/src/model.rs", "filter-settings-page")
C("First setup", "app/src/overlay/setup.rs", "first-setup")
C("Game choice", "SettingsWindow setup/src/game.rs", "game-choice game-switch")
C("Settings file", "SettingsWindow setup/src/store.rs", "settings-file settings-in-a-hurry")
C("Old settings files", "settings/src/upgrade.rs", "old-settings-files old-settings/older-version old-settings/damaged-or-newer old-settings/other-game-at-once")
C("Taking over your settings", "setup/src/takeover.rs setup/src/filter_again.rs", "taking-over-your-settings")
C("App in a browser tab", "tab/src/lib.rs tab/src/http.rs", "app-in-a-browser-tab")
C("League choice", "app/src/overlay/leagues.rs", "league-choice league-choice/settings")
# The toolbar, and what goes on without a window.
C("Dock cards", "GuideIcon", "dock-cards")
C("Dock cards", "SessionsIcon NetWorthIcon", "dock-cards/hovers", "cf42c45c4")
C("Dock while playing", "dock/src/play/row.rs dock/src/play/view.rs", "dock-while-playing")
C("Pins", "dock/src/play/pins.rs", "pins")
C("Taken key warning", "app/src/overlay/health.rs dock/src/play/tools/toolkit.rs", "taken-key-warning taken-key-warning/goes campaign-wrong-log")
C("What's new", "app/src/overlay/health.rs dock/src/play/tools/whatsnew.rs", "what-s-new")
C("Wickerman icon", "WickermanIcon", "wickerman-icon")
C("Small toolbar bits", "ChallengesIcon dock/src/play/view.rs", "small-toolbar-bits")
C("First-run help", "dock/src/welcome.rs", "first-run-help")
C("All tools search", "dock/src/launcher.rs net/src/prices/search.rs", "all-tools-search")
C("Dock size and theme", "dock/src/menus.rs", "dock-size-and-theme")
C("Cut-off names on the toolbar", "dock/src/launcher.rs", "cut-off-names-on-the-toolbar")
C("Notes over the game", "RegexWindow app/src/overlay/notes.rs", "notes-over-the-game")
C("Work with no tool open", "SessionsWindow", "work-with-no-tool-open")
C("Game log", "SessionsWindow TradesWindow background/src/log/tail.rs", "game-log")
# Keys, and what they open.
C("Tool hotkeys", "app/src/overlay/search.rs LabWindow TimerWindow CraftWindow MapModsWindow NetWorthWindow", "tool-hotkeys")
C("Trade keys", "TradesWindow", "trade-keys")
C("Stash search", "RegexWindow", "regex-window")
C("Stash search", "MapModsWindow", "map-mods-window")
C("Hide all panels", "app/src/overlay/marks.rs", "hide-and-back")
C("Mouse Back", "app/src/overlay/marks.rs app/src/overlay/windows.rs", "mouse-back")
C("Ctrl + W", "app/src/overlay/windows.rs", "ctrl-w")
# Tools' own windows, and what the price check opens in them.
C("Sessions", "SessionsWindow", "sessions sessions-window")
C("Trades", "TradesWindow", "trades-window")
C("Trades", "TradesIcon", "trades", "cf42c45c4")
C("Stacked decks", "DecksWindow DecksIcon", "stacked-decks")
C("Price alerts in Windows", "MarketWindow", "market-alert price-alert")
C("Essence scan", "EssenceWindow EssenceIcon over/src/essence.rs", "essence-scan")
C("Expedition Solver", "SolverWindow SolverIcon over/src/expedition.rs over/src/area.rs", "expedition-solver")
C("Build on the tree", "on-tree/src/feature.rs", "build-on-the-tree")
C("Atlas tree", "atlas/src/drawn.rs on-tree/src/feature.rs", "atlas-tree")
C("Map mods off the screen", "SessionsWindow app/src/sight.rs", "map-mods-off-the-screen")
C("Pop-ups with no tool open", "over/src/area.rs settings/src/report.rs", "pop-ups-with-no-tool-open")
C("Save search", "SearchesWindow panel/src/save_box.rs", "save-search")
C("Craft button", "CraftWindow panel/src/craft.rs", "craft-button")
C("Wiki in Item info", "ItemInfoWindow", "wiki-in-item-info")
C("Uniques by name", "app/src/overlay/search.rs panel/src/by_name.rs", "uniques-by-name/search")
C("Save from poe.re", "RegexWindow", "regex-site")
C("Path of Building files", "BuildsWindow", "path-of-building-files")
C("Your build in the filter", "BuildsWindow", "your-build-in-the-filter")
C("Map and item strips", "MapModsWindow price/src/maps/valdo.rs", "map-and-item-strips/one-set")
C("Scan tooltips", "over/src/essence.rs over/src/expedition.rs over/src/popup.rs", "scan-tooltips")
C("Quick rescans", "screen/src/scan.rs", "quick-rescans")
C("Unidentified uniques", "panel/src/unid_art.rs", "unidentified-uniques")
C("F5 and zoom in tools", "RegexWindow web/src/window.rs", "f5-and-zoom-in-tools")
C("Tools after a crash", "web/src/window.rs", "")
C("Sign-in", "signin/src/lib.rs", "")
C("New league items", "app/src/overlay/new_data.rs", "new-league-items")
C("Chat lines", "app/src/platform.rs", "game-lines")
C("Chat command keys", "app/src/platform.rs", "hotkeys")
C("See through with Alt", "app/src/platform.rs", "alt-see-through")
# Failing ones, so the list says that the failure is of the code before too.
C("Market", "MarketWindow", "market")
C("Regex and search tools", "RegexWindow SearchesWindow BossRunsWindow MapModsWindow JewelWindow", "regex-and-search-tools boss-runs-price-unit jewel-searcher")
C("Filter in Ctrl + Space", "app/src/overlay/search.rs", "filter-in-ctrl-space filter-in-ctrl-space/item-step")
C("Hovered item keys", "ItemInfoWindow CraftWindow", "hovered-item-keys")
C("Hotkeys", "app/src/overlay/search.rs", "hotkeys")
C("Shared trade limit", "NetWorthWindow", "shared-trade-limit")
# The price check, drawn by the app from the start.
for row, files, part in [
        ("Jewel and ring pickers", "picker", ""), ("Cluster jewels", "cluster", ""), ("Mageblood", "legacies", ""), ("Mod tiers", "tier_tip", ""), ("Trade site down", "no_answer", ""), ("24 h prices", "saved_day", ""),
        ("Your listed price", "listed", ""), ("Magic item bases", "magic_menu", ""), ("Unidentified chip", "unid", ""), ("Number tiles", "row", ""), ("Gem tooltips", "row item_tip_named", ""), ("Disenchant verdict", "chips", ""),
        ("Search errors", "listings", ""), ("Filter step on uniques", "related", ""), ("Listing texts", "listing_words bulk_table", ""), ("Filter chip menu", "filter_chip slider", ""), ("poe.ninja card", "ninja related", ""),
        ("Trade allowance", "allowance", ""), ("Tooltips by name", "by_name item_tip_named name_facts", ""), ("Your own Stacked Deck results", "own cards", ""), ("Your prices as a check", "own", ""),
        ("Item menu on every name", "item_menu", ""), ("Prices in on poe.ninja prices", "item_menu", ""), ("Keys in price boxes", "numbers", ""), ("Exchange and Bulk stay", "header listings", ""), ("Travel and whispers", "travel", "")]:
    C(row, " ".join(f"panel/src/{f}.rs" for f in files.split()), part or re.sub(r"[^a-z0-9]+", "-", row.lower()).strip("-"))
C("Nightmare by your numbers", "boss-runs/src/nightmare.rs", "nightmare-by-your-numbers")
C("Private league", "app/src/overlay/leagues.rs", "private-league")
C("League list", "app/src/overlay/leagues.rs", "league-list")
C("Price check window", "app/src/overlay/place.rs", "price-check-window")
C("Price check size", "app/src/overlay/place.rs", "price-check-size")
C("Item check and search", "panel/src/list.rs panel/src/listings.rs core/src/lib.rs", "")
# The loot filter, the same.
C("Filter editor", "filter-ui/src/lib.rs filter-ui/src/window.rs filter-ui/src/rules.rs", "filter-editor")
C("Filter editor keys", "filter-ui/src/nav.rs filter-ui/src/ladder.rs", "filter-editor-keys filter-editor-keys/undo-not-taken")
C("Filter in the game folder", "filter-ui/src/store.rs filter-ui/src/before.rs", "filter-in-the-game-folder")
C("Filter warnings", "filter-ui/src/in_game.rs", "filter-warnings")
C("Filter notices", "filter-ui/src/notes.rs", "filter-notices")
C("Filter price refresh", "net/src/prices/store.rs", "filter-price-refresh")
C("Old price warning", "filter-ui/src/notes.rs", "old-price-warning")
C("Auto strictness", "filter-ui/src/follow.rs", "auto-strictness")
C("Area level", "filter-ui/src/areas.rs", "area-level")
C("Sound packs", "filter-ui/src/sound.rs", "sound-packs")
C("Filter window", "app/src/overlay/loot_window.rs", "filter-window", "8212b2634")
C("Small filter bits", "filter-ui/src/lib.rs", "small-filter-bits")
C("Alt + F card", "filter-ui/src/altf.rs", "alt-f-card")
C("Dock layout", "dock/src/lib.rs app/src/typed.rs", "dock-layout")

def git(*a): return subprocess.run(["git", *a], cwd=here, capture_output=True, text=True, check=True).stdout

@cache
def written(run):
    """Of each file, how many of its lines came after the build of this run. A file that only moved counts as the same."""
    out = {}
    for l in git("diff", "-M", "--numstat", "--relative", run, "--", "crates").splitlines():
        added, _, path = l.split("\t")
        path = re.sub(r"\{(.*?) => (.*?)\}", r"\2", path).replace("//", "/").split(" => ")[-1]
        if added != "-": out[path] = int(added)
    return out
@cache
def drawn(run):
    there = git("ls-tree", "--name-only", run, "--", FEATURES)
    return set(re.findall(r"\b[A-Z][A-Za-z]+(?:Window|Icon)\b", git("show", f"{run}:./{FEATURES}"))) if there else set()
@cache
def when(run): return int(git("show", "-s", "--format=%ct", run))
@cache
def since(thing):
    """The commit that brought it."""
    how = ["-S", thing, "--", FEATURES] if "." not in thing else ["--diff-filter=A", "--", f"crates/{thing}"]
    return (git("log", "--reverse", "--format=%h", *how).split() or ["?"])[0]
def new(thing, run):
    if "." not in thing: return thing not in drawn(run)
    f = here / "crates" / thing
    return written(run).get(f"crates/{thing}", 0) * 2 > len(f.read_text().splitlines())

def runs(text):
    """The builds of the runs a row names, by folder."""
    out = {}
    for d in re.findall(r"results/([A-Za-z0-9_./-]*[A-Za-z0-9])", text):
        run = next((c for k, c in RUNS.items() if d.startswith(k)), None) or (re.search(r"[0-9a-f]{9}", d) or [None])[0]
        assert run, f"no build known for results/{d}: add it to RUNS"
        out[run] = d
    return out

MARK = "Before: "
def plain(text):
    """A row's proof without what this file said of it before."""
    return text.split(MARK, 1)[1] if text.startswith("partly: proven ") and MARK in text else text
def judge(row, text):
    """What of the row was replaced after its proof: (its proof as the table should have it, the parts owed). None: nothing."""
    text = plain(text)
    named = runs(text)
    old = []
    for things, parts, unless in CODE.get(row, []):
        left = [r for r in named if r not in unless]
        if not left: continue
        last = max(left, key=when)
        some = [t for t in things if new(t, last)]
        if some: old.append((some, parts, last))
    if not old: return text, None
    windows = [t for some, _, _ in old for t in some if "." not in t]
    files = [(t, not git("ls-tree", "--name-only", last, "--", f"crates/{t}"), last) for some, _, last in old for t in some if "." in t]
    parts = list(dict.fromkeys(p for _, ps, _ in old for p in ps))
    what = "proven as a web page, native window owed" if windows else "proven with code that was replaced since, new run owed"
    of = ", ".join([f"{t} since {since(t)}" for t in windows] + [f"crates/{t} {'since ' + since(t) if fresh else 'mostly rewritten since ' + run}" for t, fresh, run in files])
    owed = "laptop part " + ", ".join(f"`{p}`" for p in parts) if parts else "no laptop part shows it"
    return f"partly: {what} ({of}; {owed}). {MARK}{text}", parts
