---
id: WOKEPOET-1074
title: Typed price fields and Market tracker alerts kept in divines
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - feature
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-1071
history:
  - type: activity
    user: Agent
    date: '2026-12-19T04:56:38.330Z'
    comment: Created ticket.
    id: a-2026-12-19t04-56-38-330z
  - type: activity
    user: Agent
    date: '2026-12-19T04:56:38.330Z'
    comment: Created as subtask of WOKEPOET-1071.
    id: a-2026-12-19t04-56-38-330z
  - type: activity
    user: Agent
    date: '2026-12-19T06:42:44.552Z'
    comment: Updated implementation link.
    id: a-2026-12-19t06-42-44-552z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1715 (merged dba9828):

      - New shared typed-unit helper.

      - Market tracker alerts are kept in divines. Old ones are converted at the
      day's rate, so they read the same number. The Divine Orb's own alert stays
      in chaos.

      - Movers' lowest price resets to 0.03 div (move C).

      - Boss runs and Session analytics boxes type in the player's unit.

      The PoE 1-only typed fields come next, after WOKEPOET-1078.
    date: '2026-12-19T06:42:46.485Z'
    completionComment: true
    id: c-2026-12-19t06-42-46-485z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-19T06:42:46.485Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-19T06:42:49.171Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.598Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1715'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** Every price a player types (about 20 fields) is typed in their unit and kept in divines. Market tracker min price and above/below alerts reset to div defaults (move C). Boss runs, which is stored in chaos, gets converted.
