---
id: WOKEPOET-1026
title: 'Loot tab: tune the PoE 2 exceptional-unique multipliers'
status: Released
priority: Medium
effort: M
assignee: unassigned
tags: []
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-16T12:06:10.357Z'
    comment: Created ticket.
    id: a-2026-12-16t12-06-10-357z
  - type: activity
    user: Agent
    date: '2026-12-16T12:09:05.633Z'
    comment: Updated implementation link.
    id: a-2026-12-16t12-09-05-633z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR #1628: PoE 2 Uniques page has a box per exceptional kind
      (twice corrupted, extra socket, quality 28/25/23/21%+), saved as
      currency.exceptional (1-500), used by the filter biggest first, undo to
      built-in, What's new Show me flashes the boxes. Tests:
      poe2/exceptional-rows.test.ts (3), fake-game
      loot-filter-exceptional.spec.ts (PoE 2 set/keep/undo, Show me; PoE 1 no
      boxes). CI green.
    date: '2026-12-16T12:30:11.343Z'
    completionComment: true
    id: c-2026-12-16t12-30-11-343z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-16T12:30:11.343Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-16T12:30:12.936Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:06.627Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1628'
needsAction: null
reviewState: null
version: '0'
releasedAt: '2026-12-17T15:43:55.610Z'
releaseDocPath: release-notes/0
---
> **TL;DR:** Rows under PoE 2's Uniques page to change each exceptional-unique multiplier (twice corrupted ×50, extra socket ×25, quality ×20/12/8/5), saved in the profile and used by the filter. Follows WOKEPOET-1025.
