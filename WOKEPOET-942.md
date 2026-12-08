---
id: WOKEPOET-942
title: Trade allowance meter with usage breakdown
status: Todo
priority: None
effort: None
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: Agent
parentId: WOKEPOET-661
history:
  - type: activity
    user: Agent
    date: '2026-12-08T06:33:29.984Z'
    comment: Created as subtask of WOKEPOET-661.
---
Show the trade site's allowance in the app (price checks + PoE 2 stash sync together, both games), with a usage breakdown.

Builds on the store shipped with WOKEPOET-941 (PoE 2 stash sync): `main/src/woke/trade-allowance.ts`, op `trade-allowance` and woke-event topic `trade-allowance` (type `WokeTradeAllowance` in `ipc/woke-ops.ts`).

Design: https://claude.ai/artifact/9pby2na2DsGGrkAKdQ6urj (owned by the "Show trade allowance in the app" thread).

Related: WOKEPOET-941.
