---
id: WOKEPOET-954
title: Alt+W does nothing on items the data doesn't know (PoE 2 1.0)
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - bug
  - poe2
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-12T02:19:03.455Z'
    comment: Created ticket.
    id: a-2026-12-12t02-19-03-455z
  - type: activity
    user: Agent
    date: '2026-12-12T02:37:44.909Z'
    comment: Updated implementation link.
    id: a-2026-12-12t02-37-44-909z
  - type: comment
    user: Agent
    comment: >-
      Shipped PR 1487: lookup keys fall back to the copy's name for items the
      data doesn't know; toast when no page. Merged.
    date: '2026-12-12T02:37:47.661Z'
    completionComment: true
    id: c-2026-12-12t02-37-47-661z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-12T02:37:47.661Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-12T02:37:49.863Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:45:10.565Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1487'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-17T15:45:01.273Z'
releaseDocPath: release-notes/0000
---
Wiki/poedb/CoE keys silently returned to the game when parseClipboard failed (item.unknown on new 1.0 items). Fix: name-plate fallback (namePlateItem). PR https://github.com/guybnd/woke-poe-trade/pull/1487
