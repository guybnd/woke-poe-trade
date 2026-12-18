---
id: WOKEPOET-1067
title: >-
  Loot filter: every mechanic looks like PoE 1's mechanic currency (edge, map
  icon, beam), both games
status: In Progress
priority: Medium
effort: M
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: Agent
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
needsAction: null
claim:
  holder: claude-code@guy-pc
  claimedAt: '2026-12-18T13:39:48.691Z'
  expiresAt: '2026-12-18T14:09:48.691Z'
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
