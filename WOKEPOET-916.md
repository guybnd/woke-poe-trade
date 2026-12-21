---
id: WOKEPOET-916
title: 'Backlog (Maybe): gem corruption-target prices (21/20, 20/23)'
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
    date: '2026-12-03T02:27:50.054Z'
    comment: Created ticket.
    id: a-2026-12-03t02-27-50-054z
  - type: status_change
    from: Todo
    to: Backlog
    user: Agent
    date: '2026-12-03T02:28:00.536Z'
  - type: comment
    user: Agent
    comment: >-
      Guy (mock comment): gem check should use the small instant card like
      currency, with the corruption-target row; Space opens the full chart/price
      check. Mock: https://claude.ai/artifact/RcU9fjpwwjYSJGjH457Q95
    date: '2026-12-03T02:31:54.548Z'
    selfAttested: true
    id: c-2026-12-03t02-31-54-548z
  - type: status_change
    from: Backlog
    to: Todo
    user: Agent
    date: '2026-12-03T02:32:31.207Z'
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-03T02:33:05.178Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-03t02-33-05-178z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-03T02:33:05.178Z'
  - type: activity
    user: Event Horizon
    date: '2026-12-03T03:03:30.071Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-03t03-03-30-071z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-03T03:03:31.290Z'
  - type: activity
    user: Agent
    date: '2026-12-03T03:56:01.510Z'
    comment: Updated implementation link.
    id: a-2026-12-03t03-56-01-510z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1418. Gems get the instant poe.ninja card with
      corruption-target chips, and Space opens the full check. Gems below their
      own poe.ninja level row still open the window. PoE 2 is unchanged: lineage
      supports already got the card, and no targets show there. Tests:
      gem-corruption-targets.test.ts (13), gem-instant-card.spec.ts (4: 3 PoE 1,
      1 PoE 2).
    date: '2026-12-03T03:56:05.447Z'
    completionComment: true
    id: c-2026-12-03t03-56-05-447z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-03T03:56:05.447Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-03T03:56:09.475Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.315Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1418'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Maybe. On a gem price check, show the prices of the corruption outcomes (21/20, 20/23 etc.).

Mock page: https://claude.ai/artifact/RcU9fjpwwjYSJGjH457Q95
