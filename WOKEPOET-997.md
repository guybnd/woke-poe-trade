---
id: WOKEPOET-997
title: 'Prices tab: "Needs a second look" fold for doubtful price moves'
status: In Progress
priority: High
effort: None
assignee: unassigned
tags:
  - loot-filter
  - poe2
createdBy: Agent
updatedBy: Agent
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
needsAction: null
---
> **TL;DR:** Pick trust=A. Doubtful moves (under 5 listings, held under 3 days, or a launch guess replaced by >10x) go in their own fold, unticked, out of Catch up, and never applied by themselves in any mode until the price holds 3 days. Each row shows its source ("guess 1.2 ex → poe.ninja · 2 listings").

Mock: section 1 A of https://claude.ai/artifact/KUeNEEvEYF9HkrPitsnSgt. Root cause: `ninjaRowOf` reads the top unique for a unique base; `ninjaDoubt` doesn't flag a guess replaced by a first price. Both games.
