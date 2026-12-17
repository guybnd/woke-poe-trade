---
id: WOKEPOET-998
title: 'Prices tab: two-line rows, small step labels, ×N change, week line and art'
status: Released
priority: Medium
effort: None
assignee: unassigned
tags:
  - loot-filter
  - ui
createdBy: Agent
updatedBy: Guy
parentId: WOKEPOET-996
history:
  - type: activity
    user: Agent
    date: '2026-12-15T02:21:36.633Z'
    comment: Created ticket.
    id: a-2026-12-15t02-21-36-633z
  - type: activity
    user: Agent
    date: '2026-12-15T02:21:36.633Z'
    comment: Created as subtask of WOKEPOET-996.
    id: a-2026-12-15t02-21-36-633z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-15T04:23:12.982Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-15t04-23-12-982z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-15T04:23:12.982Z'
  - type: activity
    user: Event Horizon
    date: '2026-12-15T04:53:47.459Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-15t04-53-47-459z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-15T04:53:47.464Z'
  - type: activity
    user: Agent
    date: '2026-12-15T05:08:09.134Z'
    comment: Updated implementation link.
    id: a-2026-12-15t05-08-09-134z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1566 (merged). Rows are two lines: name and section on top;
      under it, on fixed columns, step labels named Small/Normal/Decent/Big/Tink
      in their real drop look (64px, hover shows the full labels), old → new
      price, ×N from 3x or %, a 7-day line or "no week" (an averaged unique base
      draws its top unique's line), 30px art. Proof:
      filter-price-review-polish.test.ts (2 new tests), price-review.spec.ts PoE
      1 + PoE 2 with line-up checks. Mock vs build:
      https://claude.ai/artifact/DQxxTRM3HmvveCuoior46R
    date: '2026-12-15T05:08:14.167Z'
    completionComment: true
    id: c-2026-12-15t05-08-14-167z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-15T05:08:14.167Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-15T05:08:15.750Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:25.562Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1566'
reviewState: null
version: '000'
releasedAt: '2026-12-17T15:44:36.116Z'
releaseDocPath: release-notes/000
---
> **TL;DR:** Picks row=B, label=A, change=A, trend=A. Two lines per row (name on top, step labels, prices and change under it, with line 2 on a fixed grid so prices still line up), small labels in the step's real look with the step's name, ×N past 3x and % below, a 7-day line on every row or "no week", 30px full-colour art.

Mocks: sections 2 B, 3 A, 5 A, 8 A of https://claude.ai/artifact/KUeNEEvEYF9HkrPitsnSgt. Both games.
