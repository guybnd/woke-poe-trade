# Game actions, the dock's places, Alt and Back: the Windows run

Stand-in windows only. Path of Exile has to be closed, and nobody may use the PC
meanwhile. Part 1 is a script: another Claude session can run it and read the
result. Part 2 needs hands.

## Build

In Git Bash, from `spike/native`:

    source env.sh
    cargo build --release -p woke-app --bin woke-app --example acts --example press
    export WOKE_NATIVE_KEPT="$PWD/out/acts" WOKE_TEST_HOME="$PWD/out/acts-user" WOKE_NO_SEARCH=1
    mkdir -p out/acts out/acts-user out/acts-poe1 out/acts-poe2 out/acts-shots
    cp ../../testing/fixtures/items/beast-*.txt out/acts-poe1/
    cp ../../testing/fixtures/poe2/{AnointedAmuletAdvanced,ArmourHighValueRareItem,BowThreeAugments}.txt out/acts-poe2/

The two exported folders keep the player's real settings out of it: the app's own
folder, and a made-up user's. On Windows the paths have to be Windows ones: Git
Bash turns `$PWD` into those by itself. `node tools/test/run.mjs` does all of
part 1 in one command, see `tools/test/README.md`. The script puts
a profile for each game in the first one, with a Client.txt and a settings file made
from fixtures.

## 1. By script

About two minutes a game, PoE 2 a minute more: it starts the app again with the
game's files missing. The app's title ending in 2 makes it PoE 2.

    for n in 1 2; do target/release/examples/acts.exe "Woke acts $n" out/acts-poe$n -- target/release/woke-app.exe --log --offline --title "Woke acts $n" --rig --key "item-check.hotkey=Alt + I" > out/acts-$n.txt 2>&1; echo "game $n: $?"; grep -E "^(FAIL|NOTE|PASS OPEN)" out/acts-$n.txt; done

The player's hotkeys are tried by `node tools/drive/keys.mjs 1` and `2`, which
asks the page where its buttons are. `press.exe ... keys` does the same by fixed
places, only on a 1024x768 screen at 100 %; on any other it says so and stops.

0 and `ALL PASS` at the end of `out/acts-1.txt` and `out/acts-2.txt` is a good
run. Send both files back whole, also when all is well, with `out/toolkit-*.png`:
the Toolkit icon that has to show when PoE 2's files are missing. Read these first:

- `OPEN QUESTION 1a` and `1b`: a click on the dock leaves the keyboard with the
  game, and our window may still come to the front for a text box after it.
- `OPEN QUESTION 2`: with our window hung, clicks still reach the game. Only the
  place under the mouse at that moment stays dead until the mouse has left it.
- `hung-open`, `hung-check`, `hung-alone`, `hung-item`, `hung-play`: with the overlay stuck the clicks and keys are the
  game's. If only the clicks fail, `front.exe` says what takes a hung window's clicks away (its cases E, F
  and G), and `front.exe clipboard` what a copy waits for while the program that copied last hangs.

If 1b fails, the later lines about the box fail with it. The rest still counts.

What it covers: a click on a place, one beside it, typing in a box and Enter;
Alt held alone; F5 once, held and twice; different lines close together, a
double click, and more searches than can go out in time; the clipboard put back, text and
picture; a page's stash search with the game in front and with the overlay open,
Shift held; nothing typed with another program in front; an item key with Alt
held; no item under the mouse; hide all; Back beside everything. On the dock's
places also: hover, pointer, right click, wheel, drags, a place that moves along
or starts taking clicks, a chat line asked for by a click. With nobody in front, after
a click on another program's overlay that refuses the front: F5 and a click on a
place bring the game back and type once, a line with neither is dropped. After each
group: no key stuck, neither for the game nor for Windows.

`--rig` does nothing without `--title`, and is off unless asked for.

## 2. By hand

Window A, then window B (PoE 2: `Woke acts 2` and a PoE 2 item):

    powershell -ExecutionPolicy Bypass -File tools/stand-in.ps1 -Title "Woke acts 1" -Item out/acts-poe1/beast-black-morrigan.txt
    target/release/woke-app.exe --log --offline --title "Woke acts 1"

With your hands off the keys, `game thinks` and `Windows says` at the foot of the
stand-in both have to be `none` once it's back in front. Two exceptions, the same
in today's app: Shift + Space leaves Shift under `game thinks` until its next
press, as the overlay takes the front with the key still down; and Alt + Tab does
that with Alt.

| Do | Look for |
|---|---|
| Shift + Space, open the Regex library, click a saved entry's search button | `IN FRONT`, Ctrl+F, one `PASTED`, Enter |
| The same, and at once click Notepad | No `PASTED`, nothing in Notepad |
| Open Craft once so its key exists, back to the stand-in, Alt + C | One `copied the item`, and Craft opens with that item |
| The first Alt + C after starting the app, with every tool shut | The same: the page wakes for it |
| Alt + C twice within a second | Craft has the item, no second window |
| Pin a price check, hold left Alt | It goes after a quarter of a second, and is back at once on letting go |
| Hold right Alt, or tap Alt | Nothing changes |
| Alt + Tab away and back with it pinned | It's there |
| Give "Hide all panels" F8, open the loot filter, go back, press F8 | "Toolkit panels hidden, press F8 to show" at the top; the pinned check stays; a click on the note is a `press` line |
| Then Shift + Space | The note and the check: no dock, no tools, no filter. The eye brings them back, the filter where it was |
| Back on the mouse over an unpinned price check | It closes, the overlay stays |
| Over a pinned one | `IN FRONT`: the game has the keyboard, the check stays |
| On the dock | Nothing |
| In the game, click an empty part of a dock card, then press a key | The key is in the stand-in |
| Invite on a trade in the dock (both games) | `/invite` pasted once, `IN FRONT` all along |
| In the loot filter after two pages | One page back, the window stays |
| In a page's tool with nothing to go back to | That tool closes |

## Later

Not needed to put the pieces together. The first line of part 1 again with
`ACTS_ALL=1` in front of `target/release/examples/acts.exe`. It adds:

- the dock: a told-only place, a press that starts on a place and ends outside
  and the other way round, the list emptied under the mouse, the mouse leaving
  an open box, another program coming to the front meanwhile, a key held on the
  way in, Alt told of
- the processor at rest with the list unchanged: under 1 % of one core
- the main thread's time from the item's text to the window: about 1 ms
