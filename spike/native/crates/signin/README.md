# One pathofexile.com login for the app

Trade searches, travel, Net worth, sales and your character use the same login,
in both games. This crate keeps it, opens the window to sign in, forgets it, and
notices when the site has ended it. The rest of the app gets a connection whose
calls carry the login (`Signin::transport`), never the login itself.

## Where it is kept

In the app's own folder as the app resolved it (`paths::kept()`: `WOKE_NATIVE_KEPT`
when it's set, else `woke-native-spike` in the player's local app data):

- `login.bin`: the login, encrypted by Windows for this user.
- `web`: the browser's folder, shared by the sign-in window and the trade site.
- `sign-out-unfinished`: only there while a sign-out isn't finished. The next start finishes it.
- `web-old-<number>`: a browser folder something still held at a sign-out, put aside so that signing in works at once. The next start, sign-in or sign-out deletes it.
- `engine`: Microsoft's loader, no login. Not in `web`: a loaded DLL can't be deleted, and that kept sign-outs from finishing.

A start changes nothing else, and takes up a login made before this crate as it is.

A run with another folder doesn't see the login. To carry it over: with the app
closed, copy `login.bin` and `web` together, for the same Windows user.

## How the app is wired

- `crates/app/src/web.rs`: `login()` is the one `Signin` of the run. Its news goes to `NEWS`.
- `overlay.rs`, `market()`: the price check's client is made on `connection()`.
- `host.rs`, `make_desk`: `Background::signed(...)`, then `login.follow(&background)`. From then on the background hears of every change, and passes it to the pages through its own events, also with no window open. A page at rest or asleep hears it at once (`Mouth::say` wakes it); one still loading asks as it starts. So login news needs no waiting list.
- `main.rs`: `sign-in`, `signed-in`, `sign-out`.
- `web.rs` passes the overlay `Status::note()` when the login has ended, and `Event::Note` when a sign-out couldn't delete everything. `overlay.rs` shows them once no check is up.

Never on this connection: poecdn.com and the build sites (`Sight`, Path of Building).

Don't call `sign_in`, `check` or `sign_out` on a window's thread: they wait. `start` and `follow` don't.

## The site itself inside a tool

pathofexile.com in a tool (Trade searches, a profile in Challenges) is signed in.
It is a window of the `web` browser, put into the tool's frame when a tool shows
the site: `tool.rs`, by the rules in `crates/pages/src/signed.rs`.

- Only `https://www.pathofexile.com` and `https://pathofexile.com` go there. A link to any other site goes to the tools' own browser, which has no login, and a link back returns. Another site is only shown there on the way of a sign-in that began on the site's own login page: until it is back, the tool goes elsewhere, or 10 minutes are over.
- The tool's page can run the three scripts today's tools run there, to the letter, and gets their answers. The app itself runs two more, which touch no more than how far the page is scrolled (`scrolled` and `scroll_to` in `crates/pages/src/windows.rs`). The tool's page never gets the login, nor an address from the way of a sign-in.
- A `Pass` lets a window onto the folder: it waits for a sign-out under way, and refuses while an unfinished one left something. The price check's trade site asks it too.
- The browser can lose its own copy of the login: Edge writes a new cookie down up to half a minute late, so a crash or a power cut right after signing in loses it, while `login.bin` was saved before the sign-in was reported. A window of the `web` browser therefore looks before its first page, and gives the browser the app's login back when it has none, or when the site says that the one it has is a visitor's. Never after a sign-out, and only for pathofexile.com.
- Signing in on the site itself signs the app in, once the account page has said whose login it is.
- A start with saved answers (`WOKE_SAVED_WEB`, for tests) makes no real connection: the account page is asked of the same saved answers, and no browser opens on pathofexile.com, to sign in or in a tool (`start.rs`). The other browser, the tools', reaches no site at all: no page, frame or picture (`loader.rs` in crates/web). Links for the PC's own browser are written in the log instead of opened, and nothing looks for updates. To test those, use the examples below or a normal start.
- It costs memory while its tool is open, or while a live search in it is read. Out of sight for 5 seconds it is asked to sleep; the log has the question and the browser's answer, and a refusal is asked again after 30 seconds, then after ever longer waits. Out of sight for 5 minutes its browser closes and gives back all its memory, and the same address loads again when it is looked at, scrolled as it was. Only when the player can't have changed anything: a page that had the keyboard once since it loaded, as after any click on it, stays, and so does one with a live search. With its tool closed it closes at once, but for a live search that is read.
- When the app ends it closes its browsers, waits up to 4 seconds and ends those that are left; a start ends one that an earlier run left on its folders. They know their own by who started them and by the folder, and touch no other program's (`ending.rs` in crates/web).

## What ends a login

Only the account page's own answer. A refusal elsewhere (401, 403, sent to the
sign-in page) makes the service ask that page. Too many calls, Cloudflare,
maintenance, no internet and a private profile change nothing.

## Signing out

First `login.bin`, by itself. Then the open windows on `web` delete the browser's
cookies and close, and the folder is deleted. What is still held after 2 seconds
by a process of Edge's engine is let go of by ending that one. What stays after 6
seconds is put aside. The log names the files, the error and who holds them.

## When the site stalls

`woke_net::http::within`: a call to pathofexile.com has 30 seconds in all, from
connecting to the last byte, redirects included, and then fails with today's
"pathofexile.com did not answer." A trade search gives up after 10 by itself
(`trade/ask.rs`), a trip says "No answer from the trade site". It is no answer about
the login, nothing of a late one counts, and neither a sign-out nor closing waits for it.

## Tests

`cargo test -p woke-signin`, on any PC, on a made-up site. `tests/from_before.rs`
and `examples/window.rs` need Windows; the example uses the real browser window
and Windows' encryption, still on the made-up site and in a folder of its own.

## To check on Windows

Not run on Windows yet: the site inside a tool (steps 3 and 8), and the last changes to the service.

No real login needed:

1. `cargo test -p woke-signin -p woke-web -p woke-net`.
2. `cargo run -p woke-signin --example window`: the sign-in window, signing out with a trade window open, and a sleeping page that login news wakes.
3. `cargo run -p woke-signin --example tool`: takes several minutes. Don't touch the mouse or cover its window meanwhile. Send back all it prints. For PoE 1 and PoE 2, on the made-up site with a made-up login:
   - `starts`: the tools' browser opens at all. If it doesn't, the rest is skipped.
   - `one-window`: what no document settles: a window of one browser shows inside one of the other's (it reads the colour on screen). Moves, resizes, cuts and hides it, clicks on it once, presses Escape on it, and tries each screen with its scale.
   - `signed-in`: a visitor, then signed in; the price check's site beside it in the same browser; asleep and back.
   - `elsewhere`: other sites, a pop-up and a frame never get the login.
   - `login-ends`: expired, signed out and signed in on the site itself, with the tool open.
   - `tool-closes`: closed with its tool, a live search with the tool closed, closed mid-load.
   - `browser-breaks`: its browser ended by force, and a sign-out during a live search.
   - `put-back`: the browser lost the login, or has a visitor's: it gets the app's again, and not after a sign-out.
   - `gives-back`: out of sight for long, untouched, its browser ends and the page comes back scrolled as it was; clicked on, it stays.
   - `ends-at-once`: the app ends right after a sign-out, five times, and none of its browsers stay.
   - `memory`: the `MEMORY` lines are the measurement. "Tool closed" and "the live search over" should be about "before opening", with 1 browser. Whether the page fell asleep is a check; the line above it is what the browser answered.
   - `old-login`: a login an earlier build left in the `tools` folder is dropped at a start and at a sign-out, and another site's cookie stays.
   - `app-closes`, `app-crashes`: the app closed, and ended by force with a start and a sign-out right after.

Both run each part by itself, in a new folder and with a time limit, and go on
after one that fails. They end with what passed, failed and was skipped: "all
good" and exit code 0, or 1. Names run only those parts: `cargo run -p woke-signin
--example tool -- old-login put-back-poe2`.

With the login that is there (`WOKE_NATIVE_KEPT` as usual), in this order:

4. `woke-app signed-in` says "signed in", with no window.
5. PoE 1, then PoE 2: a price check lists sellers, and Travel is offered.
6. Both: Net worth says you are signed in without asking, and reads stash and sales; a build shows your character.
7. Both: Trades opens and shows past trades.
8. Both: Trade searches, open a saved search. The site inside it is signed in. Type something into its search box, go back to the game for six minutes, and return: it is as you left it. Close Trade searches and open it again: the same address. A live search: its dock icon stays with Trade searches closed, and goes when you close the search. With poe.re or the wiki open in a tool: as before. Nothing here signs out.
9. Start again: 4 to 7 as before. Is the trade site beside a price check signed in too?

In a folder of its own, so that the real login stays: set `WOKE_NATIVE_KEPT` to a
new empty folder for all of these. Only the player can do the sign-in.

10. Sign in from Net worth: the window opens in front of the game, takes the keyboard, and closes by itself. The price check has Travel then too. Once more with Steam.
11. Close the window without signing in, and press Sign in twice: one window.
12. With the trade site open beside a check, sign out from Net worth: `login.bin` and `web` are gone, Travel is gone, Net worth asks you to sign in. Also with Net worth closed.
13. End the app in Task Manager during a sign-out, and start it: `web` is gone.
14. Sign in, end the login on the site itself (its "log out everywhere"), check a price: a note says the login has ended.

Step 14 ends the login in every browser and folder, the real one included. Do it last.

Don't switch the stash reader off in the real folder either: as in today's app, that signs out.
