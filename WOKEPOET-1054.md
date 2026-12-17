---
id: WOKEPOET-1054
title: 'Price check (PoE 2): Pale Sovereign''s Demand hides its Affinities'
status: Released
priority: Medium
effort: S
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-17T12:05:47.476Z'
    comment: Created ticket.
    id: a-2026-12-17t12-05-47-476z
  - type: activity
    user: Agent
    date: '2026-12-17T12:27:33.505Z'
    comment: Updated implementation link.
    id: a-2026-12-17t12-27-33-505z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR #1675: Pale Sovereign's Demand's Affinity lines now show and
      are ticked in the PoE 2 price check, and they reach the trade2 search. PoE
      1 is unchanged (tested). The PR also brings master's font-floor test back
      to green.
    date: '2026-12-17T12:27:38.409Z'
    completionComment: true
    id: c-2026-12-17t12-27-38-409z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-17T12:27:38.409Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-17T12:27:43.897Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:43:55.961Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1675'
needsAction: null
reviewState: null
version: '0'
releasedAt: '2026-12-17T15:43:55.610Z'
releaseDocPath: release-notes/0
---
> **TL;DR:** The PoE 2 unique Diamond rolls its own 3 Affinities, but the price check hid them as fixed lines (no number), so every copy searched the same. Fix: show and tick "Grants … Affinity" lines on PoE 2.

Cause: `hideNotVariableStat` in `create-stat-filters.ts` hides any unique line without a roll range (`filters.hide_const_roll`). The parser already reads the lines fine.

Branch `fix/pale-affinity-filters`, worktree `E:\Git\woke\wt\pale-affinity`.
