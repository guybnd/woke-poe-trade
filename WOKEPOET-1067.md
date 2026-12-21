---
id: WOKEPOET-1067
title: >-
  Loot filter: every mechanic looks like PoE 1's mechanic currency (edge, map
  icon, beam), both games
status: Released
priority: Medium
effort: M
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-18T13:39:47.040Z'
    comment: Created ticket.
    id: a-2026-12-18t13-39-47-040z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-18T13:39:48.691Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-18t13-39-48-691z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-18T13:39:48.691Z'
  - type: activity
    user: Agent
    date: '2026-12-18T13:44:15.503Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1698 opened; CI running.
      Before/after label shots on the pick page
      (https://claude.ai/artifact/PTNq4DWWTCVaixvewwueYN, "Built").
    id: a-2026-12-18t13-44-15-503z
  - type: activity
    user: Agent
    date: '2026-12-18T13:54:15.381Z'
    comment: Updated implementation link.
    id: a-2026-12-18t13-54-15-381z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1698 (merged). In both games, every mechanic now looks like
      PoE 1's mechanic currency: PoE 2 league currency uses the currency ladder
      with its colour on the edge. On Classic, mechanic currency map icons and
      beams take the mechanic's colour. League items get a full-colour edge and
      gold text on Big. Abyss bones take the Abyss jewel green and Liquid
      emotions orchid purple. Tests: filter-mechanic-colours (5),
      filter-icon-shapes (3), filter-currency-weights (28) pass, and the new
      test fails on master. Not checked in the game itself.
    date: '2026-12-18T13:54:28.150Z'
    completionComment: true
    id: c-2026-12-18t13-54-28-150z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-18T13:54:28.150Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-18T13:54:31.478Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.746Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1698'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** Abyss bones and other league loot have edges so pale they read as white. Build Guy's picks: each mechanic's colour goes on the label edge, the map icon and the beam, the way PoE 1's mechanic currency already works, in PoE 1 and PoE 2.

Pick page: https://claude.ai/artifact/PTNq4DWWTCVaixvewwueYN (picks made 2026-12-18)

## Picks to build (Classic palette, `currency-weights.ts` `currencyLook` / `catColour`)
- **poe2cur A:** the PoE 2 league currency sections (`LEAGUE_CURRENCY2`: forge2, alloys2, verisium2, exped2, abyss2, emotions2, catalysts2, splinters2, wombgifts2) drop their tinted ground. They take the currency ladder with the section colour on the edge, as PoE 1's currency sections do. The map icon and beam stay in the section colour.
- **poe1icons A:** PoE 1 currency sections take their own `CAT_LOOK` icon colour on Classic (map icon and beam), not the yellow `CLASS_ICON.currency`. The shape stays Circle.
- **leagueitems A:** league items (`league` kind, PoE 1 and PoE 2) put the section colour at full strength on the edge on every step. Today it is mixed 50% toward white.
- **leaguebig B:** league items on the Big step get gold text (255,214,90) on `tintDark(c,70)`, with the section colour on the edge.
- **abyss2 A:** text (150,215,120), icon Green (the PoE 1 Abyss jewel colour).
- **emotions2:** orchid (215,120,255), icon Purple.

## Done when
- The tests check one section in each game: a PoE 2 bone and emotion, a PoE 1 essence, and a league item in each game.
- The PR has before and after shots of the labels.
