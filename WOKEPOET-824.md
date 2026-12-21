---
id: WOKEPOET-824
title: 'PoE 2: pins, item hover and per-game stores (feature map Build picks)'
status: Released
priority: Medium
effort: None
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-01T00:35:00.390Z'
    comment: Created ticket.
    id: a-2026-12-01t00-35-00-390z
  - type: comment
    user: Agent
    comment: >-
      PR 1291 merged (fb2ab1c): Net worth docs per game, PoE 2 left-out sales
      carried over, atlas pin PoE 1 only, item hover each/per notes in exalts.
    date: '2026-12-01T00:51:50.287Z'
    completionComment: true
    id: c-2026-12-01t00-51-50-287z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-01T00:51:50.287Z'
  - type: comment
    user: Agent
    comment: Merged as PR 1291.
    date: '2026-12-01T00:51:57.021Z'
    completionComment: true
    id: c-2026-12-01t00-51-57-021z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T00:51:57.021Z'
  - type: activity
    user: Agent
    date: '2026-12-01T00:52:02.967Z'
    comment: Updated implementation link.
    id: a-2026-12-01t00-52-02-967z
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.506Z'
needsAction: null
reviewState: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1291'
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Feature map rows app-pob-pin, app-game-item-tooltip, background-trade-log stores (Guy picked Build). Audit result: PoB pin and main-side stores (trade log, sessions, market, death recap, sales) were already per game. Fixed: Net worth docs per game (Ctrl+Space/Session story/Net worth read PoE 1 Standard in PoE 2 Standard), atlas-tree pin hidden outside PoE 1, item hover each/per notes in exalts. Branch poe2-pins-stores.
