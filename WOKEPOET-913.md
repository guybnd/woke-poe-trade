---
id: WOKEPOET-913
title: 'Market tracker: Market map tiles (size = traded value, colour = 24h change)'
status: Released
priority: Medium
effort: M
assignee: unassigned
tags:
  - market
  - divinetoll
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-03T02:27:44.913Z'
    comment: Created ticket.
    id: a-2026-12-03t02-27-44-913z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-03T02:33:04.707Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-03t02-33-04-707z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-03T02:33:04.708Z'
  - type: activity
    user: Event Horizon
    date: '2026-12-03T03:03:30.071Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-03t03-03-30-071z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-03T03:03:31.041Z'
  - type: activity
    user: Agent
    date: '2026-12-03T04:48:17.740Z'
    comment: Updated implementation link.
    id: a-2026-12-03t04-48-17-740z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1419. The Market has a Map tab: a treemap of value traded
      per day, coloured by 24h change, with a Traded/Uniques switch. Uniques map
      sized by listed value (Guy's pick). Works in both games. Reads only while
      the tab is open and the overlay is in front; failed categories are retried
      on their own, and it backs off on 429. Tests: market-map.test.ts (26),
      market-map.spec.ts (5, both games).
    date: '2026-12-03T04:48:23.223Z'
    completionComment: true
    id: c-2026-12-03t04-48-23-223z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-03T04:48:23.223Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-03T04:48:28.042Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.274Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1419'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Adopt (round 2). Treemap-style Market map in Market tracker: tile size = traded value, colour = 24h change. Build waits for the coordinator to relay Guy's mock pick.

Mock page: https://claude.ai/artifact/RcU9fjpwwjYSJGjH457Q95
