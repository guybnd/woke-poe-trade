---
id: WOKEPOET-1090
title: >-
  Ctrl+Space: search a game keyword, see its definition and everything that
  mentions it
status: Released
priority: Medium
effort: M
assignee: unassigned
tags:
  - feature
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-19T11:27:29.510Z'
    comment: Created ticket.
    id: a-2026-12-19t11-27-29-510z
  - type: activity
    user: Agent
    date: '2026-12-19T12:09:14.127Z'
    comment: Updated implementation link.
    id: a-2026-12-19t12-09-14-127z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1726: typing a tooltip keyword in Ctrl+Space ("onslaught",
      "blinded", "freeze") shows the game's definition and what mentions it. PoE
      1 lists uniques, mods, passives and keywords; PoE 2 also lists gems,
      currency and runes. Proof: 11 unit tests on real data from both games,
      plus a fake-game spec for each game. Open: PoE 1 lists no gems, and
      nothing was checked in the real game.
    date: '2026-12-19T12:09:17.297Z'
    completionComment: true
    id: c-2026-12-19t12-09-17-297z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-19T12:09:17.297Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-19T12:09:18.993Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.475Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1726'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** Type a tooltip keyword ("onslaught") in Ctrl+Space: a card with the game's definition, then the uniques, mods, gems and passives that mention it. PoE 1 and PoE 2.

Guy, 19 Dec: "all the tooltiped keywords, we should be able to search the keyword, and show any item or something that mention them".

- Keyword data: `ui/tooltip/keywords.ts` (game files, both games).
- Matching goes by keyword id (all phrases), not words.
- Cap per group; common keywords (Hit, Damage) fold.
- Item rows keep item tooltips; fake-game spec for both games.
