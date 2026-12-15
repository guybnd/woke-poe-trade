---
id: WOKEPOET-1016
title: >-
  Price check header: centre the league, PoE 2 div rate as orb + ex/c toggle,
  chip captions, Filter ✓/✗
status: In Progress
priority: None
effort: S
assignee: unassigned
tags:
  - ui
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-15T15:39:46.506Z'
    comment: Created ticket.
    id: a-2026-12-15t15-39-46-506z
  - type: activity
    user: Agent
    date: '2026-12-15T15:40:07.103Z'
    comment: Updated implementation link.
    id: a-2026-12-15t15-40-07-103z
  - type: activity
    user: Agent
    date: '2026-12-15T15:40:23.625Z'
    comment: >-
      Implemented on price-header-fixes (PR #1598, draft). New spec
      testing/e2e/price-check-header.spec.ts (PoE 1 + PoE 2); updated
      loot-filter-weights, poe2-price-check, no-divine-rate specs. Waiting on CI
      (PoE open, no local runs).
    id: a-2026-12-15t15-40-23-625z
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1598'
---
> **TL;DR** Guy's picks from the header mock (16 Dec): centre the league plaque on the bar, PoE 2's rate becomes "[div orb] 165 ex" (click → chaos), captions "Corrupted"/"Rarity" over the chips, and the loot filter chip reads "Filter: ✓/✗".

- The plaque was centred in the gap between the side buttons (margin auto), so a wide left side pushed it right.
- "⇄ 1 div ⇄ 165 ex" had two swap arrows.
- "Not" and "Any" chips side by side read as "Not Any".
- "Shown" chip said too little.

Branch: price-header-fixes (worktree E:\Git\woke\wt\price-header-fixes).
