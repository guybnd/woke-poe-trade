---
id: WOKEPOET-797
title: PoE 2 Client.txt reader (F2)
status: Released
priority: None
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
    date: '2026-11-30T14:44:37.567Z'
    comment: Created ticket.
    id: a-2026-11-30t14-44-37-567z
  - type: activity
    user: Agent
    date: '2026-11-30T14:44:37.567Z'
    comment: Created as subtask of WOKEPOET-729.
    id: a-2026-11-30t14-44-37-567z
  - type: activity
    user: Agent
    date: '2026-11-30T15:01:13.886Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1238 open. Review done
      (no blockers, notes in poe2/client-log.md). Waiting on CI and on F1 PR
      1229 to merge, then rebase and merge.
    id: a-2026-11-30t15-01-13-886z
  - type: comment
    user: Agent
    comment: >-
      PR 1238 merged (ec8c3b533b): PoE 2 Client.txt reader behind the game
      check, catalogue in poe2/client-log.md.
    date: '2026-11-30T19:14:37.179Z'
    completionComment: true
    id: c-2026-11-30t19-14-37-179z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T19:14:37.179Z'
  - type: comment
    user: Agent
    comment: >-
      Merged as ec8c3b533b. Unverified lines (incoming whispers, trade wording,
      AFK autoreply, DND, joined/left, hideout/map ids) listed in
      poe2/client-log.md for a live 1.0 log.
    completionComment: true
    date: '2026-11-30T19:14:40.801Z'
    id: c-2026-11-30t19-14-40-801z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T19:14:42.393Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.729Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1238'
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
Wave 1 F2 of the PoE 2 plan. Catalogue PoE 2 Client.txt lines (zone, death, level, whispers/trade, AFK), PoE 2 line reader in renderer/src/web/woke/poe2/client-log.ts swapped into parseLogLine only in PoE 2, setup finder for PoE 2 (already game-aware on master; Mac fallback fixed). Branch poe2-log, worktree wt\poe2-log. Rebase on F1 game seam PR once it merges.
