---
id: WOKEPOET-1085
title: >-
  Price check: a failure while building rows shows the error box, not the
  previous item
status: Done
priority: Medium
effort: S
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-19T09:55:51.611Z'
    comment: Created ticket.
    id: a-2026-12-19t09-55-51-611z
  - type: activity
    user: Agent
    date: '2026-12-19T09:55:53.557Z'
    comment: Updated implementation link.
    id: a-2026-12-19t09-55-53-557z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1719 (36ffb85c0): row-build throws show the error box with
      the item's text (PoE 1 + PoE 2 fake-game spec, 3/3 incl. first-mount);
      error box text wraps (before/after snaps).
    date: '2026-12-19T09:55:54.911Z'
    completionComment: true
    id: c-2026-12-19t09-55-54-911z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-19T09:55:54.911Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-19T09:56:05.068Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1719'
needsAction: null
reviewState: null
---
> **TL;DR:** Follow-up to WOKEPOET-1081. Any throw while the price check builds an item's rows now shows the error box with the item's text, instead of silently keeping the previous item.

Shipped in PR 1719: try/catch around CheckedItem's item setup, a stand-in preset for first-mount failures, a `[ui]` log line, and the error box's item text now wraps.
