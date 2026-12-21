---
id: WOKEPOET-1089
title: 'PoE 2 prices: under 1c in ex, 1c and up in chaos (mix by size)?'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-1071
history:
  - type: activity
    user: Agent
    date: '2026-12-19T10:40:38.193Z'
    comment: Created ticket.
    id: a-2026-12-19t10-40-38-193z
  - type: activity
    user: Agent
    date: '2026-12-19T10:40:38.193Z'
    comment: Created as subtask of WOKEPOET-1071.
    id: a-2026-12-19t10-40-38-193z
  - type: status_change
    from: Require Input
    to: In Progress
    user: Agent
    date: '2026-12-19T10:46:15.246Z'
  - type: activity
    user: Agent
    date: '2026-12-19T10:46:15.911Z'
    comment: >-
      Guy picked "mix by size". PR 1724 open; in dev build; CI and review
      running.
    id: a-2026-12-19t10-46-15-911z
  - type: activity
    user: Agent
    date: '2026-12-19T11:13:20.567Z'
    comment: Updated implementation link.
    id: a-2026-12-19t11-13-20-567z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1724: PoE 2 with Chaos picked reads under 1c in exalts
      everywhere (text and coin prices, Loot tab, typing in the shown unit);
      Exalted Orb's own price stays chaos.
    date: '2026-12-19T11:13:21.259Z'
    completionComment: true
    id: c-2026-12-19t11-13-21-259z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-19T11:13:21.259Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-19T11:13:24.428Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.503Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1724'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** With Chaos picked in PoE 2, should prices under 1c show in ex (and 1 div+ in div), one rule everywhere?

Guy asked (2026-12-19) whether the Loot tab could show Small–Normal in ex and Normal+ in chaos. Recommendation: mix by size, not by step, the same rule app-wide.
