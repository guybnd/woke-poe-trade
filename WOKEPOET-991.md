---
id: WOKEPOET-991
title: >-
  Loot filter: prices reach the file by themselves + optional Review price moves
  (both games)
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - loot-filter
  - poe2
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-14T15:31:15.587Z'
    comment: Created ticket.
    id: a-2026-12-14t15-31-15-587z
  - type: activity
    user: Agent
    date: '2026-12-14T15:31:17.928Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1558 open (branch
      poe2-filter-live, worktree wt\poe2-filter-live). Waiting on adversarial
      review + CI.
    id: a-2026-12-14t15-31-17-928z
  - type: activity
    user: Agent
    date: '2026-12-14T15:49:19.963Z'
    comment: Updated implementation link.
    id: a-2026-12-14t15-49-19-963z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1558. The PoE 2 own filter now writes price moves
      automatically: safety-net and loot saves follow the market, with a 10-min
      price keepalive. Both games get an optional Prices tab with Review mode
      (Apply/Keep each move); Automatic stays the default.
    date: '2026-12-14T15:49:23.059Z'
    completionComment: true
    id: c-2026-12-14t15-49-23-059z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-14T15:49:23.059Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-14T15:49:25.012Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:28.181Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1558'
needsAction: null
reviewState: null
version: '000'
releasedAt: '2026-12-17T15:44:36.116Z'
releaseDocPath: release-notes/000
---
> **TL;DR:** PoE 2 filter prices only reached the game on Save. Fixed in both games (Loot steps + PoE 2 net), and added Guy's optional Review price moves (Prices tab, Apply/Keep). PR 1558.

Guy (14 Dec): "do the prices not update dynamically for the loot filter like poe1" and wanted the old approve/delay list back as an optional mode.
