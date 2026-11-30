---
id: WOKEPOET-783
title: >-
  Net worth: conqueror, Elder guardian and Valdo maps from the map tab go
  unpriced
status: In Progress
priority: High
effort: S
assignee: unassigned
tags:
  - net-worth
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-11-30T10:42:57.114Z'
    comment: Created ticket.
    id: a-2026-11-30t10-42-57-114z
  - type: activity
    user: Agent
    date: '2026-11-30T10:43:29.454Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1207 open; adversarial
      review and CI running.
    id: a-2026-11-30t10-43-29-454z
---
After PR 1202 the map tab's special sections are read in full (268 maps in Guy's Covens cache), but only Nightmare and Shaper Guardian maps were priced. 3.30 maps come as rare "Map (Tier 16)" with no Map Tier and the boss only in a mod line, so isRolledMap rejected them. Fix: price by poe.ninja's per-boss row ("Drox Map (Tier 16)"), plain rare T16 by "Map (Tier 16)", Valdo Maps as one unpriced row (no poe.ninja row), BASELINE_V5 so the key change isn't booked as profit. Worktree wt\map-tab-specials-fix, branch fix/map-tab-specials.
