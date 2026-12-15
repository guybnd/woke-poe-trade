---
id: WOKEPOET-1007
title: 'PoE 2 price check: granted skill levels, item level chip, folding sections'
status: In Progress
priority: None
effort: M
assignee: unassigned
tags:
  - poe2
  - price-check
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-15T07:27:06.331Z'
    comment: Created ticket.
    id: a-2026-12-15t07-27-06-331z
  - type: activity
    user: Agent
    date: '2026-12-15T07:28:06.853Z'
    comment: >-
      Implemented on branch skill-ilvl-filters (worktree wt/skill-ilvl-filters).
      Local: poe2-skill-ilvl.test.ts 9/9, skill-ilvl-poe1.test.ts 3/3,
      poe2-price-picks.test.ts 34/34; same new PoE 2 tests on master code: 8/9
      fail. CI run pending; fake-game spec price-check-folds.spec.ts runs in CI.
    id: a-2026-12-15t07-28-06-853z
  - type: activity
    user: Agent
    date: '2026-12-15T07:37:13.105Z'
    comment: Updated implementation link.
    id: a-2026-12-15t07-37-13-105z
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1586'
---
> **TL;DR:** Screamcatcher showed no item level or Eternal Screams level filter, and listings hid skill levels. Fix: skill rows read "(Max Level N)", auto-tick at 19+/cap; item level chip on skill-granting uniques; corrupted extra socket ticked; Item / Grants skill / Runes sections fold (start folded, remembered, open when ticked); listing tooltip shows granted skills; Skill + Sockets result columns.

Guy's request 2026-12-15 (Screamcatcher paste). Fold scope picked: all but mods.

Branch: skill-ilvl-filters
