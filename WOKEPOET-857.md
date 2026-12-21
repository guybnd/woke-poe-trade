---
id: WOKEPOET-857
title: 'Filter coverage: CI check every game item hits a rule + weekly NeverSink diff'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-856
history:
  - type: activity
    user: Agent
    date: '2026-12-01T09:53:10.195Z'
    comment: Created ticket.
    id: a-2026-12-01t09-53-10-195z
  - type: activity
    user: Agent
    date: '2026-12-01T09:53:10.195Z'
    comment: Created as subtask of WOKEPOET-856.
    id: a-2026-12-01t09-53-10-195z
  - type: activity
    user: Agent
    date: '2026-12-01T10:34:18.426Z'
    comment: Updated implementation link.
    id: a-2026-12-01t10-34-18-426z
  - type: status_change
    from: Todo
    to: In Progress
    user: Agent
    date: '2026-12-01T10:34:28.524Z'
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1345: filter-coverage.test.ts (every PoE 1 item reaches our
      rules, never the pink catch-all; ~4 s), Wombgift/Forbidden Tome class fix,
      weekly neversink-diff.yml (NS latest vs ours with poe.ninja prices → job
      summary + one review issue, never applied).
    date: '2026-12-01T10:47:48.302Z'
    completionComment: true
    id: c-2026-12-01t10-47-48-302z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-01T10:47:48.302Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T10:47:51.459Z'
  - type: comment
    user: Agent
    comment: >-
      Follow-up: pick page for the 91 NS-loud-we-hide items
      https://claude.ai/artifact/4xi1L6CWW14AdtBw4giuvJ ; exotic A built in PR
      1350.
    date: '2026-12-01T12:10:13.249Z'
    selfAttested: true
    id: c-2026-12-01t12-10-13-249z
  - type: comment
    user: Agent
    comment: >-
      Follow-up PR 1350 merged: exotic x2 ×56 (show to Very strict), Artillery
      Quiver exotic, 7 stack cards + 10 singles Small floor to Very strict,
      weekly diff on default prices. Only white Vermillion 83-85 left (pick
      pending on 4xi1L6CWW14AdtBw4giuvJ).
    date: '2026-12-01T12:39:40.655Z'
    selfAttested: true
    id: c-2026-12-01t12-39-40-655z
  - type: comment
    user: Agent
    comment: >-
      PR 1351 merged: Vermillion Ring moved to exotic x2. NeverSink diff on
      default prices: 0 items NS loud that we hide.
    date: '2026-12-01T12:49:12.406Z'
    selfAttested: true
    id: c-2026-12-01t12-49-12-406z
  - type: comment
    user: Agent
    comment: >-
      PR 1353 merged: 13 atlas-only bases Rank 2 -> Rank 1 (Guy chose Rank 1
      over a new Atlas rank).
    date: '2026-12-01T13:12:54.240Z'
    selfAttested: true
    id: c-2026-12-01t13-12-54-240z
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.012Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1345'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR** Guy picked C: (A) a CI test that every PoE 1 base/item in the game data reaches one of our rules, not the pink catch-all; (B) a weekly job diffing NeverSink's latest filter against ours (items NS shows loud that we hide, and the reverse) into a review list.
