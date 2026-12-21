---
id: WOKEPOET-858
title: 'Sticky steps: items change step only after a lasting price move'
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
    date: '2026-12-01T09:53:11.156Z'
    comment: Created ticket.
    id: a-2026-12-01t09-53-11-156z
  - type: activity
    user: Agent
    date: '2026-12-01T09:53:11.156Z'
    comment: Created as subtask of WOKEPOET-856.
    id: a-2026-12-01t09-53-11-156z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-01T09:55:34.713Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-01t09-55-34-713z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-01T09:55:34.713Z'
  - type: activity
    user: Agent
    date: '2026-12-01T10:21:57.951Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1343 open. Held-mark pick
      page: https://claude.ai/artifact/DmkzPPeYdMqTYMV62uLpUs (A built).
    id: a-2026-12-01t10-21-57-951z
  - type: activity
    user: Event Horizon
    date: '2026-12-01T10:28:17.607Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-01t10-28-17-607z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-01T10:28:17.619Z'
  - type: activity
    user: Agent
    date: '2026-12-01T10:57:41.174Z'
    comment: Updated implementation link.
    id: a-2026-12-01t10-57-41-174z
  - type: comment
    user: Agent
    comment: >-
      Shipped PR 1343: sticky steps for our own PoE 1 filter. Priced items keep
      their step until the price clears the line by 20% up / 50% down for 24h;
      held prices saved per league in woke-docs/loot-filter/step-hold.json; Loot
      tab marks held prices (pick page DmkzPPeYdMqTYMV62uLpUs, A built, pick
      pending). PoE 2 filter untouched.
    date: '2026-12-01T10:57:48.991Z'
    completionComment: true
    id: c-2026-12-01t10-57-48-991z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-01T10:57:48.991Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T10:57:51.518Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.055Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1343'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR** Guy picked A: a price-driven item moves step only after its price clears the step boundary by 20% up or 50% down and holds about a day. Check first what economy.ts / thin-hold already do; reuse, don't duplicate.
