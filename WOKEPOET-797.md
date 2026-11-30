---
id: WOKEPOET-797
title: PoE 2 Client.txt reader (F2)
status: In Progress
priority: None
effort: M
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: Agent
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
---
Wave 1 F2 of the PoE 2 plan. Catalogue PoE 2 Client.txt lines (zone, death, level, whispers/trade, AFK), PoE 2 line reader in renderer/src/web/woke/poe2/client-log.ts swapped into parseLogLine only in PoE 2, setup finder for PoE 2 (already game-aware on master; Mac fallback fixed). Branch poe2-log, worktree wt\poe2-log. Rebase on F1 game seam PR once it merges.
