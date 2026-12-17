---
id: WOKEPOET-1051
title: 'Look: PoE 2 opens in the PoE 2 window art; art pick per game'
status: Released
priority: None
effort: S
assignee: unassigned
tags: []
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-17T10:04:27.432Z'
    comment: Created ticket.
    id: a-2026-12-17t10-04-27-432z
  - type: activity
    user: Agent
    date: '2026-12-17T10:23:37.759Z'
    comment: Updated implementation link.
    id: a-2026-12-17t10-23-37-759z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1669: PoE 2 starts in the PoE 2 window art; each game keeps
      its own art pick (woke.uiArt / woke.uiArt.poe2), migrated once. Tests:
      ui-art-game.test.ts 4/4; full CI incl. PoE 2 fake-game specs green.
    date: '2026-12-17T10:23:39.063Z'
    completionComment: true
    id: c-2026-12-17t10-23-39-063z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-17T10:23:39.063Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-17T10:23:41.381Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:43:57.405Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1669'
needsAction: null
reviewState: null
version: '0'
releasedAt: '2026-12-17T15:43:55.610Z'
releaseDocPath: release-notes/0
---
> **TL;DR:** In PoE 2, Woke now starts in the PoE 2 look instead of PoE 1's. Each game remembers its own look pick.

PR: https://github.com/guybnd/woke-poe-trade/pull/1669 (branch poe2-default-look).
