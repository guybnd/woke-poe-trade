---
id: WOKEPOET-1019
title: 'Craft: layout round, uniques and 1.0 corruption; overlay cursor'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - craft
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-16T05:19:45.108Z'
    comment: Created ticket.
    id: a-2026-12-16t05-19-45-108z
  - type: activity
    user: Agent
    date: '2026-12-16T05:19:47.112Z'
    comment: Updated implementation link.
    id: a-2026-12-16t05-19-47-112z
  - type: comment
    user: Agent
    comment: >-
      Merged:

      - #1609: Craft layout round.

      - #1612: overlay cursor.

      - #1613: uniques, the PoE 2 Vaal outcomes per class, the Architect's Orb
      and Twice Corrupted.


      Tests in both games: `craft-unique.test.ts` 10, and craft-sim plus
      craft-engine 50. Each PR's Proof lists its fake-game specs. Dev now runs
      master.
    date: '2026-12-16T05:19:49.103Z'
    completionComment: true
    id: c-2026-12-16t05-19-49-103z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-16T05:19:49.104Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-16T05:19:49.554Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:09.744Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1613'
needsAction: null
reviewState: null
version: '0'
releasedAt: '2026-12-17T15:43:55.610Z'
releaseDocPath: release-notes/0
---
> **TL;DR:** The Craft window got framed panels and chips, undo keys, search, folds, pool share, bones on low levels and a cleaner Well. Alt + V now opens uniques, with Divine, the 1.0 Vaal outcomes and the Architect's Orb. The overlay got its own game-style cursor.

- PR #1609: Craft layout round.
- PR #1613: uniques; PoE 2 Vaal outcomes per class; Architect's Orb; Twice Corrupted.
- PR #1612: the overlay cursor.

Not built yet:
- Headhunter's and Strugglescream's special corruptions;
- the Vaal Cultivation Orb and the Orbs of Sacrifice;
- spotting a copied item that is already twice corrupted.
