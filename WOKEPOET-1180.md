---
id: WOKEPOET-1180
title: 'Native design 2: one "played now" value for game, league and rates'
status: Backlog
priority: None
effort: M
assignee: unassigned
tags: []
createdBy: Claude (connector)
updatedBy: Claude (connector)
type: chore
history:
  - type: activity
    user: Claude (connector)
    date: '2026-12-24T15:05:25.898Z'
    comment: Created ticket.
---
> Filed by Claude through the connector. The user did not write this text.

Part of epic WOKEPOET-1150.

**Now:** which game and league is played is kept separately in setup, the host, the overlay, the game's key reader, the price book, unidentified prices and more. Each has to be told by hand. Two faults found in the 24 Dec review came from this: the unidentified price check was never told the league, and one game's keys were shown for the other.

**Wanted:** one immutable value (game, league, league start, rates) made in one place and handed to whatever needs it. Stores use it as part of their key, so an answer for another game or league can't be shown.

**Done when:** no store has its own `set_league` or game flag, and a test that switches PoE 1, PoE 2 and back sees no value of the other game.
