# The whole app, tested from start to end

Commit cff2fa30e of native-spike-windows, on the devbox (Linux). What came later
is under "After cff2fa30e". Every page test in the two lists beside this file:
`pages-native.txt` (the page inside the native app's own test program, with its
bridge and its own browser) and `pages-today.txt` (the page in today's app).

## What passed

| What | How | PoE 1 | PoE 2 | Names no game |
| --- | --- | --- | --- | --- |
| Pages in the native app | 1147 page tests | 278 | 395 | the rest |
| The same pages in today's app | 1163 page tests | 288 | 395 | the rest |
| First-time setup and import | 6 page tests against the real setup program | yes | yes | |
| Screen reading (runes, essences, deaths) | 74 tests, with the reading files | yes | yes | |
| Page code | 10756 unit tests | yes | yes | |
| Today's main program | 756 unit tests | yes | yes | |
| Native parts (Rust) | 1050 passed here, 1 failed (below); all 1066 pass on d4a1b9c38 with the alert fix. 6 ignored: they measure or are started by another test | yes | yes | |
| Windows build | the whole workspace type checked for Windows | | | |
| The Windows test script | 103 tests of the script itself, on a made-up app | yes | yes | |
| Our parts of that script | played against the real pages, see below | yes | yes | |

A name with both games in it counts for both, so the columns add up to more than
the tests.

## What failed, and what became of it

| Test | Side | What it was |
| --- | --- | --- |
| native-dock-cards:229, hiding every panel stops the strategy on the atlas tree | native | The test: the app's bridge replaced the ear the test listened with. Mended. |
| toolkit:83, the hide-all hotkey | native | The test looked for a note that the native app draws itself. Mended, passes. |
| welcome:51, opening a tool puts the welcome card away | today | Passed on a second run: the box was full. |
| native-opens-itself:76 (PoE 1) | today | 4 of 12 runs. The item info window's heading had no mark that it is the item under the mouse, and the check that every item name has a tooltip sometimes saw it. Marked now, see below. |
| item_tip::named::tests::where_a_gem_comes_from | Rust | Already mended in the joined build (ed3c4255e). |

There is no test marked as expected to fail.

## What was skipped, why, and what covers it

On the native side:

| Tests | Why | Covered by |
| --- | --- | --- |
| landing-highlights 57, landing-scenes 33, landing-website 10, landing-shots 3 | They draw the website's pictures, only when asked | Nothing to cover |
| native-settings 12, native-first-open 4, native-opens-itself 4, native-scan-results 4 | They play the native app's side by hand | The same tests on today's side, all pass but the one above |
| native-windows-parts 18 | Only when asked: they are slow | Played separately, see below |
| native-setup 6 | Needs the setup program built | Played separately, pass |
| feel-pass 2 (the dimmed backdrop) | The native app draws it | crates/ui look.rs `the_backdrop_is_todays` |
| launch-toast 1 | The app draws "ready" itself | Only the laptop shows it |
| price-check-unid-ring 4, -guess 2, -guess-poe2 2 | The native price check | crates/panel unid.rs and unid_art.rs: `a_sure_answer_goes_first_poe1`, `_poe2`, `only_a_sure_answer_is_a_best_match`, `no_picture_says_nothing` |
| trade-allowance 2 | The native card shows it | crates/panel allowance.rs: `half_used_shows_the_bar`, `a_refusal_locks`, `the_card_says_what_used_it`; crates/background run.rs `the_allowance_goes_on_over_a_new_start` |
| welcome 6 | The native welcome card | crates/dock `first_run_poe1`, `first_run_poe2`, `every_tool_opens_poe1`, `every_tool_opens_poe2` |

On today's side:

| Tests | Why | Covered by |
| --- | --- | --- |
| landing-* 103 | As above | |
| native-beside 7, native-sites 4 | Only the native app has these | The same tests on the native side, pass |
| native-setup 6 | Needs the setup program built | Played separately, pass |
| runeshape-scan 13, runeshape-card 1, essence-scan 1, sessions-deaths 1, and 43 unit tests of screen reading | The reading files weren't in the folder | Played again with them, all pass |
| 16 unit tests | Only on Windows, or need Path of Building or a player's own files | See "Only Windows" |

## Our parts of the Windows script

Played against the real pages in today's app, with the script's own steps and checks:

| Part | PoE 1 | PoE 2 | Spoiled on purpose |
| --- | --- | --- | --- |
| other-tool-windows | 16 checks pass | 16 pass | 3 and 3 fail |
| other-tool-windows/campaign | 18 pass | 18 pass | 4 and 4 fail |
| regex-and-search-tools | 16 pass | 16 pass | 2 and 2 fail |
| save-from-poe-re | 10 pass | 10 pass | 2 and 2 fail |
| path-of-building-files | 8 pass | 8 pass | 2 and 2 fail, then it stops |
| market | 11 pass | 11 pass | 1 and 1 fail, then it stops |
| tool-data | 124 pass | 69 pass | 25 and 14 fail |
| poe-1-tool-windows | 56 pass | not in PoE 2 | 7 fail |
| stacked-decks | 9 pass | not in PoE 2 | 2 fail |
| alert-live-search | 5 pass | 5 pass | 1 and 1 fail |

"Spoiled on purpose" is WOKE_PARTS_BREAK=1: what the part looks for is spoiled, to
show that it can fail. Every part did. Not every single check in a part is spoiled.

## The trade site and the sign-in

- A tool's page is told which addresses are the trade site's and which are not:
  native-sites, both answers, pass.
- The trade site opens in Trade searches, other sites stay in the tools' browser:
  crates/pages/src/signed.rs, crates/signin/tests/pages.rs and pass.rs.
- Signed out it works as before: crates/signin/tests/from_before.rs and service.rs.
- Both games share one login: crates/signin/tests/both_games.rs.
- The real browser with the real site was not touched here.

## Only Windows or the real game can show

- Windows really opening, resting and giving memory back, and drawing over the game.
- The parts `overlay-on-the-game` and `sites-in-tools`: never ran anywhere.
- A key pressed in the real game, and a sound from real speakers.
- The trade site inside Trade searches with a real login (a person does that).
- Files shared with a running Path of Building (`path-of-building-files/open`, a person).
- The app's own "ready" note.

## After cff2fa30e

What was built later was played again where it reaches. The rest was not.

| What came later | What was played again | Result |
| --- | --- | --- |
| The joined build e3cf9f38f, with the alert mend and the two marks above (a971f38f1) | Page tests of the campaign, levelling, item info, dock cards, native windows, first start and PoE 2 tools, on both sides | today 76 pass; native 76 pass, 1 failed: the Run timer, next row |
| | Page code, main program, script tests, all Rust parts, Windows type check | all pass, Rust 1080 |
| native-opens-itself:76, once the heading has its mark | On today's side, both games, 12 times each | 24 of 24 |
| native-dock-cards, once mended | Both sides | passes |
| Run timer: from All tools it showed nothing beside the campaign icon. The first mend let its splits come up by themselves as the campaign began, in the native app | campaign, campaign-run-access and native-dock-cards, on both sides, with the app's own click | passes: from All tools and from the rail, 18 of 18 in today's app; with the app's own click in both games |
| The joined build b52ab5e8a with all of this | Page tests of the campaign, dock cards, toolkit, alerts, trades, stacked decks, native sites, windows beside the game and every tool opened, in the native app | 114 pass, 6 skipped |
| | Page code, script tests, all Rust parts, Windows type check, our script parts | 10771, 236 and 1090 pass, the type check is clean, all 18 parts pass |
| A big card whose session was never saved (PoE 1): it was lost when the prices came before the log was read back | A test with that order, on both sides | failed before, passes |
| Run timer: with the splits shut beside the campaign icon, its strip was gone in hideouts too | campaign-run-access and native-dock-cards, both games | failed before, passes. Native: 57 pass, 6 skipped with campaign, alerts and stacked decks. Today: 77 pass, dock cards too |
| The joined build 43e6086d1 with all of this | Page tests of the campaign, toolkit, trades, stacked decks, native sites, windows beside the game and every tool opened, in the native app; dock cards in today's | native 78 pass, 6 skipped; today 14 pass |
| | Page code, script tests, all Rust parts, Windows type check, our script parts | 10773, 241 and 1114 pass, the type check is clean, all 18 parts pass, and each is caught when spoiled |
| Alerts around a new load of the page | See below | passes on both sides |

### Alerts around a new load of the page

The app loads the tools' page anew when it was closed, crashed, or takes too much
memory, and gives it a new browser at a switch of games. A whisper (both games) and
a big card (PoE 1, the only game with them) written every 100 ms, from 1.5 s before
the page ends to 2 s after (3 s after a crash), have to be heard once each:

- the page loads again;
- it loads again, and once more 0.1 to 1.8 s later;
- it loads again, with a sound that starts 1.2 s late, so it is still waiting to play;
- it comes back in a new browser, with only what the app was told;
- it crashed. The test program can't go on after a real crash, so there the page is
  taken away at once. `testing/e2e/page-crash.mjs` shows apart from that, with a real
  crash, that what the page wrote just before is still there.

| Case | Whisper PoE 1 | Whisper PoE 2 | Big card |
| --- | --- | --- | --- |
| Loads again | 36 of 36 | 36 of 36 | 36 of 36 |
| Loads again, and once more | 36 of 36 | 36 of 36 | 36 of 36 |
| Loads again, sound starts late | 36 of 36 | 36 of 36 | 36 of 36 |
| New browser | 36 of 36 | 36 of 36 | 36 of 36 |
| Crash | 46 of 46 | 46 of 46 | 46 of 46 |

The same on both sides, 570 steps each, on 671b13c54 (the native side on 5f5c684b4, the same app code, but
for its new browser row).

On the code before (fcf5cf9b8) the same steps lose alerts: 8 (PoE 1) and 10 (PoE 2) of 36
whispers and 7 of 36 big cards at a new load, 28 of 46 of each at a crash. None is heard twice there.
The other three cases were not run on that code.

A sound cut off in its first 0.15 s counts as not heard, and is played again.
In a real crash on a very busy PC one can still be heard twice: the page can't note it in time.
