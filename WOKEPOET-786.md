---
id: WOKEPOET-786
title: 'Runs: held 3.30 maps aren''t priced or matched to the stash key'
status: In Progress
priority: Medium
effort: S
assignee: unassigned
tags:
  - net-worth
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-11-30T11:23:34.527Z'
    comment: Created ticket.
---
Follow-up from PR 1207's review. The run hotkey parses "Map (Tier 16)" as base "Map" + tier 16, so it found no poe.ninja price (not held) and would key R:Map|T16, never the stash's R:<Boss> Map (Tier 16). Fix in stashLike + faustus isHeld (saleMods). Worktree wt\hold-boss-map, branch fix/hold-boss-map.
