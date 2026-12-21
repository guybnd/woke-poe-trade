---
id: WOKEPOET-902
title: >-
  Price check: listing funnel line ("Used 14 of 40 listings: 18 price-fixers, 8
  stale left out")
status: Released
priority: Medium
effort: S
assignee: unassigned
tags:
  - price-check
  - divinetoll
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-03T02:13:28.191Z'
    comment: Created ticket.
    id: a-2026-12-03t02-13-28-191z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-03T02:15:14.475Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-03t02-15-14-475z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-03T02:15:14.475Z'
  - type: activity
    user: Event Horizon
    date: '2026-12-03T02:45:29.972Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-03t02-45-29-972z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-03T02:45:30.626Z'
  - type: activity
    user: Agent
    date: '2026-12-03T04:53:06.320Z'
    comment: Updated implementation link.
    id: a-2026-12-03t04-53-06-320z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1416. The price check verdict says how many listings it used
      and why the rest were left out (keyboard reachable). Both games. Tests:
      listing-funnel.test.ts (12), price-check-funnel.spec.ts (6, PoE 1 + PoE
      2).
    date: '2026-12-03T04:53:11.233Z'
    completionComment: true
    id: c-2026-12-03t04-53-11-233z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-03T04:53:11.233Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-03T04:53:17.899Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.273Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1416'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Under the price check verdict, say how many listings were used and why the rest were dropped; hover lists each dropped reason. We already drop these, just say so. Both games.

Pick page: https://claude.ai/artifact/BsdC4veAHmsXuBwMgNu8yR (card 2, Adopt)
