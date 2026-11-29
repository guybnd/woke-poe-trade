---
id: WOKEPOET-758
title: >-
  Loot filter: previews, Legend and header strips show the game's rarity text
  colour
status: Done
priority: None
effort: None
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-11-29T12:18:52.086Z'
    comment: Created ticket.
    id: a-2026-11-29t12-18-52-086z
  - type: comment
    user: Agent
    comment: >-
      Merged: currencyFullLook shows game rarity text (row rarity when fixed,
      hidden keeps section text), strips show text colour, Legend note.
    completionComment: true
    date: '2026-11-29T12:19:16.886Z'
    id: c-2026-11-29t12-19-16-886z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-29T12:19:18.128Z'
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1163'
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
---
Follow-up to 1155/1158 (Guy's rarity text rule). PR https://github.com/guybnd/woke-poe-trade/pull/1163 merged. Open to verify in game: league items (Chronicles, Ultimatums, keys, Wombgifts) assumed white.
