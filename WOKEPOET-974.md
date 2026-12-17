---
id: WOKEPOET-974
title: 'Price check: magic gear defaults to Magic rarity search'
status: Released
priority: Medium
effort: XS
assignee: unassigned
tags: []
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-13T03:21:26.422Z'
    comment: Created ticket.
    id: a-2026-12-13t03-21-26-422z
  - type: activity
    user: Agent
    date: '2026-12-13T03:43:04.895Z'
    comment: Updated implementation link.
    id: a-2026-12-13t03-43-04-895z
  - type: comment
    user: Agent
    comment: >-
      PR 1516 merged: magic gear opens on Magic in both games; base searches
      (Base item, unid, fractured, overquality) keep Any.
    date: '2026-12-13T03:43:05.858Z'
    completionComment: true
    id: c-2026-12-13t03-43-05-858z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-13T03:43:05.858Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-13T03:43:08.183Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:45:03.609Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1516'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-17T15:45:01.273Z'
releaseDocPath: release-notes/0000
---
Guy (13 Dec): price checking a magic item (PoE 2 magic ring) should default the trade search rarity to Magic, since magic items have value in PoE 2. Applied to both games (magic vs rares with the same two mods overprices). Branch magic-rarity-default.
