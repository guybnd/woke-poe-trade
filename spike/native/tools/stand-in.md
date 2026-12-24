# Game actions on Windows, with a stand-in window

Never with the real game open: `press.exe` and `stand-in.ps1` stand in for it.
Run from `spike/native` in Git Bash, on a PC nobody is using for the moment.

    source env.sh
    cargo build --release -p woke-app --example press --bin woke-app
    export WOKE_NATIVE_KEPT="$PWD/out/keys" WOKE_USER_DATA="$PWD/out/keys-profile" WOKE_NO_SEARCH=1
    mkdir -p out/keys-items && cp ../../testing/fixtures/items/beast-*.txt out/keys-items/

Both folders are the test's own, so no real settings are read or written.

## 1. By itself

    target/release/examples/press.exe "Woke key test 1" out/keys-items out/keys-shots keys 60000 -- target/release/woke-app.exe --log --offline --title "Woke key test 1"

Every line must start with PASS. Again with `"Woke key test 2"` in both places
(PoE 2) and one text from `testing/fixtures/poe2` in the items folder.
A price check prints `check: copied X ms, built Y ms`: Y minus X is the main
thread's part. Compare it with the same line from the build before 51fe54f2c,
ten checks each, leaving out the first: no more than 1 ms apart.

## 2. By hand

Window A, the game (PoE 2: `Woke key test 2` and a PoE 2 item):

    powershell -ExecutionPolicy Bypass -File tools/stand-in.ps1 -Title "Woke key test 1" -Item ../../testing/fixtures/items/beast-black-morrigan.txt

Window B, the app:

    target/release/woke-app.exe --log --offline --title "Woke key test 1"

Read what the game got in A's console. `held:` at the foot of the stand-in must
say `none` after every step, once your hands are off the keys.

| Do | Look for |
|---|---|
| Restore clipboard on in Settings. Copy `MINE` in Notepad, click the stand-in, press F5 | One `PASTED: /hideout`. Half a second later Ctrl+V in Notepad gives `MINE` |
| The same with a picture copied from Paint | Ctrl+V in Paint gives the picture |
| Restore clipboard off, F5 | Notepad gets `/hideout`: today's app does the same |
| Hold F5 for three seconds | One `PASTED`, not two |
| F5 twice within a quarter of a second | One `PASTED` |
| Click Notepad, press F5 | Nothing in the console, nothing typed in Notepad |
| Shift + Space, open the Regex library, click a saved entry's search button, and at once click Notepad | No `PASTED` and nothing in Notepad |
| The same without clicking Notepad | `IN FRONT`, then Ctrl+F, one `PASTED`, Enter |
| The same with Shift held through the click | `up   ShiftKey` comes before the Ctrl+F; `held: none` after letting go |
| Alt + C over the stand-in (open Craft once first, so its key exists) | One `copied the item`, and Craft opens with it |
| Hold Alt, press D, keep Alt down for two seconds, let go | `held: none`, also after a second try where Alt goes up at once |
| Stand-in started without `-Item`, Alt + C | "No item under the mouse" after half a second; Notepad still has `MINE` with Restore clipboard on |
| Shift + Space, then the rescue key Ctrl + Shift + Alt + Space | The overlay goes, `held: none`, and the next click is a `press` line |
