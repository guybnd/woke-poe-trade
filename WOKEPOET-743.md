---
id: WOKEPOET-743
title: >-
  Loot filter: Classic palette (NeverSink-style ladders per class, strict map
  icon per class) as default
status: Released
priority: Medium
effort: None
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-29T08:30:02.533Z'
    comment: Created ticket.
    id: a-2026-11-29t08-30-02-533z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-11-29T08:30:04.917Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-11-29t08-30-04-917z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-11-29T08:30:04.917Z'
  - type: activity
    user: Agent
    date: '2026-11-29T08:41:35.749Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1147 opened; review fixes
      in; waiting on CI.
    id: a-2026-11-29t08-41-35-749z
  - type: comment
    user: Agent
    comment: >-
      PR 1147 merged: Classic palette default, Colourful kept, strict map icon
      per class.
    date: '2026-11-29T08:46:35.952Z'
    completionComment: true
    id: c-2026-11-29t08-46-35-952z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-29T08:46:35.952Z'
  - type: comment
    user: Agent
    comment: >-
      Merged ae142932. Classic palette is the default (one NeverSink-style
      ladder per class, section colour on the edge), Colourful keeps the old
      look via the All loot palette picker, one map icon per class,
      flask/tincture raindrop.
    completionComment: true
    date: '2026-11-29T08:46:40.609Z'
    id: c-2026-11-29t08-46-40-609z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-29T08:46:41.477Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.891Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1147'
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
Guy 2026-11-29: default currency looks vs classic PoE. Picked B, then a global palette.

- Each class one classic ladder (Small dark, Normal light fill, Decent full fill, Big deep fill), section colour on the edge. Tink unchanged.
- Own look kept: chase uniques, 6-links, gold, maps (tinted cards).
- Strict map icon per class: Circle currency, Star uniques, Moon cards, UpsideDownHouse fragments, Triangle gems, Diamond jewels, Hexagon gear, Pentagon league, Square maps, Cross gold, Raindrop flasks/tinctures. Red stays Tink.
- Old look kept as a palette option.

Mock: https://claude.ai/artifact/5furdQUHuf238Q7NHPmft6
