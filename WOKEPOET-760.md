---
id: WOKEPOET-760
title: 'Loot filter: lime text for item level 86 rares, teal Decent ground'
status: Released
priority: Medium
effort: S
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-29T13:40:41.394Z'
    comment: Created ticket.
    id: a-2026-11-29t13-40-41-394z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-11-29T13:40:45.335Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-11-29t13-40-45-335z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-11-29T13:40:45.336Z'
  - type: comment
    user: Agent
    comment: >-
      PR 1170 merged (8bb44fd8). Guy picked the look in the project thread;
      checks green, independent review found no real bugs.
    date: '2026-11-29T13:57:53.057Z'
    completionComment: true
    id: c-2026-11-29t13-57-53-057z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-29T13:57:53.057Z'
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1170: Item level 86 text row (lime), teal Decent ground,
      WEIGHTS_V 5 migration, Legend row, What's new and release note.
    completionComment: true
    date: '2026-11-29T13:58:03.507Z'
    id: c-2026-11-29t13-58-03-507z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-29T13:58:04.692Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.517Z'
needsAction: null
reviewState: approved
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1170'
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
Guy's pick (2026-11-29, pick page https://claude.ai/artifact/BiWk5XmbxWcvMnbbXFLTwU): option G plus a teal Decent ground.

- New Text colour look row "Item level 86": rares at item level 86+ show lime text (190,255,0), first in the text list (only the valuable exotic Tink look above). Rank is readable from the base name; 86 isn't. +2 Continue rules.
- Rare weights Decent ground 0,75,30 -> deep teal 0,58,72 (lime reads better, no longer looks like special gear). 0 rules; gear score only.
- Settings migration so saved looks get the new row.
