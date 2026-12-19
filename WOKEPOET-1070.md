---
id: WOKEPOET-1070
title: >-
  Loot filter (PoE 2): Gear weights skips traps (Hook Trap → Everything else ›
  Rares)
status: In Progress
priority: Medium
effort: XS
assignee: unassigned
tags:
  - loot-filter
  - poe2
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-19T03:44:47.234Z'
    comment: Created ticket.
---
> **TL;DR:** PoE 2's gear weight class list left out Traps, so a rare Hook Trap fell to Everything else › Rares. Traps added; audit test confirms no other class is missing in either game.

Guy 2026-12-19: rare Hook Trap at AL 81 showed "Woke Everything else › Rares" instead of a Gear weights rule.

Cause: `GEAR_CLASSES_POE2` in `renderer/src/web/woke/loot-filter/weights.ts` filtered out 'Traps' (from PR 1500), while Gear weights still ranks traps (Hook Trap R2).

Fix: PR https://github.com/guybnd/woke-poe-trade/pull/1709, plus `renderer/test/woke/gear-weight-classes.test.ts` (per-game audit: every gear base's class is weighed).
