---
id: WOKEPOET-1057
title: 'Craft: remove a mod by hand from the on-item row (hover shows ✕ remove)'
status: In Progress
priority: Medium
effort: S
assignee: unassigned
tags:
  - craft
createdBy: Agent
updatedBy: claude-code@guy-pc
history:
  - type: activity
    user: Agent
    date: '2026-12-17T13:54:18.168Z'
    comment: Created ticket.
    id: a-2026-12-17t13-54-18-168z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-17T13:54:25.298Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-17t13-54-25-298z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-17T13:54:25.298Z'
needsAction: null
claim:
  holder: claude-code@guy-pc
  claimedAt: '2026-12-17T13:54:25.298Z'
  expiresAt: '2026-12-17T14:24:25.298Z'
---
> **TL;DR:** In Craft's Prefixes/Suffixes lists, hovering a mod that's on the item swaps "on item" for "✕ remove"; clicking it takes the mod off as an undoable step. PoE 1 and PoE 2.

- Same spot and width on hover (layout never moves).
- Only the "remove" word is the click target, so multi-tier rows still fold.
- Fractured mods: no remove.
- Open tier list's "on item" chip gets the same hover/click.
- Step logged as "Remove", note "Your pick, not a currency".
