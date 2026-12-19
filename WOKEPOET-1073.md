---
id: WOKEPOET-1073
title: 'Loot tab: thresholds kept in divines, fresh div defaults (move C)'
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
    date: '2026-12-19T04:56:36.545Z'
    comment: Created as subtask of WOKEPOET-1071.
---
> **TL;DR:** The Loot tab's prices (Min price, step floors, rulers, map steps, item edits) are kept in divines and shown and typed in the player's unit. Old exalt/chaos numbers reset to the new divine defaults (Guy's pick move C).

Exalt constants to replace: POE2_SLOT_FLOOR, POE2_BIG_FLOOR (currency-weights.ts), tuning.currencyKeptMin, CHASE_MIN, lootUnit() in loot-game.ts.
