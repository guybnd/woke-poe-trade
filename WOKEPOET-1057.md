---
id: WOKEPOET-1057
title: 'Craft: remove a mod by hand from the on-item row (hover shows ✕ remove)'
status: Released
priority: Medium
effort: S
assignee: unassigned
tags:
  - craft
createdBy: Agent
updatedBy: Guy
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
  - type: activity
    user: Agent
    date: '2026-12-17T14:16:22.348Z'
    comment: Updated implementation link.
    id: a-2026-12-17t14-16-22-348z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR #1682. In Craft's Prefixes and Suffixes lists, hovering a
      mod on the item turns its "on item" note into "✕ remove", and a click
      takes the mod off as an undoable step. The open tier chip works the same
      way. Fractured mods stay. Tested on PoE 1 and PoE 2 with e2e and unit
      tests on CI.
    date: '2026-12-17T14:16:26.968Z'
    completionComment: true
    id: c-2026-12-17t14-16-26-968z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-17T14:16:26.968Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-17T14:16:30.393Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:43:55.613Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1682'
reviewState: null
version: '0'
releasedAt: '2026-12-17T15:43:55.610Z'
releaseDocPath: release-notes/0
---
> **TL;DR:** In Craft's Prefixes/Suffixes lists, hovering a mod that's on the item swaps "on item" for "✕ remove"; clicking it takes the mod off as an undoable step. PoE 1 and PoE 2.

- Same spot and width on hover (layout never moves).
- Only the "remove" word is the click target, so multi-tier rows still fold.
- Fractured mods: no remove.
- Open tier list's "on item" chip gets the same hover/click.
- Step logged as "Remove", note "Your pick, not a currency".
