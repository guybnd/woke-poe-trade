---
id: WOKEPOET-1065
title: 'Runeshape scan: price Uncut Skill Gem (Level N) rewards (PoE 2)'
status: In Progress
priority: None
effort: XS
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-18T13:31:32.011Z'
    comment: Created ticket.
    id: a-2026-12-18t13-31-32-011z
  - type: activity
    user: Agent
    date: '2026-12-18T13:33:27.362Z'
    comment: Updated implementation link.
    id: a-2026-12-18t13-33-27-362z
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1697'
---
> **TL;DR:** The Runeshape scan showed no price for "Uncut Skill Gem (Level 19)" rewards. The read dropped the level, so it never matched the table's leveled name, which is also the name poe.ninja prices.

Fix: `rewardOf` / `lookupCombination` look up the leveled name first (`combosForRead` in runes.ts). Tests: `renderer/test/woke/poe2/runeshape-uncut-price.test.ts`.
