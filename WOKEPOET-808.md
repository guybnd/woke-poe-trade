---
id: WOKEPOET-808
title: 'PoE 2 price check: tier table and Ctrl+Space mod tiers from poe2db data'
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
    date: '2026-11-30T15:37:46.003Z'
    comment: Created ticket.
---
PoE 2 plan brief 11. Tier labels and roll ranges already come from the game's copy. This feeds PoE 2's own tiers (data/poe2/mod-tiers.json, WOKEPOET-806 / PR 1240) to the price check's tier hover and right-click "Min from tier", drops the PoE 1 bench line in PoE 2, and adds a Ctrl+Space mod tier lookup (search/poe2/mod-tiers.ts) to register in the PoE 2 provider list once PR 1232 merges. Branch poe2-tier-table, worktree wt\poe2-tier-labels.
