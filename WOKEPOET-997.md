---
id: WOKEPOET-997
title: 'Prices tab: "Needs a second look" fold for doubtful price moves'
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - loot-filter
  - poe2
createdBy: Agent
updatedBy: Guy
parentId: WOKEPOET-996
history:
  - type: activity
    user: Agent
    date: '2026-12-15T02:21:33.833Z'
    comment: Created ticket.
    id: a-2026-12-15t02-21-33-833z
  - type: activity
    user: Agent
    date: '2026-12-15T02:21:33.833Z'
    comment: Created as subtask of WOKEPOET-996.
    id: a-2026-12-15t02-21-33-833z
  - type: status_change
    from: Todo
    to: In Progress
    user: Agent
    date: '2026-12-15T02:28:00.086Z'
  - type: activity
    user: Agent
    date: '2026-12-15T02:28:00.442Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1563 open (branch
      prices-trust, worktree wt\prices-trust). 63/63 local unit tests; new test
      fails 8/10 on master. Waiting on CI (fake-game spec PoE 1 + PoE 2).
    id: a-2026-12-15t02-28-00-442z
  - type: activity
    user: Agent
    date: '2026-12-15T02:41:44.780Z'
    comment: Updated implementation link.
    id: a-2026-12-15t02-41-44-780z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1563 (merged). A move on under 5 listings, a fake-price sign
      or a 10x jump never moves an item at once: Automatic waits 3 days, Review
      lists it in a new Needs a second look fold on top (unticked, out of Catch
      up, source line). 3x-9x on a sure price still moves at once. CI green in
      PoE 1 and PoE 2; new test fails 8/10 on master.
    date: '2026-12-15T02:41:46.619Z'
    completionComment: true
    id: c-2026-12-15t02-41-46-619z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-15T02:41:46.619Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-15T02:41:49.439Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:26.852Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1563'
reviewState: null
version: '000'
releasedAt: '2026-12-17T15:44:36.116Z'
releaseDocPath: release-notes/000
---
> **TL;DR:** Pick trust=A. Doubtful moves (under 5 listings, held under 3 days, or a launch guess replaced by >10x) go in their own fold, unticked, out of Catch up, and never applied by themselves in any mode until the price holds 3 days. Each row shows its source ("guess 1.2 ex → poe.ninja · 2 listings").

Mock: section 1 A of https://claude.ai/artifact/KUeNEEvEYF9HkrPitsnSgt. Root cause: `ninjaRowOf` reads the top unique for a unique base; `ninjaDoubt` doesn't flag a guess replaced by a first price. Both games.
