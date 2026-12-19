---
id: WOKEPOET-1090
title: >-
  Ctrl+Space: search a game keyword, see its definition and everything that
  mentions it
status: In Progress
priority: Medium
effort: M
assignee: unassigned
tags:
  - feature
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-19T11:27:29.510Z'
    comment: Created ticket.
---
> **TL;DR:** Type a tooltip keyword ("onslaught") in Ctrl+Space: a card with the game's definition, then the uniques, mods, gems and passives that mention it. PoE 1 and PoE 2.

Guy, 19 Dec: "all the tooltiped keywords, we should be able to search the keyword, and show any item or something that mention them".

- Keyword data: `ui/tooltip/keywords.ts` (game files, both games).
- Matching goes by keyword id (all phrases), not words.
- Cap per group; common keywords (Hit, Damage) fold.
- Item rows keep item tooltips; fake-game spec for both games.
