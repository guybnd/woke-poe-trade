---
id: WOKEPOET-737
title: Colour the whole Trade search mod row for Has / Not
status: In Progress
priority: None
effort: XS
assignee: unassigned
tags:
  - ui
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-11-29T05:31:59.212Z'
    comment: Created ticket.
    id: a-2026-11-29t05-31-59-212z
  - type: comment
    user: Agent
    comment: 'Waiting on Guy''s pick: https://claude.ai/artifact/SiJNGAHCpcYEJz3NGRrphG'
    date: '2026-11-29T05:32:03.262Z'
    selfAttested: true
    id: c-2026-11-29t05-32-03-262z
  - type: comment
    user: Agent
    comment: >-
      Guy picked B (tint + left edge). Plus: rare-only rows (Mirage, Delirium,
      Sentinel, Evocator…) keep gold text in every state, gold like in game, not
      lemon #ffff77. Mock v3 shows #e3b95a (a guess). Waiting on "build".
    date: '2026-11-29T05:35:43.440Z'
    selfAttested: true
    pin: true
    id: c-2026-11-29t05-35-43-440z
  - type: status_change
    from: Require Input
    to: In Progress
    user: Agent
    date: '2026-11-29T07:38:32.986Z'
needsAction: null
---
> **TL;DR:** In the map price check's Trade search mod list, a row set to Has or Not should be coloured as a whole row, not just its text/toggle. Mocks first; nothing built until Guy says build.

- Code: `renderer/src/web/woke/map-mods/MapModStrip.vue` (`.mod.has` / `.mod.not` styles, ~line 838).
- Mocks: https://claude.ai/artifact/SiJNGAHCpcYEJz3NGRrphG (A whole-row tint, B tint + left edge, C strong tint, D Not rows fade). Pick pending.
