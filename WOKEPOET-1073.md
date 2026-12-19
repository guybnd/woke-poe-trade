---
id: WOKEPOET-1073
title: 'Loot tab: thresholds kept in divines, fresh div defaults (move C)'
status: Done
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
    date: '2026-12-19T04:56:36.545Z'
    comment: Created ticket.
    id: a-2026-12-19t04-56-36-545z
  - type: activity
    user: Agent
    date: '2026-12-19T04:56:36.545Z'
    comment: Created as subtask of WOKEPOET-1071.
    id: a-2026-12-19t04-56-36-545z
  - type: activity
    user: Agent
    date: '2026-12-19T06:10:58.324Z'
    comment: Updated implementation link.
    id: a-2026-12-19t06-10-58-324z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1714 (merged f97691b):

      - PoE 2's Loot tab now counts in a fixed loot unit (1/200 div). Its steps
      and floors are shown and typed in the player's unit.

      - Your own PoE 2 steps, line, rulers and item prices reset once (move C),
      and so do the Prices tab's held prices.

      - The Big floor is 0.1/0.2 div.

      - PoE 1 is shown in the player's unit and still counts in chaos inside the
      filter (pending WOKEPOET-1078).
    date: '2026-12-19T06:11:00.195Z'
    completionComment: true
    id: c-2026-12-19t06-11-00-195z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-19T06:11:00.195Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-19T06:11:01.898Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1714'
needsAction: null
reviewState: null
---
> **TL;DR:** The Loot tab's prices (Min price, step floors, rulers, map steps, item edits) are kept in divines and shown and typed in the player's unit. Old exalt/chaos numbers reset to the new divine defaults (Guy's pick move C).

Exalt constants to replace: POE2_SLOT_FLOOR, POE2_BIG_FLOOR (currency-weights.ts), tuning.currencyKeptMin, CHASE_MIN, lootUnit() in loot-game.ts.
