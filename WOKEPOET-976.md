---
id: WOKEPOET-976
title: 'Perf check: raise overlay heap budget to 30 MB'
status: Released
priority: None
effort: XS
assignee: unassigned
tags:
  - ci
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-13T05:02:30.770Z'
    comment: Created ticket.
    id: a-2026-12-13t05-02-30-770z
  - type: activity
    user: Agent
    date: '2026-12-13T05:11:21.613Z'
    comment: Updated implementation link.
    id: a-2026-12-13t05-11-21-613z
  - type: comment
    user: Agent
    comment: 'PR 1520 merged: memory.heap budget 30 MB, README notes why.'
    date: '2026-12-13T05:11:22.442Z'
    completionComment: true
    id: c-2026-12-13t05-11-22-442z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-13T05:11:22.442Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-13T05:11:25.029Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:45:02.786Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1520'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-17T15:45:01.273Z'
releaseDocPath: release-notes/0000
---
Heap read 25 MB on every master run (budget 25); PR 1511's master push failed at 25.1 MB. Guy approved raising to 30 MB (thread, 2026-12-13). PR: https://github.com/guybnd/woke-poe-trade/pull/1520
