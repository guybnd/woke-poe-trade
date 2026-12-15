---
id: WOKEPOET-1001
title: 'PoE 2: check FracturedItem loads in game, then unhide Fractured on Rare gear'
status: In Progress
priority: None
effort: S
assignee: unassigned
tags:
  - loot-filter
  - poe2
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-15T04:39:33.583Z'
    comment: Created ticket.
    id: a-2026-12-15t04-39-33-583z
  - type: comment
    user: Agent
    comment: >-
      Question for Guy: can you check in PoE 2 that a filter containing
      `FracturedItem True` loads? For example, add a block `Show` /
      `FracturedItem True` / `SetBorderColor 255 255 255` to the top of any
      filter and reload. If it loads (no error), I'll unhide Fractured on Rare
      gear.
    date: '2026-12-15T04:39:36.933Z'
    selfAttested: true
    pin: true
    id: c-2026-12-15t04-39-36-933z
  - type: comment
    user: Guy
    comment: >-
      Guy (chat, 2026-12-15): a filter with `FracturedItem True` loaded
      successfully in PoE 2.
    date: '2026-12-15T05:15:16.133Z'
    selfAttested: true
    id: c-2026-12-15t05-15-16-133z
  - type: status_change
    from: Require Input
    to: In Progress
    user: Agent
    date: '2026-12-15T05:15:17.633Z'
needsAction: null
---
> **TL;DR:** Fractured is still hidden on PoE 2's Rare gear tab because our list of PoE 2 filter conditions leaves out `FracturedItem`. If the game accepts it, add it to the list and the row works.

- `renderer/src/web/woke/loot-filter/game-conditions.ts` POE2_CONDITIONS has no `FracturedItem`. Every rule with it is turned off in PoE 2, the deco "border for fractured" rules included.
- Third-party PoE 2 filter tools use `FracturedItem True` (thmsndk/vscode.poe2-filter examples, Noxy.NET PoE2ItemFilter golden tests), but NeverSink's PoE 2 filter doesn't. GGG's PoE 2 filter page shows nothing to a fetcher.
- A condition PoE 2 can't parse makes the game refuse the whole filter, so it needs an in-game check first.

To do once confirmed: add `FracturedItem` to POE2_CONDITIONS, take `fract` out of POE1_ONLY_ROWS and POE1_ONLY_LOOKS (weights.ts), add a PoE 2 test with a fractured drop, and add a What's new line.
