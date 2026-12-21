---
id: WOKEPOET-1065
title: 'Runeshape scan: price Uncut Skill Gem (Level N) rewards (PoE 2)'
status: Released
priority: None
effort: XS
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-18T13:31:32.011Z'
    comment: Created ticket.
    id: a-2026-12-18t13-31-32-011z
  - type: activity
    user: Agent
    date: '2026-12-18T13:33:27.362Z'
    comment: Updated implementation link.
    id: a-2026-12-18t13-33-27-362z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1697: the Runeshape scan names "Uncut Skill Gem (Level N)"
      rewards with their level, so they get their poe.ninja price chip and rune
      names. PoE 2 and PoE 1 tests pass.
    date: '2026-12-18T13:38:33.819Z'
    completionComment: true
    id: c-2026-12-18t13-38-33-819z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-18T13:38:33.819Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-18T13:38:41.642Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.747Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1697'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** The Runeshape scan showed no price for "Uncut Skill Gem (Level 19)" rewards. The read dropped the level, so it never matched the table's leveled name, which is also the name poe.ninja prices.

Fix: `rewardOf` / `lookupCombination` look up the leveled name first (`combosForRead` in runes.ts). Tests: `renderer/test/woke/poe2/runeshape-uncut-price.test.ts`.
