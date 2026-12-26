**Woke PoE Trade is rebuilt from the ground up**, for PoE 1 and PoE 2. It is the same app with the same tools, made anew, no longer drawn by a built-in browser, and the download is a little over half the size. It comes as a normal update and brings your things along.

### What you need to do

- **Sign in to pathofexile.com once more**, if you use Net worth or anything else that reads your stash. The old sign-in can't be carried over.
- That's all. Your hotkeys, settings, loot filters, Net worth history, sessions, trades, notes, regexes, saved searches, builds list, pinned cards and window places come along, for both games. The filter file your game uses isn't touched until you save a change in the editor.

### If you want the old app back

Settings › Install & updates › **The app before this one: Go back**, or a right-click on the icon by the clock. It changes over once Path of Exile is closed, needs no download for the first 14 days, and you find everything as you left it. If the new app doesn't start on your PC, the old one comes back by itself.

Good to know before you do: what you change or record in the new app stays in the new app. After going back, the old app no longer updates until you press Undo beside "Skipping 1.999.999" on the same page. Come again later, and your settings are taken over anew from the old app.

### Faults of 1.330.47 that are gone

- **What you type stays yours.** With "Record all key presses" on, letters you typed could end up in the log and in Report an issue. Now they only show as "a key", unless they are one of your hotkeys or you hold Ctrl or Alt.
- **The overlay goes away when you leave the game.** It could stay on top of other programs, or bring the game in front of them, after a price check. Hotkeys keep working when Windows leaves the keyboard with the game.
- **Chat lines and replies aren't lost.** Two clicked right after each other both go out, a double click still sends once, and one the game never got says so and stays to do in Trades.
- **A slow trade site no longer hangs the price check.** Try again after 5 seconds, it stops by itself at 10, and it waits no longer than the trade site asks.
- **Unidentified uniques aren't named for you from their picture**, which could be wrong. You get the list of what it can be, with prices, and the likely one first.
- **PoE 1:** Wombgifts are priced and filtered by their level. Full stacks of Chaos, Divine, Exalted, Vaal and Regal Orbs count as 20 in the loot filter.
- **PoE 2:** the items, runes and boss of patch 1.0.1 are known, and piles of Greater and Perfect orbs are judged by their real full stack.

### New

- **Craft:** set any item to Normal, Magic or Rare, uncorrupt it, or add sockets and runes, and see what comes out. PoE 1 also lists what a Vaal Orb can do to it.
- **Sessions** is one tool for your play sessions, every map and your deaths. The bar during a map and the summary after it are still there, and you can turn each off on the spot.
- Each release goes to some players first, then to everybody, so a bad one can be stopped.

### Gone

Say so if you miss one of these.

- **The portable version.** Run the setup instead; your settings are found. Windows 10 or 11, 64-bit, is needed.
- **Small tools:** Map scan (Alt + S, Alt + R; the map check on Alt + M gives the same rating), Drop counter, Stopwatch, Cheat sheets pictures, Delve grid. Your cheat sheet pictures stay in the old app's folder.
- **Price check:** the poeprices.info guess, the Harvest swap button, the Classic table, the summary over bulk offers, the comparison with what your build wears, prices for a unique's 6-link, corrupted and Foil copies, and the extra tables on the quick price card.
- **Loot filter:** building on top of another filter file. The app only makes its own filter now. If yours was built on another file, your Strictness and settings come along and changes to that file's own rules don't: after your first save, check which file is picked in the game's options.
- **Net worth › Runs (PoE 1):** adding lines by hand and Alt + H. Lines you added before stay and still count.
- **Flips:** the outlines on your stash tab and the Sell for tab. Flips is a PoE 1 tool now.
- **Looks:** two are left, one for each game. Your own colours stay.
- **Languages:** the app and the game client in English only.
- Start options `--no-overlay` and `--no-updates`. Updates are switched off in Settings.

### Installing by hand

Run `Woke-PoE-Trade-Setup-….exe`. Windows SmartScreen may warn on first run because the app is not code-signed: click **More info > Run anyway**. The other files are for updates. To check a download: `gh attestation verify <file> -R guybnd/woke-poe-trade`, or compare with `SHA256SUMS.txt`.
