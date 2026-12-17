---
id: WOKEPOET-1009
title: >-
  Price review: doubt lookup finds poe.ninja rows, one doubt rule, PoE 2 week
  unit
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - bug
  - loot-filter
  - prices
createdBy: Agent
updatedBy: Guy
parentId: WOKEPOET-1008
history:
  - type: activity
    user: Agent
    date: '2026-12-15T07:33:36.042Z'
    comment: Created ticket.
    id: a-2026-12-15t07-33-36-042z
  - type: activity
    user: Agent
    date: '2026-12-15T07:33:36.042Z'
    comment: Created as subtask of WOKEPOET-1008.
    id: a-2026-12-15t07-33-36-042z
  - type: activity
    user: Agent
    date: '2026-12-15T07:51:37.747Z'
    comment: Updated implementation link.
    id: a-2026-12-15t07-51-37-747z
  - type: comment
    user: Agent
    comment: >-
      Shipped in #1587: findRowByName finds plain rows (PoE 1
      currency/cards/uniques, PoE 2 exchange), never a runic copy; tab and build
      share one doubt rule; doubt gets category and league days; PoE 2 week line
      in exalts. 11 new tests on real poe.ninja fixtures, 10 fail on master.
      Note: PoE 2 exchange items under 0.05 div now count as thin (14 of 33
      lines in the 1.0 fixtures), so more 3-day holds.
    date: '2026-12-15T07:51:39.871Z'
    completionComment: true
    id: c-2026-12-15t07-51-39-871z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-15T07:51:39.871Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-15T07:51:40.274Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:21.513Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1587'
needsAction: null
reviewState: null
version: '000'
releasedAt: '2026-12-17T15:44:36.116Z'
releaseDocPath: release-notes/000
---
> **TL;DR:** The price-move doubt check almost never finds an item's poe.ninja row, so thin markets and spikes move straight through. Fix the lookup, use one doubt rule for the tab and the build, and fix the PoE 2 week line unit.

Findings 1, 11, 12, 13 in `E:\Git\woke\scratch\bughunt-1215\findings.md` (group A1).
