---
id: WOKEPOET-798
title: PoE 2 game seam (F1)
status: Released
priority: None
effort: S
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-30T14:45:20.477Z'
    comment: Created ticket.
    id: a-2026-11-30t14-45-20-477z
  - type: activity
    user: Agent
    date: '2026-11-30T14:49:13.155Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1229 open (stacked on
      1222). Review clean; CI running.
    id: a-2026-11-30t14-49-13-155z
  - type: status_change
    from: In Progress
    to: Done
    user: Agent
    date: '2026-11-30T16:38:57.658Z'
  - type: activity
    user: Agent
    date: '2026-11-30T16:39:05.779Z'
    comment: Updated implementation link.
    id: a-2026-11-30t16-39-05-779z
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.886Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1229'
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Wave 1 brief F1 of the PoE 2 plan. Tools declare `games` on ModuleDef (missing = PoE 1 only), renderer game profile (game-profile.ts), eslint rule against static imports of poe2/ code, per-game disk stores (`<name>-poe2` folders for market, sessions, trades, net worth). Branch game-seam, based on PR 1222.
