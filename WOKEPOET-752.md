---
id: WOKEPOET-752
title: 'Loot filter: hideouts (area level 1) skip the levelling floors'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-29T11:39:03.544Z'
    comment: Created ticket.
    id: a-2026-11-29t11-39-03-544z
  - type: comment
    user: Agent
    comment: >-
      Merged: levelling floors start at area level 2; plain gear still hides in
      hideouts; copy fixed.
    completionComment: true
    date: '2026-11-29T11:39:11.419Z'
    id: c-2026-11-29t11-39-11-419z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-29T11:39:12.633Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.623Z'
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1157'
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
Guy: hideouts (Keepers, Menagerie) are area level 1; every unique showed there and Preview at area level 1 kept supplies. PR https://github.com/guybnd/woke-poe-trade/pull/1157 merged. Trade-off: Twilight Strand (area 1) also skips levelling.
