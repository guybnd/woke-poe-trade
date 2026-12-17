---
id: WOKEPOET-957
title: 'PoE 2: art for every item from the game''s files'
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-12T02:49:30.794Z'
    comment: Created ticket.
    id: a-2026-12-12t02-49-30-794z
  - type: activity
    user: Agent
    date: '2026-12-12T03:18:56.757Z'
    comment: Updated implementation link.
    id: a-2026-12-12t03-18-56-757z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1489: 778 PoE 2 items get art from the game's files (602
      PNGs), localArt checked against a shipped manifest, test fails if any item
      lacks art.
    date: '2026-12-12T03:18:57.813Z'
    completionComment: true
    id: c-2026-12-12t03-18-57-813z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-12T03:18:57.813Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-12T03:18:58.264Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:45:10.019Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1489'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-17T15:45:01.273Z'
releaseDocPath: release-notes/0000
---
> **TL;DR** 787 PoE 2 items (1.0 bases, skill gems like Shroud, uniques) had no icon. Pictures now come from the game's own files, shipped with the app, with a test that fails if any item lacks art.

PR: https://github.com/guybnd/woke-poe-trade/pull/1489
