# What's new lines, one file per pull request

A pull request that adds a What's new line adds `<branch>.ts` here:

```ts
import type { NewsItem } from '../news'

export default [
  { id: 'my-feature', since: '2.0.4', wmType: 'woke-net-worth', goto: 'holdings', name: 'Net worth', note: 'New: ...' },
] satisfies NewsItem[]
```

Never in the `NEWS` list in `../news.ts`: one shared list put every open pull
request in conflict each time one merged. Lines from here show before the ones
there, newest release first.

The line drives all that players who update see: the dock's What's new icon (each
line with "Show me" and a dismiss button), the NEW seal on the tool in All tools,
and the count on the rail's All tools button. New installs see none of it.

One feature, one line; a tool can have several. Bug fixes and polish get none.

## The fields

- `id`: new and unique, never changed later: it's what "seen" remembers.
- `name`: the tool's name. `note`: one short line, starting "New: ".
- `since`: the native release the line ships in. Check it again if a release went
  out before yours merged. The line stops showing two releases later by itself;
  expired files can be deleted whenever convenient.
- `games`: the games it is news in, such as `['poe1', 'poe2']`. Left out, only
  PoE 1 players see it.
- `topic`: only for Price check, and needed there: Tooltips, Maps, Prices & search
  or Related. The dock's card folds Price check by it.
- `wmType`: the tool "Show me" opens.
- `goto`: the tab it opens on, from the tool's entry in `../goto-targets.ts`. A
  tool with tabs there must name one. A tab not listed yet: add it there, and a
  handler in the tool's `useGoto` (the type check asks for it).
- `settingsPage`: instead of `goto`, only when the feature is a setting.

## Show me

Guy's rule: Show me shows the feature, or isn't offered.

- **The feature is one part of a tab** (a column, a chip, a box, a folded section):
  give it a spot, or a player already on that tab sees nothing happen. List the spot
  under the tool in `GOTO_SPOTS` and the line's id in `NEWS_SPOTS` (both in
  `../goto-targets.ts`, kept off the line so startup JS doesn't grow), put
  `data-goto-spot="<spot>"` on the element, and give `useGoto`'s `spots` a handler
  that reveals it (unfold, pick the chip). Show me scrolls to it and flashes it.
- **No tab to open** (the price check, Ctrl+Space): a sample in `NEWS_DEMOS`
  (`../news-demos.ts`): a price check of an item that shows it, with the spot to
  flash, or a Ctrl+Space query. A price check line without one gets no Show me
  (`hasShowMe`), and may not point at Settings.
- Each Show me click is in the app's log ("What's new: Show me <id>").

## Before you merge

- The native app is built from these files: make its copy anew, from `renderer/`:
  `node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/dock/dock.config.mts`, and commit
  `spike/native/crates/dock/data`. A release stops when it is out of date.
- `renderer/test/woke/news.test.ts` checks that every line is well formed and that
  its tab, spot and settings page are real. Tests read `NEWS` instead of counting
  lines, so adding one breaks nothing.
