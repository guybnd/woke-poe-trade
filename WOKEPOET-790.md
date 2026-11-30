---
id: WOKEPOET-790
title: 'Loot filter editor feels sluggish: performance pass'
status: In Progress
priority: None
effort: None
assignee: unassigned
tags:
  - perf
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-11-30T12:12:15.931Z'
    comment: Created ticket.
    id: a-2026-11-30t12-12-15-931z
  - type: activity
    user: Agent
    date: '2026-11-30T12:17:23.982Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1213 open, checks
      running.
    id: a-2026-11-30t12-17-23-982z
---
Profile the loot filter editor in the dev overlay over CDP (tab switches, sections, ruler, search typing, Alt+F card) and fix the main causes with before/after numbers. Branch perf/loot-editor.
