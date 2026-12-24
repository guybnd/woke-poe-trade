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
- The tool's page can run the three scripts today's tools run there, to the letter, and gets their answers. It never gets the login, nor an address from the way of a sign-in.
- A `Pass` lets a window onto the folder: it waits for a sign-out under way, and refuses while an unfinished one left something. The price check's trade site asks it too.
- Signing in on the site itself signs the app in, once the account page has said whose login it is.
- It costs memory while its tool is open, or while a live search in it is read. Out of sight for 5 seconds it sleeps.

## What ends a login

Only the account page's own answer. A refusal elsewhere (401, 403, sent to the
sign-in page) makes the service ask that page. Too many calls, Cloudflare,
maintenance, no internet and a private profile change nothing.

## Tests

`cargo test -p woke-signin`, on any PC, on a made-up site. `tests/from_before.rs`
and `examples/window.rs` need Windows; the example uses the real browser window
and Windows' encryption, still on the made-up site and in a folder of its own.

## To check on Windows

Not run on Windows yet: the site inside a tool (steps 3 and 8), and the last changes to the service.

No real login needed:

1. `cargo test -p woke-signin -p woke-web -p woke-net`.
2. `cargo run -p woke-signin --example window`: ends with "all good" in under a minute. It also puts a page to sleep and checks that login news wakes it.
3. `cargo run -p woke-signin --example tool`: ends with "all good" after a few minutes, or stops at what isn't so. Don't touch the mouse or cover its window meanwhile. Send back all it prints. It proves, for PoE 1 and PoE 2, on the made-up site with a made-up login:
   - first what no document settles: a window of one browser shows inside one of the other's (it reads the colour on screen);
   - signed in, signed out, expired and signed in on the site itself, with the tool open; the price check's site beside it in the same browser;
   - other sites, a pop-up and a frame never get the login;
   - a login an earlier build left in the `tools` folder (made up here, in a folder of its own) is dropped at a start and at a sign-out, and another site's cookie stays;
   - closed with its tool, closed mid-load, its browser ended by force, the app closed and the app ended by force, with a start and a sign-out right after;
   - a live search with the tool closed, and a sign-out during it.
   The `MEMORY` lines are the measurement: before opening, open and awake, asleep, tool closed, a live search with the tool closed, and after it. "Tool closed" and "the live search over" should be about "before opening", with 1 browser.

   Stops at "the site's colour on screen": the window doesn't show inside the other's. Say so before anything else is tried: the way out is a window of its own over the tool's place, still on the `web` browser.

With the login that is there (`WOKE_NATIVE_KEPT` as usual), in this order:

4. `woke-app signed-in` says "signed in", with no window.
5. PoE 1, then PoE 2: a price check lists sellers, and Travel is offered.
6. Both: Net worth says you are signed in without asking, and reads stash and sales; a build shows your character.
7. Both: Trades opens and shows past trades.
8. Both: Trade searches, open a saved search. The site inside it is signed in. Type something into its search box, go back to the game for two minutes, and return: it is as you left it. Close Trade searches and open it again: the same address. A live search: its dock icon stays with Trade searches closed, and goes when you close the search. With poe.re or the wiki open in a tool: as before. Nothing here signs out.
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
