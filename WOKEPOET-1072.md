---
id: WOKEPOET-1072
title: 'Price check: Movement Speed row searches the mod itself, not the pseudo total'
status: In Progress
priority: None
effort: XS
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-19T04:46:37.580Z'
    comment: Created ticket.
---
> **TL;DR:** A 35% Movement Speed filter listed 30% boots, because the row searched the trade site's pseudo total (mod + rune/enchant/implicit). It now searches the mod itself, PoE 1 and PoE 2.

Reported by Guy 2026-12-19 (PoE 2 boots, 35% MS, results with 30% MS). Picked: search the mod itself.

Fix: drop the Movement Speed pseudo rule in `renderer/src/web/price-check/filters/pseudo/index.ts`. Test: `renderer/test/woke/movement-speed-mod.test.ts`. Branch `fix/ms-mod-itself`.
