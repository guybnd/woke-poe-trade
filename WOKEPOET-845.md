---
id: WOKEPOET-845
title: 'Gear page slow: every click freezes the editor'
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-01T04:44:16.342Z'
    comment: Created ticket.
    id: a-2026-12-01t04-44-16-342z
  - type: activity
    user: Agent
    date: '2026-12-01T04:49:40.245Z'
    comment: Updated implementation link.
    id: a-2026-12-01t04-49-40-245z
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1327 (3d33c009): Loot tab compiles reused on Gear edits,
      idGroups kept, preview matching only what's shown. Checks green.
    date: '2026-12-01T04:55:15.453Z'
    completionComment: true
    id: c-2026-12-01t04-55-15-453z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-01T04:55:15.453Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T04:55:21.732Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.230Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1327'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Guy 2026-12-01: the filter editor's Gear page is really slow.

Profiled over CDP: one Gear click = one full filter rebuild (~0.7 s at normal priority, much more at Idle behind PoE) + page update (~0.5 s). Over half of the rebuild was recompiling the Loot tab's rules, which a Gear edit doesn't change; the page also matched every test drop against the filter twice per click.

Fix (branch gear-perf): reuse unchanged Loot tab compiles (main, gems, gold) by an input hash with per-call copies; keep idGroups between rebuilds; drops preview matches only the side shown and the drop in focus. Test filter-compile-kept.test.ts.
