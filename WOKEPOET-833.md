---
id: WOKEPOET-833
title: 'PoE 2: Trial of Chaos keys and Barya price check / danger'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-01T01:03:31.360Z'
    comment: Created ticket.
    id: a-2026-12-01t01-03-31-360z
  - type: comment
    user: Agent
    comment: 'PR 1302 merged: PoE 2 trial guide.'
    date: '2026-12-01T02:48:07.295Z'
    completionComment: true
    id: c-2026-12-01t02-48-07-295z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-01T02:48:07.295Z'
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1302: PoE 2 Ctrl+Space trial guide (Trial of Chaos modifiers,
      Sekhemas afflictions, danger ratings). Guy's B (own ratings, Trials tab)
      is a follow-up PR.
    completionComment: true
    date: '2026-12-01T02:48:07.693Z'
    id: c-2026-12-01t02-48-07-693z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T02:48:10.300Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.369Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1302'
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
Price check and danger rating for Inscribed Ultimatums and Djinn Barya trial mods. Feature map idea-trial-of-chaos-keys (Build). Note: Inscribed Ultimatum item text carries no trial mods; in-progress Test of X Barya carries Minor Afflictions and Pacts.
