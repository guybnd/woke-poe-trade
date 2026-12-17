---
id: WOKEPOET-1005
title: >-
  PoE 2 loot filter: fold crafted-only items (Legacy runes,
  Runeforged/Runemastered uniques), keep them out of price moves
status: Released
priority: Medium
effort: M
assignee: unassigned
tags:
  - loot-filter
  - poe2
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-15T06:50:07.952Z'
    comment: Created ticket.
    id: a-2026-12-15t06-50-07-952z
  - type: activity
    user: Agent
    date: '2026-12-15T06:56:06.426Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1580 is open, branch
      crafted-only-folds. Local tests pass: crafted-only 7/7, loot-filter-port
      36/36, price-review/step-hold/section-icons 53. CI is running the full
      suites and the fake-game specs (PoE is open).
    id: a-2026-12-15t06-56-06-426z
  - type: activity
    user: Agent
    date: '2026-12-15T07:06:53.003Z'
    comment: Updated implementation link.
    id: a-2026-12-15t07-06-53-003z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR #1580 (squash c956d78). In PoE 2, Legacy runes and uniques
      on Runeforged/Runemastered bases now have sections of their own that start
      folded, and they never wait in price review (step-hold holdable). Tests:
      crafted-only.test.ts 7/7 and loot-filter-port 36/36; the new port test
      fails on master. Fake-game specs pass on PoE 2 (both sections) and PoE 1
      (no crafted section). CI is green.
    date: '2026-12-15T07:06:58.025Z'
    completionComment: true
    id: c-2026-12-15t07-06-58-025z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-15T07:06:58.025Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-15T07:06:58.498Z'
  - type: comment
    user: Agent
    comment: >-
      Follow-up shipped in https://github.com/guybnd/woke-poe-trade/pull/1583:
      crafted-only items no longer appear in any drops preview (the Loot tab
      pile and the Preview tab's Every step and Real piles). step-pile.test.ts
      has 7 passing tests, 2 of them new, and both new ones fail on master. The
      PoE 2 fake-game spec checks 4 piles per page. CI is green.
    date: '2026-12-15T07:29:23.111Z'
    selfAttested: true
    id: c-2026-12-15t07-29-23-111z
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:22.613Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1580'
needsAction: null
reviewState: null
version: '000'
releasedAt: '2026-12-17T15:44:36.116Z'
releaseDocPath: release-notes/000
---
> **TL;DR:** PoE 2 lists 63 "Legacy of …" runes and 273 Runeforged/Runemastered unique bases as rows of their own, and none of them can drop. Fold each set into a crafted group that starts closed and keep them out of the Prices tab's price moves.

Guy 2026-12-15: the Augments list is spammy with Legacy runes (made at Expedition from a unique's fragment), and Runeforged uniques usually don't drop, so their prices don't matter much.

- Legacy runes: icon `Expedition2/GameWarpRuneUniqueFragment`, 63 names.
- Runeforged/Runemastered bases: you get them by Runeforging a unique you already own (uses Verisium). poe.ninja prices them on their own lines.
- PoE 1: no change.
