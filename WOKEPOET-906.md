---
id: WOKEPOET-906
title: Price range band (p10-p90) + one thin-market flag everywhere
status: Released
priority: Medium
effort: M
assignee: unassigned
tags:
  - price-check
  - market
  - divinetoll
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-03T02:13:37.539Z'
    comment: Created ticket.
    id: a-2026-12-03t02-13-37-539z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-03T02:15:16.079Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-03t02-15-16-079z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-03T02:15:16.079Z'
  - type: activity
    user: Event Horizon
    date: '2026-12-03T02:45:29.972Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-03t02-45-29-972z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-03T02:45:31.879Z'
  - type: activity
    user: Agent
    date: '2026-12-03T04:53:06.591Z'
    comment: Updated implementation link.
    id: a-2026-12-03t04-53-06-591z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1416. Price band bar under the price (Guy's pick B). One "!
      N listings" thin flag (not on "Not worth listing" items). The verdict's
      poe.ninja "!" matches the blend. The Market keeps master's gear rule, plus
      the PoE 2 volume rule. Tests: thin-market.test.ts (7),
      price-check-funnel.spec.ts.
    date: '2026-12-03T04:53:13.042Z'
    completionComment: true
    id: c-2026-12-03t04-53-13-042z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-03T04:53:13.042Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-03T04:53:18.436Z'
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
Price check and Market tracker show a low-to-high band (p10-p90 or similar) and the same thin-market flag everywhere. Both games.

Pick page: https://claude.ai/artifact/BsdC4veAHmsXuBwMgNu8yR (card 6, Adopt)
