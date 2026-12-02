# Pick page look: Poetools (woke-poe-trade)

Read by the global pick-page skill. Keep it short; update it in the PR that changes the app's look.

## Fonts
- Fontin (regular, bold, italic) and FontinSmallCaps from `renderer/src/assets/font`. Not on Google Fonts: inline them as data URIs, or the page silently falls back.
- Roles from `renderer/src/web/woke/ui/game-look.css`: body text Fontin, labels and column heads FontinSmallCaps, numbers, prices and text under 13px Inter.

## Colours
- Game look tokens (Hybrid): `renderer/src/web/woke/ui/theme.css` (`--w-frame`, `--w-frame-hi`, `--w-gold`, `--w-gold-hi`, `--w-well`, `--w-head-ground`, `--w-chip-*`, `--w-row-fade`, `--w-bad-*`). Panel ground `--w-panel-solid-base` (#0a0806) in game-look.css. Per-theme mixes: `frame-colors.ts`.
- Copy the values from those files, not from memory or an old page. Corners 2px, flat colours, no gradients, bronze frame lines on Woke windows.
- Drop labels and item tooltips: the real loot filter colours, checked against the real game.

## Screen tags
- `In game · <what>` for things PoE draws (loot filter labels, item tooltips, stash).
- `Woke overlay · <tool>` for our windows (price check, Net worth, Map mods...).
- `In game · PoE 2 · <what>` / `Woke overlay · PoE 2 · <tool>` when a section is about PoE 2.

## Screenshots
- Running overlay: CDP at 127.0.0.1:9333 on the dev build (`woke-dev.cmd status`). Never open extra windows over PoE while Guy plays.
- Fake-game specs (`testing/`) for screens that need game state. Most mocks are rebuilt from theme.css and game-look.css without a screenshot.

## Words
- Filter glossary in project memory: Strictness, Min price, Price bias, Step, Lowest step. Speak PoE: game words and game art.
- Every change works in PoE 1 and PoE 2: when a pick affects both, show both or say what differs.

## Where to link it
- One-line note with the link on the Event Horizon ticket (workspace WOKEPOET; cloud threads ask the coordinator).
- Check 1080p and 4K sizes when a mock is about overlay layout.
