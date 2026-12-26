**Version 2.0.0, made for PoE 1: 3.30 · PoE 2: 1.0**

**Woke PoE Trade is rebuilt from the ground up**, for PoE 1 and PoE 2. It comes as a normal update, brings your things along, and the download is a little over half the size.

### What you need to do

- **Sign in to pathofexile.com once more**, if you use Net worth or anything else that reads your stash. The old sign-in can't be carried over.
- That's all. Your hotkeys, settings, loot filters, Net worth history, sessions, trades, notes, regexes, saved searches, builds list, pinned cards and window places come along, for both games.
- **Your loot filter:** the file your game uses stays as it is until you save your filter or change its Strictness in the new app. Until then it gets no new prices either. A copy of the old file is kept first. From then on the app keeps it up to date with new prices by itself, as before.

### If you want the old app back

Settings › Install & updates › **The app before this one: Go back**, or a right-click on the icon by the clock. It changes over once Path of Exile is closed, and you find the old app as you left it. If the new app doesn't start on your PC, the old one comes back by itself.

- **For 14 days this needs no download and no internet.** After that the old app may have to be downloaded again first (153 MB). Without internet that fails, and the new app stays as it is.
- What you change or record in the new app stays there. After going back, the old app doesn't update until you press Undo beside "Skipping 99.0.0" on the same page.
- **If you come to the new app again,** the old app's settings win: hotkeys, notes, regexes, saved searches, builds list and loot filter settings are as they are in the old app then, and what you had changed in the new one is replaced. It isn't deleted: it is kept in a folder named "before-import-…" with the app's files. What the new app recorded is added to the old app's: trades, sessions, deaths, Net worth history and price history.

### Did you ever turn on "Record all key presses"?

It is off unless you turned it on in Settings › Debug. In 1.330.47 and before it wrote down every key you pressed, in any program, **so passwords and chat messages can be in that log**. The log itself was never saved as a file, but its last lines went into every crash report, and into Report an issue when the log was ticked. If you had it on:

- **Look at the issues you sent on GitHub.** Anybody can read them. If something you typed is in there, delete it, and change any password that was in it.
- **Delete the old crash reports on your PC:** the files in `%APPDATA%\woke-poe-trade\crash-reports`. The new app doesn't take them along and doesn't delete them.

Now what you type only shows as "a key", unless it is one of your hotkeys or you hold Ctrl or Alt.

### Other faults of 1.330.47 that are gone

- **The overlay goes away when you leave the game.** It could stay on top of other programs, or bring the game in front of them, after a price check. Hotkeys keep working when Windows leaves the keyboard with the game.
- **Chat lines and replies aren't lost.** Two clicked right after each other both go out, a double click still sends once, and one the game never got says so and stays to do in Trades.
- **A slow trade site no longer hangs the price check.** Try again after 5 seconds, it stops by itself at 10, and it waits no longer than the trade site asks.
- **Unidentified uniques aren't named for you from their picture**, which could be wrong. You get the list of what it can be, with prices, and the likely one first.
- **PoE 1:** Wombgifts are priced and filtered by their level. Full stacks of Chaos, Divine, Exalted, Vaal and Regal Orbs count as 20 in the loot filter.
- **PoE 2:** the items, runes and boss of patch 1.0.1 are known, and piles of Greater and Perfect orbs are judged by their real full stack.

### New

- **Craft:** set any item to Normal, Magic or Rare, uncorrupt it, or add sockets and runes, and see what comes out. PoE 1 also lists what a Vaal Orb can do to it.
- **Sessions** is one tool for your play sessions, every map and your deaths. The bar during a map and the summary after it are still there, and you can turn each off on the spot.

### Gone

Say so if you miss one of these.

- **Small tools:** Map scan (Alt + S, Alt + R; the map check on Alt + M gives the same rating), Drop counter, Stopwatch, Cheat sheets pictures, Delve grid. Your cheat sheet pictures stay in the old app's folder.
- **Price check:** the poeprices.info guess, the Harvest swap button, the Rows and Classic layouts, the summary over bulk offers, the comparison with what your build wears, the row with prices of a unique's 6-link, corrupted, Foil and Foulborn copies, and the extra tables on the quick price card.
- **Builds:** comparing two builds, and pinning parts of a build.
- **Loot filter:** building on top of another filter file. The app only makes its own filter now. If yours was built on another file, your Strictness and settings come along and changes to that file's own rules don't: after your first save, check which file is picked in the game's options.
- **Net worth › Runs (PoE 1):** adding lines by hand and Alt + H. Lines you added before stay and still count.
- **Flips:** the outlines on your stash tab and the Sell for tab. That was its only tab in PoE 2, so Flips is a PoE 1 tool now.
- **Sessions:** the card when you log off, and the totals of the mods you die to.
- **Looks:** two are left, one for each game. Your own colours stay.
- **Languages (PoE 1):** the app and the game client in English only.

### Not in this version

- **The portable version.** Run the setup instead; your settings are found. Going back from there gives you the installed 1.330.47, not your portable copy. Windows 10 or 11, 64-bit, is needed.
- The start options `--no-overlay` and `--no-updates`. Updates are switched off in Settings.

### Installing by hand

Run `Woke-PoE-Trade-Setup-….exe`. Windows SmartScreen may warn on first run because the app is not code-signed: click **More info > Run anyway**. The other files are for updates. To check a download: `gh attestation verify <file> -R guybnd/woke-poe-trade`, or compare with `SHA256SUMS.txt`.
