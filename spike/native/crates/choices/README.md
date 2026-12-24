# What the player chose, for the price check

Reads the league and the Price check page of Settings from the settings as
saved, in both games. `tests/today.rs` compares it with what today's own code
reads: 800 settings, and 60 played-through league lists (`goldens/choices`).

## Connecting it

`self.settings.borrow().value` is the settings, `poe2` the game that runs.

1. `app/src/overlay.rs`, where a check is made with `Options::new(league)`:
   `Choices::read(&settings, poe2).options(league, None)`. When the same item is
   checked again while its check is still up, pass `Some(its currency)`.
2. `app/src/overlay/leagues.rs`: `Leagues::new(poe2, woke_choices::league(&settings, poe2))`
   in place of reading `leagues.json`, and where that file is written,
   `if woke_choices::keep_league(&mut settings, poe2, &leagues.saved)` then save the
   settings. A league picked in Settings or the setup window: read `league` again
   when the settings change.
3. The trade client's `ClientOptions`: `api_latency_seconds` is `latency`,
   `account_name` is `account`.
4. `auto_search` (`auto_search_locked` for the key that keeps the check open):
   false opens the check without searching. `ninja_first` false searches at once
   where poe.ninja has a price; `ninja_card` false never opens the small card.
5. `seller`: what a listing shows of who sells it.

`use_en` stays as `Options::new` has it.

6. "Next price checks, tick this mod" (`Ticks`): `panel/src/edits.rs` keeps these
   in a file of its own, `tick-choices.json`, so choices brought over from
   today's app don't count, and an old Movement Speed choice is missed. `Ticks`
   has the same `get`, `set` and `apply`, and keeps them in the settings
   (800 made-up settings compared, `tests/ticks.rs`).
