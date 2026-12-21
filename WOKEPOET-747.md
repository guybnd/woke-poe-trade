---
id: WOKEPOET-747
title: Blurry step names on Classic fills (Alt+F ruler)
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - bug
  - loot-filter
  - ui
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-29T09:34:30.813Z'
    comment: Created ticket.
    id: a-2026-11-29t09-34-30-813z
  - type: comment
    user: Agent
    comment: 'PR 1149 merged, CI green, reviewed.'
    date: '2026-11-29T09:34:45.706Z'
    completionComment: true
    id: c-2026-11-29t09-34-45-706z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-29T09:34:45.706Z'
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1149: filled step names drop the inherited panel text shadow.
      Separate reviewer found 3 more spots, fixed; CI green.
    completionComment: true
    date: '2026-11-29T09:34:48.604Z'
    id: c-2026-11-29t09-34-48-604z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-29T09:34:49.518Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.849Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1149'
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
Guy's screenshot: Normal/Decent/Big/Tink on the Alt+F card's ruler look smeared. Cause: the panel's text shadow (0 1px 1px #000 + 3px glow, ui/poe-content.css) inherited under dark text on the light Classic fills (PR 1147). Fix: text-shadow none on filled step names (CurrencyCard seg + stepCss, OverlayLayer .drawn, Jewels/Loot/Flasks pills, ScoreRuler seg).
