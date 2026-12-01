---
id: WOKEPOET-495
title: Overflow gate in CI
status: In Progress
priority: None
effort: None
assignee: unassigned
tags: []
createdBy: Agent
updatedBy: claude-code@guy-pc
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
needsAction: null
claim:
  holder: claude-code@guy-pc
  claimedAt: '2026-12-01T16:31:19.520Z'
  expiresAt: '2026-12-01T17:01:19.520Z'
---
Fail CI when the layout audit finds overflow or clipped text.
