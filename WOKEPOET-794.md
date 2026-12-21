---
id: WOKEPOET-794
title: >-
  Loot filter: new filter file fails to load in game ("Failed to load Item
  Filter")
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-30T14:17:51.631Z'
    comment: Created ticket.
    id: a-2026-11-30t14-17-51-631z
  - type: comment
    user: Agent
    comment: >-
      PR 1220 merged: new filter file while PoE runs → toast to refresh the
      game's filter list, then Reload now, instead of a failing /itemfilter.
    date: '2026-11-30T14:18:06.029Z'
    completionComment: true
    id: c-2026-11-30t14-18-06-029z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T14:18:06.029Z'
  - type: comment
    user: Agent
    comment: Merged PR 1220 (8b36219). Wrong lead PR 1217 closed.
    completionComment: true
    date: '2026-11-30T14:18:15.689Z'
    id: c-2026-11-30t14-18-15-689z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T14:18:18.744Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.085Z'
needsAction: null
reviewState: approved
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1220'
swimlane: null
diffSummary:
  - file: release-next-notes.md
    additions: 1
    deletions: 0
  - file: renderer/src/web/woke/loot-filter/CurrencyCard.vue
    additions: 3
    deletions: 2
  - file: renderer/src/web/woke/loot-filter/currency-weights.ts
    additions: 83
    deletions: 17
  - file: renderer/src/web/woke/loot-filter/unique-classes.ts
    additions: 8
    deletions: 2
  - file: renderer/test/woke/filter-loot-special-rolls.test.ts
    additions: 45
    deletions: 6
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR** PoE only lists filter files it saw at start-up or on its filter-list refresh. A new filter + Save + reload typed /itemfilter for a file the game couldn't see. Now the app says to refresh the list, then Reload now.

Repro (Guy): create new filter, set Uber plus, Save + reload → green "Failed to load Item Filter: Test Filter (woke)". Content was valid: byte copies of working filters failed under new names and loaded after the refresh. Fix: PR 1220.
