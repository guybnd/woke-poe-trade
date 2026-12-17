---
id: WOKEPOET-981
title: 'PoE 2 passive tree: draw the game''s node art like PoE 1'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-13T06:40:28.714Z'
    comment: Created ticket.
    id: a-2026-12-13t06-40-28-714z
  - type: activity
    user: Agent
    date: '2026-12-13T06:40:31.255Z'
    comment: Updated implementation link.
    id: a-2026-12-13t06-40-31-255z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1524 (merged): PoE 2 tree draws game icons, node frames,
      centre medallion and background from the 1.0 game files; weapon set rings
      kept; PoE 1 untouched.
    date: '2026-12-13T06:40:32.321Z'
    completionComment: true
    id: c-2026-12-13t06-40-32-321z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-13T06:40:32.321Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-13T06:40:34.957Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:45:01.594Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1524'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-17T15:45:01.273Z'
releaseDocPath: release-notes/0000
---
Guy (13 Dec): the PoE 2 tree in the builds window drew plain dots and lines; PoE 1 shows real node art. Built art from PoE 2 1.0 game files (build-poe2-tree-art.mjs + BC1/BC7 decoder), drawn by BuildTreePoe2.vue. PR https://github.com/guybnd/woke-poe-trade/pull/1524
