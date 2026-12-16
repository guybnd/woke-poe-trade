---
id: WOKEPOET-1036
title: 'Strict+: hide plain flasks in maps from area 75 (PoE 1 + PoE 2)'
status: In Progress
priority: None
effort: S
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-16T14:35:41.981Z'
    comment: Created ticket.
    id: a-2026-12-16t14-35-41-981z
  - type: activity
    user: Agent
    date: '2026-12-16T14:38:27.082Z'
    comment: Updated implementation link.
    id: a-2026-12-16t14-38-27-082z
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1636'
---
> **TL;DR:** From Strict up, white and magic flasks, charms and tinctures under 20% quality hide from area level 75. Quality ones and uniques still show.

Guy 2026-12-17: "flasks show too common in maps in strict and even very strict. we should stop showing basic flasks past like level 75 and only show qualitied or special ones."

Cause: the rare-weights flask rules (flask-weights.ts) double a flask's score at item level 81+ (85+ in PoE 1). In high maps every drop is that item level, so even a plain Lesser Life Flask clears Strict's line. The own skeleton's plain-flask hide sits below them and never runs.

Fix: compileFlasks puts one Hide rule first for each set, from Strict (level 3): AreaLevel >= 75, Normal/Magic, Quality < 20. Anemic Flask (special base) is left out.
