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

## What ends a login

Only the account page's own answer. A refusal elsewhere (401, 403, sent to the
sign-in page) makes the service ask that page. Too many calls, Cloudflare,
maintenance, no internet and a private profile change nothing.

## Tests

`cargo test -p woke-signin`, on any PC, on a made-up site. `tests/from_before.rs`
and `examples/window.rs` need Windows; the example uses the real browser window
and Windows' encryption, still on the made-up site and in a folder of its own.

## To check on Windows

Never run: nothing here has run on Windows, or against the real site.

No real login needed:

1. `cargo test -p woke-signin -p woke-web -p woke-net`.
2. `cargo run -p woke-signin --example window`: ends with "all good" in under a minute. It also puts a page to sleep and checks that login news wakes it.

With the login that is there (`WOKE_NATIVE_KEPT` as usual), in this order:

3. `woke-app signed-in` says "signed in", with no window.
4. PoE 1, then PoE 2: a price check lists sellers, and Travel is offered.
5. Both: Net worth says you are signed in without asking, and reads stash and sales; a build shows your character.
6. Both: Trades opens and shows past trades.
7. Start again: 3 to 5 as before. Is the trade site beside a price check signed in too?

In a folder of its own, so that the real login stays: set `WOKE_NATIVE_KEPT` to a
new empty folder for all of these. Only the player can do the sign-in.

8. Sign in from Net worth: the window opens in front of the game, takes the keyboard, and closes by itself. The price check has Travel then too. Once more with Steam.
9. Close the window without signing in, and press Sign in twice: one window.
10. With the trade site open beside a check, sign out from Net worth: `login.bin` and `web` are gone, Travel is gone, Net worth asks you to sign in. Also with Net worth closed.
11. End the app in Task Manager during a sign-out, and start it: `web` is gone.
12. Sign in, end the login on the site itself (its "log out everywhere"), check a price: a note says the login has ended.

Step 12 ends the login in every browser and folder, the real one included. Do it last.

Don't switch the stash reader off in the real folder either: as in today's app, that signs out.
