---
id: WOKEPOET-808
title: 'PoE 2 price check: tier table and Ctrl+Space mod tiers from poe2db data'
status: Released
priority: None
effort: M
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-30T15:37:46.003Z'
    comment: Created ticket.
    id: a-2026-11-30t15-37-46-003z
  - type: activity
    user: Agent
    date: '2026-11-30T15:38:36.751Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1246 open, stacked on PR
      1240. Ctrl+Space provider registration waits for PR 1232.
    id: a-2026-11-30t15-38-36-751z
  - type: comment
    user: Agent
    comment: >-
      Merged as PR 1246 with green checks. PoE 2 tier hover and Min from tier
      use PoE 2 tiers; Ctrl+Space mod tier lookup live in PoE 2. Live in-game
      check pending on the dev build.
    date: '2026-11-30T16:31:39.361Z'
    completionComment: true
    id: c-2026-11-30t16-31-39-361z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T16:31:39.361Z'
  - type: comment
    user: Agent
    comment: >-
      PoE 2 price check tier hover and right-click Min from tier read PoE 2's
      own tiers; no PoE 1 bench line in PoE 2; Ctrl+Space mod tier lookup
      registered. Waystone/tablet tier tables not built (no waystone page;
      tablet mods single-tier).
    completionComment: true
    date: '2026-11-30T16:31:40.465Z'
    id: c-2026-11-30t16-31-40-465z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T16:31:46.810Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.886Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1246'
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
PoE 2 plan brief 11. Tier labels and roll ranges already come from the game's copy. This feeds PoE 2's own tiers (data/poe2/mod-tiers.json, WOKEPOET-806 / PR 1240) to the price check's tier hover and right-click "Min from tier", drops the PoE 1 bench line in PoE 2, and adds a Ctrl+Space mod tier lookup (search/poe2/mod-tiers.ts) to register in the PoE 2 provider list once PR 1232 merges. Branch poe2-tier-table, worktree wt\poe2-tier-labels.
