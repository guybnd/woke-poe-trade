---
id: WOKEPOET-495
title: Overflow gate in CI
status: Released
priority: None
effort: None
assignee: unassigned
tags: []
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-491
history:
  - type: activity
    user: Agent
    date: '2026-11-23T03:00:47.424Z'
    comment: Created ticket.
    id: a-2026-11-23t03-00-47-424z
  - type: activity
    user: Agent
    date: '2026-11-23T03:00:47.424Z'
    comment: Created as subtask of WOKEPOET-491.
    id: a-2026-11-23t03-00-47-424z
  - type: activity
    user: Agent
    date: '2026-11-23T06:51:42.236Z'
    comment: >-
      Gate code merged in PR 792 (67cfde5b) but it is switched off in CI until
      its baseline is built there. A follow-up PR will turn it on; keep this
      ticket open until then.
    id: a-2026-11-23t06-51-42-236z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-01T16:31:19.520Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-01t16-31-19-520z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-01T16:31:19.520Z'
  - type: activity
    user: Event Horizon
    date: '2026-12-01T17:01:21.938Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-01t17-01-21-938z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-01T17:01:22.045Z'
  - type: activity
    user: Agent
    date: '2026-12-01T17:54:32.685Z'
    comment: Updated implementation link.
    id: a-2026-12-01t17-54-32-685z
  - type: comment
    user: Agent
    comment: >-
      Gate on in CI (PR 1371): GitHub-hosted fake-game jobs only. Baseline = 72
      keys from 5 full Linux runs (5th added nothing). Widgets opened mid-test
      keyed by type (data-wm-type), state classes left out of keys. Master run
      46706937631 green with it on.
    date: '2026-12-01T17:54:37.168Z'
    completionComment: true
    id: c-2026-12-01t17-54-37-168z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-01T17:54:37.168Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T17:54:41.902Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.731Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1371'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Fail CI when the layout audit finds overflow or clipped text.
