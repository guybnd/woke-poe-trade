---
id: WOKEPOET-1079
title: >-
  Other typed price fields in your unit (Net worth, Disenchant, Lab gems,
  Stacked decks, Essence scan, Harvest, jewel searchers)
status: Todo
priority: None
effort: None
assignee: unassigned
tags:
  - feature
createdBy: Agent
updatedBy: Agent
parentId: WOKEPOET-1071
history:
  - type: activity
    user: Agent
    date: '2026-12-19T06:42:54.293Z'
    comment: Created ticket.
    id: a-2026-12-19t06-42-54-293z
  - type: activity
    user: Agent
    date: '2026-12-19T06:42:54.293Z'
    comment: Created as subtask of WOKEPOET-1071.
    id: a-2026-12-19t06-42-54-293z
---
> **TL;DR:** About 20 more price boxes still type in a fixed unit: chaos (Disenchant, Lab gems, Essence scan, Harvest, Stacked decks cheap line, Net worth rows) or divines (jewel searchers, Net worth goal and hide). This moves them onto the shared helper from PR 1715 so they type in the player's unit. Whether chaos-kept PoE 1 numbers move to divines waits on WOKEPOET-1078.

- The field list is in the inventory from the PR 1715 work. It is mostly PoE 1, plus Net worth's item price and the PoE 2 stash hide chip. That chip still uses chaos in PoE 2, which looks like a bug.
- Use `typedUnit` / `typedToDiv` / `divToTyped` / `typedNumber` in `ui/small-unit.ts`.
- Tests: one PoE 1 and one PoE 2 item for each shared box, and a fake-game spec for one window per game.
