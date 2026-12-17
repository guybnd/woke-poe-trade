---
id: WOKEPOET-1011
title: >-
  PoE 2 weights: Extra socket skips corrupted, weights on and PoE 2 defaults for
  everyone, migrations once
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - bug
  - loot-filter
  - poe2
createdBy: Agent
updatedBy: Guy
parentId: WOKEPOET-1008
history:
  - type: activity
    user: Agent
    date: '2026-12-15T07:33:41.495Z'
    comment: Created ticket.
    id: a-2026-12-15t07-33-41-495z
  - type: activity
    user: Agent
    date: '2026-12-15T07:33:41.495Z'
    comment: Created as subtask of WOKEPOET-1008.
    id: a-2026-12-15t07-33-41-495z
  - type: activity
    user: Agent
    date: '2026-12-15T08:19:11.764Z'
    comment: Updated implementation link.
    id: a-2026-12-15t08-19-11-764z
  - type: comment
    user: Agent
    comment: >-
      Shipped in #1592: Extra socket pin and edge need Corrupted False; Rare
      weights on for new filters in both games; v11 moves PoE 2 rows still at
      PoE 1's defaults to PoE 2's (once, PoE 2 only); restored copies (timeline,
      Undo, profiles, share codes) skip the one-time v9/v10 switches; Score
      card, rank strip and Gear tab use the multipliers at the current
      Strictness. Tests: poe2-extra-socket 9, poe2-weights-fixes 11 (8 fail on
      master), new fake-game spec (PoE 2 cases fail on master). PoE 1 filter
      byte-identical. Choices to confirm: profiles saved before v9 now keep
      weights off when switched to; a PoE 2 row set by hand to exactly PoE 1's
      default is moved by v11.
    date: '2026-12-15T08:19:14.654Z'
    completionComment: true
    id: c-2026-12-15t08-19-14-654z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-15T08:19:14.654Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-15T08:19:15.112Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:20.577Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1592'
needsAction: null
reviewState: null
version: '000'
releasedAt: '2026-12-17T15:44:36.116Z'
releaseDocPath: release-notes/000
---
> **TL;DR:** Extra socket now shows corrupted gear; new PoE 2 players get Rare weights off while saved PoE 2 configs keep PoE 1's numbers; old snapshots re-run migrations; the score card counts a Large penalty the filter dropped.

Findings 2, 3, 4, 16, 17 in `E:\Git\woke\scratch\bughunt-1215\findings.md` (group B).
