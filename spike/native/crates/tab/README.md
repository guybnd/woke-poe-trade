# A browser tab

Today's page in the player's own browser, for both games: "Open in Browser" at the icon by the clock, and `--listen` for other devices. This crate is the port and the rules for it, and runs on any PC; `crates/app/src/tab.rs` is what a tab is served with.

- **Off until asked for.** The first "Open in Browser" opens the port (127.0.0.1:8585, or a free one when that is taken). A minute after the last tab closed, the port, its two threads and all a tab was served with are gone.
- **`--listen=[host][:port]`** opens it at the start and keeps it. The host is this PC's own address to listen on, `0.0.0.0` for all; without one it is this computer only, as today. The icon then also has "Copy a browser link for another device". What tabs are served with still goes a minute after the last one.

## Who gets in

Every request passes all of `guard.rs`, or gets an empty 403:

1. Host is the very address and port it came in on, or this computer's own name for itself. That stops another site's name pointed here.
2. `Sec-Fetch-Site` and `Origin` say it is our own page. The line to the app, and every POST, must have an Origin.
3. It has the key: 256 random bits in a cookie, HttpOnly and SameSite=Strict. The app opens a link with a code that is swapped for the cookie. The code is good for 10 minutes; this computer's own only for 10 seconds once it was used. A new key each time; with `--listen` it's kept in `browser-tab.key`, so a phone stays in. Delete that file to shut every device out.

Answers can't be framed or used by another page, and a site's cookies never pass on (`Pages::pass_on`).

On this computer the page is at `woke.localhost`: a browser gives a cookie to every port of a name, so under 127.0.0.1 any other local server you visit would be handed the key.

## Stricter than today's app

| | Today (`main/src/server.ts`) | Here |
| --- | --- | --- |
| Port | open as long as the app runs | only while there is a tab |
| Another program on the PC | reads the settings, calls the sites with the login | needs the key |
| Another device, with `--listen` | the same, without asking | needs a link from the app |
| A POST or a line without an Origin | let in | refused |
| Host | any port | the port it came in on |

## What another device may do

What the tools show and keep, searches and chat, all as the player. Not: read or name files, start programs, sign in or out, run setup, start the app again, change a file or program in the settings (`settings.rs`, a list of what is allowed), or turn "Log keys" on (`Setup::save_from`). Keys pressed in other programs go to no tab at all, on this computer either. Those pressed in the game or the overlay go to tabs on this computer only, and to none on another device, past lines included. A tab on this computer may do all the page in the app may.

Not kept out: a program that runs as the player, which can read the app's files anyway. `--listen` is plain HTTP: someone who can read your network's traffic can take the key, and so can another server on this PC that the device visits, since there the cookie goes by address. Use it on a network you trust.

## A tab whose line comes back

The page loads again (`IPC.ts`): it missed what was said meanwhile, and the app may run for the other game by now. That is also how an open tab follows a change of games.

## Trying it

`cargo test -p woke-tab`. `cargo run -p woke-tab --example page -- <renderer/dist> <poe1|poe2>` serves the built page without the app and prints the link.
