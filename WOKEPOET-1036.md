---
id: WOKEPOET-1036
title: 'Strict+: hide plain flasks in maps from area 75 (PoE 1 + PoE 2)'
status: Released
priority: None
effort: S
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: Guy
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
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR #1636 (merged dd12581832): from Strict, white/magic flasks,
      tinctures and charms under 20% quality hide from area 75 in PoE 1 and PoE
      2. Tests per game, PoE 1 corpus re-accepted (106 utility flasks),
      NeverSink gap budget +98.
    date: '2026-12-16T15:04:37.429Z'
    completionComment: true
    id: c-2026-12-16t15-04-37-429z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-16T15:04:37.429Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-16T15:04:38.961Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:04.233Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1636'
needsAction: null
reviewState: null
version: '0'
releasedAt: '2026-12-17T15:43:55.610Z'
releaseDocPath: release-notes/0
---
> **TL;DR:** From Strict up, white and magic flasks, charms and tinctures under 20% quality hide from area level 75. Quality ones and uniques still show.

Guy 2026-12-17: "flasks show too common in maps in strict and even very strict. we should stop showing basic flasks past like level 75 and only show qualitied or special ones."

Cause: the rare-weights flask rules (flask-weights.ts) double a flask's score at item level 81+ (85+ in PoE 1). In high maps every drop is that item level, so even a plain Lesser Life Flask clears Strict's line. The own skeleton's plain-flask hide sits below them and never runs.

Fix: compileFlasks puts one Hide rule first for each set, from Strict (level 3): AreaLevel >= 75, Normal/Magic, Quality < 20. Anemic Flask (special base) is left out.
