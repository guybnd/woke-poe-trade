---
id: WOKEPOET-805
title: PoE 2 sales from trade2 history (brief 10)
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
    date: '2026-11-30T14:55:23.449Z'
    comment: Created ticket.
    id: a-2026-11-30t14-55-23-449z
  - type: activity
    user: Agent
    date: '2026-11-30T14:58:04.110Z'
    comment: >-
      Mock posted for Guy's picks (home + chaos/divine):
      https://claude.ai/artifact/T9XWjZ3NdGRhK7eW9ATjhq. Main side done in
      wt\poe2-sales (887d1053c3): trade2 history URL by game, hideout reads
      follow the sales league. Ctrl+Space provider will plug into
      search/poe2/registry.ts (poe2-ctrlspace-lookup) reusing lookups/sales.ts
      once that merges.
    id: a-2026-11-30t14-58-04-110z
  - type: activity
    user: Agent
    date: '2026-11-30T15:25:46.545Z'
    comment: >-
      Picks C (Net worth = sales only in PoE 2) + B (div/chaos switch) built. PR
      https://github.com/guybnd/woke-poe-trade/pull/1244 (base game-seam, rebase
      after 1229). Review done + fixed. Left: Ctrl+Space provider after 1232,
      live check in PoE 2 via dev build owner, merge.
    pin: true
    id: a-2026-11-30t15-25-46-545z
  - type: comment
    user: Agent
    comment: >-
      PR 1244 merged (6ce055ad2d). PoE 2 sales: trade2 history, Net worth
      sales-only in PoE 2 with div/chaos switch, Ctrl+Space provider. Live check
      in PoE 2 parked on Guy's morning list.
    date: '2026-11-30T19:14:41.100Z'
    completionComment: true
    id: c-2026-11-30t19-14-41-100z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T19:14:41.100Z'
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1244: PoE 2 reads /api/trade2/history into its own file; Net
      worth in PoE 2 is sales only (pick C) with a div/chaos switch (pick B);
      Ctrl+Space "sold"/"my sales of X" via the PoE 2 provider registry. Live
      check in PoE 2 is on Guy's morning list.
    completionComment: true
    date: '2026-11-30T19:14:44.162Z'
    id: c-2026-11-30t19-14-44-162z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T19:14:45.134Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.712Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1244'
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
Read /api/trade2/history in PoE 2 into its own sales file, show it in PoE 2 (home picked on the mock), chaos/divine via poe2 ninja, feed Ctrl+Space "my sales of X". Same 100-sale cap and rate limits. Worktree wt\poe2-sales, on top of the game seam (PR 1229).

Mock: https://claude.ai/artifact/T9XWjZ3NdGRhK7eW9ATjhq
