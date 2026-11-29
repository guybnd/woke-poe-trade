---
id: WOKEPOET-754
title: >-
  Loot filter: Legend hub, section ladder strips, Alt+F label parts, Preview
  levelling marks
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
    date: '2026-11-29T11:55:37.972Z'
    comment: Created ticket.
    id: a-2026-11-29t11-55-37-972z
  - type: comment
    user: Agent
    comment: "Merged: LootLegend (? › Legend and Loot page button), section ladder strips, LabelParts on Alt+F cards, Preview \U0001F331 levelling count and marks."
    completionComment: true
    date: '2026-11-29T11:55:44.652Z'
    id: c-2026-11-29t11-55-44-652z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-29T11:55:48.740Z'
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1158'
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
Guy's ideas 7-10 + Preview levelling hint. PR https://github.com/guybnd/woke-poe-trade/pull/1158 merged.
