---
id: WOKEPOET-1016
title: >-
  Price check header: centre the league, PoE 2 div rate as orb + ex/c toggle,
  chip captions, Filter ✓/✗
status: Released
priority: None
effort: S
assignee: unassigned
tags:
  - ui
createdBy: Agent
updatedBy: Guy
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
  - type: comment
    user: Agent
    comment: >-
      PR #1598 green with proof: league centred on the bar, PoE 2 rate = div orb
      + ex (click → chaos), Corrupted/Rarity captions, Filter ✓/✗ chip. Tested
      PoE 1 + PoE 2 (price-check-header.spec.ts, loot-filter-weights,
      poe2-price-check, no-divine-rate). Waiting on Guy's look before merge.
    date: '2026-12-15T16:17:10.453Z'
    completionComment: true
    id: c-2026-12-15t16-17-10-453z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-15T16:17:10.453Z'
  - type: comment
    user: Agent
    comment: >-
      Merged PR #1598 (ece7016): centred league, PoE 2 div rate orb + ex/c
      toggle, Corrupted/Rarity captions, Filter ✓/✗.
    date: '2026-12-15T16:23:27.510Z'
    completionComment: true
    id: c-2026-12-15t16-23-27-510z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-15T16:23:27.510Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:18.305Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1598'
needsAction: null
reviewState: null
version: '000'
releasedAt: '2026-12-17T15:44:36.116Z'
releaseDocPath: release-notes/000
---
> **TL;DR** Guy's picks from the header mock (16 Dec): centre the league plaque on the bar, PoE 2's rate becomes "[div orb] 165 ex" (click → chaos), captions "Corrupted"/"Rarity" over the chips, and the loot filter chip reads "Filter: ✓/✗".

- The plaque was centred in the gap between the side buttons (margin auto), so a wide left side pushed it right.
- "⇄ 1 div ⇄ 165 ex" had two swap arrows.
- "Not" and "Any" chips side by side read as "Not Any".
- "Shown" chip said too little.

Branch: price-header-fixes (worktree E:\Git\woke\wt\price-header-fixes).
