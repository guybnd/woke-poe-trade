---
id: WOKEPOET-854
title: 'Score labels: points everywhere, rows add up to the total'
status: In Progress
priority: Low
effort: S
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: Agent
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
---
> **TL;DR** Equipment scores show as points, but a few labels still use × and the rounded rows can miss the total by 1. Show points everywhere and round the rows so they add up exactly.

Guy asked (thread "Tools for path of exile 1", 2026-12-01). Engine stays multiplicative (points = 10·log2 ×, same thing). Currency ×bias stays: it scales chaos prices, not a score.
