---
id: WOKEPOET-917
title: 'Backlog (Maybe): keyboard search in tables'
status: Released
priority: Low
effort: None
assignee: unassigned
tags:
  - backlog
  - divinetoll
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-03T02:27:51.602Z'
    comment: Created ticket.
    id: a-2026-12-03t02-27-51-602z
  - type: status_change
    from: Todo
    to: Backlog
    user: Agent
    date: '2026-12-03T02:28:01.150Z'
  - type: status_change
    from: Backlog
    to: Todo
    user: Agent
    date: '2026-12-03T02:32:31.609Z'
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-03T02:33:06.418Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-03t02-33-06-418z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-03T02:33:06.418Z'
  - type: activity
    user: Event Horizon
    date: '2026-12-03T03:03:30.071Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-03t03-03-30-071z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-03T03:03:31.604Z'
  - type: activity
    user: Agent
    date: '2026-12-03T05:50:13.970Z'
    comment: Updated implementation link.
    id: a-2026-12-03t05-50-13-970z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1414. The same table keys now work in Market Prices and in
      Net worth Holdings/Sales/Listed: / to search (also on Shift layouts), ↑↓
      to move, Enter to open, Shift+←→ for the time window, Esc to leave. Keys
      never act on a hidden table or one in another window, and the Map tab gets
      none. Startup JS is 93 B under master. Tests: table-keys.test.ts (16),
      table-keys.spec.ts (3, PoE 1 + PoE 2), net-worth.spec Listed.
    date: '2026-12-03T05:50:19.276Z'
    completionComment: true
    id: c-2026-12-03t05-50-19-276z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-03T05:50:19.276Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-03T05:50:24.359Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.241Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1414'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Maybe. Type-to-search in the app's tables (keyboard filter).

Mock page: https://claude.ai/artifact/RcU9fjpwwjYSJGjH457Q95
