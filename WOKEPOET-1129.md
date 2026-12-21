---
id: WOKEPOET-1129
title: 'Trade offer bubble times out after 1 min, unseen offers leave ! on trade icon'
status: Released
priority: None
effort: S
assignee: unassigned
tags:
  - trade
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-20T05:29:36.642Z'
    comment: Created ticket.
    id: a-2026-12-20t05-29-36-642z
  - type: activity
    user: Agent
    date: '2026-12-20T05:43:21.748Z'
    comment: Updated implementation link.
    id: a-2026-12-20t05-43-21-748z
  - type: comment
    user: Agent
    comment: >-
      Shipped PR 1766: bubble 1 min default, "!" badge for unseen offers, PoE 1
      + PoE 2 e2e.
    date: '2026-12-20T05:43:22.910Z'
    completionComment: true
    id: c-2026-12-20t05-43-22-910z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-20T05:43:22.910Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-20T05:43:23.336Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.040Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1766'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Guy (20 Dec): kept dismissing trade offers to clear the toolbar bubble. Bubble now goes after 1 min (new default); an offer not looked at leaves a "!" on the trade icon until the card is opened. PR https://github.com/guybnd/woke-poe-trade/pull/1766
