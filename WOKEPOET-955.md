---
id: WOKEPOET-955
title: Campaign guide moves on when going back to a zone
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-12T02:31:25.884Z'
    comment: Created ticket.
    id: a-2026-12-12t02-31-25-884z
  - type: activity
    user: Agent
    date: '2026-12-12T02:38:45.933Z'
    comment: Updated implementation link.
    id: a-2026-12-12t02-38-45-933z
  - type: comment
    user: Agent
    comment: >-
      PR 1488 merged: going back to a zone (death, waypoint back, portal home
      and back in) no longer moves the Campaign guide on, in both games.
    date: '2026-12-12T02:43:21.492Z'
    completionComment: true
    id: c-2026-12-12t02-43-21-492z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-12T02:43:21.492Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-12T02:43:23.374Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:45:10.298Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1488'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-17T15:45:01.273Z'
releaseDocPath: release-notes/0000
---
> **TL;DR** Going back to a zone (waypoint back, death, portal home mid-zone and back in) moved the campaign guide forward. Fix in both games; branch campaign-revisit.

Guy's PoE 2 1.0 log (12 Dec): a portal home from Ogham Manor floor 1 jumped to "Hooded One: Vastiri Outskirts" (Act 2) and going back in left it there; a death in the Grelwood jumped to its later "Break the 3 runic seals"; a trip back to Freythorn skipped Ogham Village.

Fix: advanceOnEnter's town no-skip guard now covers any zone the route already passed; a town trip from a zone is undone by going back into that zone.
