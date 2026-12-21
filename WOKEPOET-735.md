---
id: WOKEPOET-735
title: 'PoE2 6: PoB features with PoB for PoE2'
status: Released
priority: Medium
effort: L
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-729
history:
  - type: activity
    user: Agent
    date: '2026-11-29T01:11:05.802Z'
    comment: Created ticket.
    id: a-2026-11-29t01-11-05-802z
  - type: activity
    user: Agent
    date: '2026-11-29T01:11:05.802Z'
    comment: Created as subtask of WOKEPOET-729.
    id: a-2026-11-29t01-11-05-802z
  - type: activity
    user: claude-code@GUY-PC poe2-pob
    date: '2026-11-30T18:11:39.703Z'
    comment: Claimed by claude-code@GUY-PC poe2-pob
    id: a-2026-11-30t18-11-39-703z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@GUY-PC poe2-pob
    date: '2026-11-30T18:11:39.703Z'
  - type: activity
    user: Agent
    date: '2026-11-30T18:18:25.293Z'
    comment: >-
      Built (branch poe2-pob, on top of poe2-tree / PR 1235): PoE 2 PoB
      folder/exe/pob2/Settings root, per-game settings, PoE 2 tree panel, pins,
      Ctrl+Space. Pick page (A built):
      https://claude.ai/artifact/9Dfd1LQ5gewPKMNHLCQN1B
    id: a-2026-11-30t18-18-25-293z
  - type: activity
    user: Event Horizon
    date: '2026-11-30T19:09:33.494Z'
    comment: Claim by claude-code@GUY-PC poe2-pob expired (no heartbeat for 30 min)
    id: a-2026-11-30t19-09-33-494z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-11-30T19:09:33.499Z'
  - type: activity
    user: claude-code@GUY-PC poe2-pob
    date: '2026-11-30T20:06:15.113Z'
    comment: Claimed by claude-code@GUY-PC poe2-pob
    id: a-2026-11-30t20-06-15-113z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@GUY-PC poe2-pob
    date: '2026-11-30T20:06:15.113Z'
  - type: activity
    user: Event Horizon
    date: '2026-11-30T20:36:33.950Z'
    comment: Claim by claude-code@GUY-PC poe2-pob expired (no heartbeat for 30 min)
    id: a-2026-11-30t20-36-33-950z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-11-30T20:36:34.326Z'
  - type: activity
    user: claude-code@GUY-PC poe2-pob
    date: '2026-11-30T21:11:13.255Z'
    comment: Claimed by claude-code@GUY-PC poe2-pob
    id: a-2026-11-30t21-11-13-255z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@GUY-PC poe2-pob
    date: '2026-11-30T21:11:13.255Z'
  - type: activity
    user: Event Horizon
    date: '2026-11-30T21:42:34.344Z'
    comment: Claim by claude-code@GUY-PC poe2-pob expired (no heartbeat for 30 min)
    id: a-2026-11-30t21-42-34-344z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-11-30T21:42:34.532Z'
  - type: comment
    user: Agent
    comment: >-
      Merged in PR 1271 (230a06ad1e). PoB builds work in PoE 2: folder, format,
      tree, pins, Ctrl+Space. Picks pending on
      https://claude.ai/artifact/9Dfd1LQ5gewPKMNHLCQN1B
    date: '2026-11-30T22:11:27.796Z'
    completionComment: true
    id: c-2026-11-30t22-11-27-796z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-11-30T22:11:27.796Z'
  - type: comment
    user: Agent
    comment: >-
      PoB builds in PoE 2 merged (PR 1271): PoE 2's PoB folder, exe, pob2 links
      and build format; per-game PoB settings; tree panel on PoE 2's tree; PoE 2
      pins; Ctrl+Space build and skill lookups. Picks pending:
      https://claude.ai/artifact/9Dfd1LQ5gewPKMNHLCQN1B
    completionComment: true
    date: '2026-11-30T22:11:32.168Z'
    id: c-2026-11-30t22-11-32-168z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T22:11:32.983Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.585Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1271'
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

