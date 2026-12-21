---
id: WOKEPOET-737
title: Colour the whole Trade search mod row for Has / Not
status: Released
priority: None
effort: XS
assignee: unassigned
tags:
  - ui
createdBy: Agent
updatedBy: You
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
  - type: comment
    user: Agent
    comment: >-
      PR 1144 merged: pick B rows, gold rare-only text, Ok-mod dim fix from
      review. CI green.
    date: '2026-11-29T07:44:34.374Z'
    completionComment: true
    id: c-2026-11-29t07-44-34-374z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-29T07:44:34.374Z'
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1144 (pick B): Has/Not rows tinted with a green/red left edge,
      Not struck through; rare-only mods keep gold text in every state.
    completionComment: true
    date: '2026-11-29T07:44:49.335Z'
    id: c-2026-11-29t07-44-49-335z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-29T07:44:50.213Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.902Z'
needsAction: null
reviewState: approved
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1144'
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
> **TL;DR:** In the map price check's Trade search mod list, a row set to Has or Not should be coloured as a whole row, not just its text/toggle. Mocks first; nothing built until Guy says build.

- Code: `renderer/src/web/woke/map-mods/MapModStrip.vue` (`.mod.has` / `.mod.not` styles, ~line 838).
- Mocks: https://claude.ai/artifact/SiJNGAHCpcYEJz3NGRrphG (A whole-row tint, B tint + left edge, C strong tint, D Not rows fade). Pick pending.
