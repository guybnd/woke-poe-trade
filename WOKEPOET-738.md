---
id: WOKEPOET-738
title: >-
  Price check: hover Listed time to show seller and highlight their other
  listings
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - price-check
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-29T05:40:21.326Z'
    comment: Created ticket.
    id: a-2026-11-29t05-40-21-326z
  - type: comment
    user: Agent
    comment: 'Waiting on Guy''s pick: https://claude.ai/artifact/3xck77XTcunkrwS4tHtK2L'
    date: '2026-11-29T05:40:25.745Z'
    selfAttested: true
    id: c-2026-11-29t05-40-25-745z
  - type: status_change
    from: Require Input
    to: In Progress
    user: Agent
    date: '2026-11-29T11:45:06.644Z'
  - type: activity
    user: Agent
    date: '2026-11-29T11:45:11.346Z'
    comment: >-
      Guy picked B. Built on branch seller-hover (worktree wt\seller-hover);
      review and CI running.
    id: a-2026-11-29t11-45-11-346z
  - type: comment
    user: Agent
    comment: >-
      Option B shipped in PR 1160 (merged): hovering the Listed time shows the
      seller's name over the time on each of their rows and tints those rows
      blue. Reviewed adversarially, 5 bugs fixed; CI green.
    date: '2026-11-29T12:48:32.305Z'
    completionComment: true
    id: c-2026-11-29t12-48-32-305z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-29T12:48:32.305Z'
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1160: Listed time hover names the seller over the time on all
      their rows, blue tint, no column shift (Guy's pick B).
    completionComment: true
    date: '2026-11-29T12:48:38.243Z'
    id: c-2026-11-29t12-48-38-243z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-29T12:48:39.070Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.561Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1160'
swimlane: null
diffSummary:
  - file: release-next-notes.md
    additions: 1
    deletions: 0
  - file: renderer/src/web/woke/loot-filter/CurrencyCard.vue
    additions: 3
    deletions: 2
  - file: renderer/src/web/woke/loot-filter/currency-weights.ts
    additions: 83
    deletions: 17
  - file: renderer/src/web/woke/loot-filter/unique-classes.ts
    additions: 8
    deletions: 2
  - file: renderer/test/woke/filter-loot-special-rolls.test.ts
    additions: 45
    deletions: 6
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR** Hovering a listing's Listed time shows the seller's account name, and that seller's other rows are highlighted. Mock first; build only on Guy's "build".

Mock with picks (A tip + tint, B name in place, C tip + dim, S count badge): https://claude.ai/artifact/3xck77XTcunkrwS4tHtK2L (db doc picks/guy).

Code: renderer/src/web/price-check/trade/TradeListing.vue, the `w-pc-age` cell. Same seller + same price is already merged into one ×N row.
