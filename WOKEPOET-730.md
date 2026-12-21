---
id: WOKEPOET-730
title: 'PoE2 1: game switch (detect game, PoE2 folders, hide PoE1-only tools)'
status: Released
priority: High
effort: M
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-729
history:
  - type: activity
    user: Agent
    date: '2026-11-29T01:10:59.657Z'
    comment: Created ticket.
    id: a-2026-11-29t01-10-59-657z
  - type: activity
    user: Agent
    date: '2026-11-29T01:10:59.657Z'
    comment: Created as subtask of WOKEPOET-729.
    id: a-2026-11-29t01-10-59-657z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-11-29T01:11:21.127Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-11-29t01-11-21-127z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-11-29T01:11:21.127Z'
  - type: comment
    user: Agent
    comment: >-
      **Game switch done, PR
      https://github.com/guybnd/woke-poe-trade/pull/1131.** Settings › Install
      Game choice (experimental rows), PoE 1 default. Main picks game at start
      (main/src/woke/game.ts): window title, Client.txt,
      poe2_production_Config.ini, filter folder follow it; auto restarts for the
      other game. Renderer limitModules hides all but regex-library in PoE 2
      (renderer/src/web/woke/game.ts). Local checks pass; adversarial review
      fixes in 2nd commit. Not tested against a real PoE 2 install. No docs
      needed beyond release note.
    date: '2026-11-29T01:31:31.869Z'
    completionComment: true
    id: c-2026-11-29t01-31-31-869z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-29T01:31:31.869Z'
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1131: experimental PoE1/PoE2/Auto game switch; PoE2 paths and
      window; non-ported tools hidden in PoE2. Release note added; no other docs
      needed.
    completionComment: true
    date: '2026-11-29T03:37:05.646Z'
    id: c-2026-11-29t03-37-05-646z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-29T03:37:06.168Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:06.006Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1131'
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
Guy's picks: one app + game switch (A), 0.5 now (B). Auto-detect running game, no prompt; Settings PoE1/PoE2 choice. PoE2 log/config/filter folders. PoE1-only modules hidden in PoE2. PoE2 data never loads in PoE1.
