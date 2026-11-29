---
id: WOKEPOET-739
title: 'Loot filter Alt+F card: unchanged price edit pins rounded price over poe.ninja'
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
    date: '2026-11-29T06:05:30.113Z'
    comment: Created ticket.
    id: a-2026-11-29t06-05-30-113z
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1134: leaving the Alt+F price box unchanged no longer pins the
      rounded price. Unit-tested; CI green.
    date: '2026-11-29T06:12:38.670Z'
    completionComment: true
    id: c-2026-11-29t06-12-38-670z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-29T06:12:38.671Z'
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1134 (edaf6b02). Existing accidental override found: Vaal Orb
      0.465c; reset with ↺ poe.ninja on its Alt+F card.
    completionComment: true
    date: '2026-11-29T06:12:53.200Z'
    id: c-2026-11-29t06-12-53-200z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-29T06:12:54.293Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1134'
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
> **TL;DR:** Clicking the price chip (~0.47c each ✎) and leaving without changing it saved the 3-figure rounded price as your own. Fix: unchanged = no-op; typing ninja's shown price = ninja again.

PR: https://github.com/guybnd/woke-poe-trade/pull/1134

Existing accidental overrides: Guy's loot filter history shows one, Vaal Orb price 0.465 (with mult 1.7). Reset with ↺ poe.ninja on its Alt+F card.
