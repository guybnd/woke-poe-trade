---
id: WOKEPOET-903
title: 'Charts: patch marks on Price history + Market tracker'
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
    date: '2026-12-03T02:13:30.641Z'
    comment: Created ticket.
    id: a-2026-12-03t02-13-30-641z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-03T02:15:14.873Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-03t02-15-14-873z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-03T02:15:14.874Z'
  - type: activity
    user: Event Horizon
    date: '2026-12-03T02:45:29.972Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-03t02-45-29-972z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-03T02:45:30.919Z'
  - type: activity
    user: Agent
    date: '2026-12-03T03:49:09.357Z'
    comment: Updated implementation link.
    id: a-2026-12-03t03-49-09-357z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1411 (squash a575d5b). Patch marks are on the price charts
      in both games, from a hand-kept patches.json, with Client.txt "seen"
      versions as the fallback. Sparkline marks are placed by real time, and you
      can hover below the line. Tests: patch-marks.test.ts (20 pass),
      chart-patch-marks.spec.ts (3 pass: PoE 1 Prices, PoE 1 history, PoE 2 seen
      0.5.9).
    date: '2026-12-03T03:49:13.604Z'
    completionComment: true
    id: c-2026-12-03t03-49-13-604z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-03T03:49:13.604Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-03T03:49:16.082Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.316Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1411'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Thin mark at each patch on Price history and Market tracker charts; hover shows patch number. Patch times from GGG patch-notes forum posts (first party; check robots/ToS, cache, ship a seed list). Client.txt version change only as offline fallback labelled "seen". Both games.

Pick page: https://claude.ai/artifact/BsdC4veAHmsXuBwMgNu8yR (card 3, Adopt)
