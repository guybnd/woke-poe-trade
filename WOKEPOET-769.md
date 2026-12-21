---
id: WOKEPOET-769
title: 'Loot item rows: column headers, bar, Look sample, step lines'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - loot-filter
  - ui
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-30T02:59:03.471Z'
    comment: Created ticket.
    id: a-2026-11-30t02-59-03-471z
  - type: activity
    user: Agent
    date: '2026-11-30T03:08:47.564Z'
    comment: >-
      Guy's picks: A (icon headers, sticky), Y (bar pieces in label colours +
      step letter, but Hidden keeps the K hatched look), L1 (Look sample = item
      on Normal now), D1 (line + step chip + price). Waiting on "build".
    pin: true
    id: a-2026-11-30t03-08-47-564z
  - type: comment
    user: Agent
    comment: 'Built Guy''s A, Y, L1, D1 in PR 1185, reviewed and merged.'
    date: '2026-11-30T03:38:07.296Z'
    completionComment: true
    id: c-2026-11-30t03-38-07-296z
  - type: status_change
    from: Require Input
    to: Ready
    user: Agent
    date: '2026-11-30T03:38:07.296Z'
  - type: comment
    user: Agent
    comment: >-
      Loot item rows: icon headers that stay on top, bar pieces in their step's
      look with a letter (Hidden striped) and an instant range tip, step lines
      with chip + start price, Look sample = an item on Normal now. Merged as
      8df722d.
    completionComment: true
    date: '2026-11-30T03:38:11.330Z'
    id: c-2026-11-30t03-38-11-330z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T03:38:12.260Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.402Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1185'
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
Loot tab item rows have no column headers (icon, on, name, price, stack bar + 1–N, pen). Guy also asked: sticky headers, Look sample that fits the section's Normal step (not Divine Orb), divider lines where the one-item step changes. All-red Orbs bar: correct when one item is already Tink (Mirror); unverified for cheap orbs, open.

Pick page: https://claude.ai/artifact/PontSTaGBUGN1qdDDQqvsZ (db picks/guy). Waiting on Guy's picks + "build".

Code: renderer/src/web/woke/loot-filter/CurrencyTab.vue (colHead line ~97, row grid .row, catLook sample uses catArt), stack-bar.ts.
