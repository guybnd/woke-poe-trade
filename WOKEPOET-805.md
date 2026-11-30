---
id: WOKEPOET-805
title: PoE 2 sales from trade2 history (brief 10)
status: In Progress
priority: None
effort: M
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: Agent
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
---
Read /api/trade2/history in PoE 2 into its own sales file, show it in PoE 2 (home picked on the mock), chaos/divine via poe2 ninja, feed Ctrl+Space "my sales of X". Same 100-sale cap and rate limits. Worktree wt\poe2-sales, on top of the game seam (PR 1229).

Mock: https://claude.ai/artifact/T9XWjZ3NdGRhK7eW9ATjhq
