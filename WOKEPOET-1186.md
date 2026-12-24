---
id: WOKEPOET-1186
title: >-
  Native design 8: checked messages between pages and app, and data tables per
  game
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
    date: '2026-12-24T15:05:30.976Z'
    comment: Created ticket.
---
> Filed by Claude through the connector. The user did not write this text.

Part of epic WOKEPOET-1150. Lowest value of the design tickets: much of the first part goes away as windows are ported.

**Now:** messages from the web pages are loose JSON, and some are recognised by searching for a piece of text in them. Tooltip tables are loaded once for the whole program, and a failed read is remembered until the app restarts.

**Wanted:** one list of message types that both sides are checked against, with unknown ones logged. Tables belong to the loaded game's data set, so they are dropped with it and a failed read is tried again.

**Done when:** no message is recognised by text search, a test sends every message type today's pages use, and switching games frees the other game's tables.
