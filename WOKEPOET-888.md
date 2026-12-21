---
id: WOKEPOET-888
title: 'Launch-day mode: read game data from local Steam installs'
status: Released
priority: None
effort: M
assignee: unassigned
tags:
  - data
  - poe2
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-880
history:
  - type: activity
    user: Agent
    date: '2026-12-02T12:24:44.020Z'
    comment: Created ticket.
    id: a-2026-12-02t12-24-44-020z
  - type: activity
    user: Agent
    date: '2026-12-02T12:24:44.020Z'
    comment: Created as subtask of WOKEPOET-880.
    id: a-2026-12-02t12-24-44-020z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-02T16:30:30.818Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-02t16-30-30-818z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-02T16:30:30.818Z'
  - type: activity
    user: Agent
    date: '2026-12-02T16:56:52.805Z'
    comment: Updated implementation link.
    id: a-2026-12-02t16-56-52-805z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1396. GAME_DATA_SOURCE=steam (or openGame(game, {steam:
      true})) makes the data builds read the Steam installs on F:. Each install
      is labelled with the live patch from GGG's patch server once its index
      matches the CDN's. compare-sources.mjs found Steam and CDN identical for
      PoE 1 3.30.0.6 and PoE 2 0.5.5.10, and the PoE 1 dump was byte-identical.
      Still open: this hasn't run on a real patch day, and the dat-schema can
      still lag a patch.
    date: '2026-12-02T16:56:56.875Z'
    completionComment: true
    id: c-2026-12-02t16-56-56-875z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-02T16:56:56.875Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-02T16:56:58.581Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.556Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1396'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Owner: thread "Audit licences and plan dropping the fork".

A launch-day mode for the game-data extractor that reads the local Steam installs on F: (PoE 1 and PoE 2) instead of the patch CDN, so data can be rebuilt the moment a patch is installed.
