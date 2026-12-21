---
id: WOKEPOET-900
title: PoE 2 Ctrl+Space gem and currency text from the game's own files
status: Released
priority: None
effort: M
assignee: unassigned
tags:
  - poe2
  - data
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-03T01:57:48.624Z'
    comment: Created ticket.
    id: a-2026-12-03t01-57-48-624z
  - type: activity
    user: Agent
    date: '2026-12-03T02:02:31.971Z'
    comment: Updated implementation link.
    id: a-2026-12-03t02-02-31-971z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1406: the PoE 2 Ctrl+Space gem and currency text now comes
      from the game's tables, with the wiki's extra lines carried over. It adds
      55 gems and 61 stackables. Open: the new tags and levels still need
      checking against a live tooltip.
    date: '2026-12-03T02:02:32.113Z'
    completionComment: true
    id: c-2026-12-03t02-02-32-113z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-03T02:02:32.113Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-03T02:02:32.262Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.424Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1406'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
item-text.json built from the game's tables (scripts/game-data/poe2-item-text.mjs), wiki extras carried over; wiki build only with --item-text. PR https://github.com/guybnd/woke-poe-trade/pull/1406.
