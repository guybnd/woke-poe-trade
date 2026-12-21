---
id: WOKEPOET-912
title: >-
  Price history: last league's price as faint dashed line (aligned by league
  day)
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
    date: '2026-12-03T02:27:42.971Z'
    comment: Created ticket.
    id: a-2026-12-03t02-27-42-971z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-03T02:33:03.471Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-03t02-33-03-471z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-03T02:33:03.471Z'
  - type: activity
    user: Event Horizon
    date: '2026-12-03T03:03:30.071Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-03t03-03-30-071z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-03T03:03:30.705Z'
  - type: activity
    user: Agent
    date: '2026-12-03T04:03:04.781Z'
    comment: Updated implementation link.
    id: a-2026-12-03t04-03-04-781z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1413. The League chart draws last league's price as a dashed
      line, in chaos (Guy's pick), aligned by league day, with "day N" at the
      right edge. It also fixes poe.ninja ids for items with "/" (gems like
      4/23c, Redeemer/Warlord bases), which mends those poe.ninja links in both
      games. PoE 2 gets no line and makes no request. Tests:
      price-last-league.test.ts (30), price-history-last-league.spec.ts (2).
    date: '2026-12-03T04:03:07.588Z'
    completionComment: true
    id: c-2026-12-03t04-03-07-588z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-03T04:03:07.588Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-03T04:03:10.239Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.315Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1413'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Adopt (round 2). Price history shows last league's price for the same item as a faint dashed line aligned by league day. PoE 1 first. Build waits for the coordinator to relay Guy's mock pick.

Mock page: https://claude.ai/artifact/RcU9fjpwwjYSJGjH457Q95
