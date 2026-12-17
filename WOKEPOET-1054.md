---
id: WOKEPOET-1054
title: 'Price check (PoE 2): Pale Sovereign''s Demand hides its Affinities'
status: In Progress
priority: Medium
effort: S
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-17T12:05:47.476Z'
    comment: Created ticket.
---
> **TL;DR:** The PoE 2 unique Diamond rolls its own 3 Affinities, but the price check hid them as fixed lines (no number), so every copy searched the same. Fix: show and tick "Grants … Affinity" lines on PoE 2.

Cause: `hideNotVariableStat` in `create-stat-filters.ts` hides any unique line without a roll range (`filters.hide_const_roll`). The parser already reads the lines fine.

Branch `fix/pale-affinity-filters`, worktree `E:\Git\woke\wt\pale-affinity`.
