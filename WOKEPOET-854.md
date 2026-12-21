---
id: WOKEPOET-854
title: 'Score labels: points everywhere, rows add up to the total'
status: Released
priority: Low
effort: S
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-01T09:33:53.130Z'
    comment: Created ticket.
    id: a-2026-12-01t09-33-53-130z
  - type: activity
    user: Agent
    date: '2026-12-01T09:42:58.372Z'
    comment: 'PR https://github.com/guybnd/woke-poe-trade/pull/1338 open, CI running.'
    id: a-2026-12-01t09-42-58-372z
  - type: activity
    user: Agent
    date: '2026-12-01T09:47:05.759Z'
    comment: Updated implementation link.
    id: a-2026-12-01t09-47-05-759z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1338: score rows add up exactly to the Total (score card and
      Gear sample chips), and history shows Gear and flask values in points.
    date: '2026-12-01T09:47:07.856Z'
    completionComment: true
    id: c-2026-12-01t09-47-07-856z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-01T09:47:07.856Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T09:47:09.754Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.139Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1338'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR** Equipment scores show as points, but a few labels still use × and the rounded rows can miss the total by 1. Show points everywhere and round the rows so they add up exactly.

Guy asked (thread "Tools for path of exile 1", 2026-12-01). Engine stays multiplicative (points = 10·log2 ×, same thing). Currency ×bias stays: it scales chaos prices, not a score.
