---
id: WOKEPOET-821
title: PoE 2 setup wizard + Settings wording (gap brief)
status: Released
priority: None
effort: M
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-30T18:13:43.517Z'
    comment: Created ticket.
    id: a-2026-11-30t18-13-43-517z
  - type: comment
    user: Agent
    comment: >-
      Option A merged in PR 1272. Picks pending:
      https://claude.ai/artifact/4mZGnGoi5EjjAJiYoLfB9x
    date: '2026-11-30T19:06:16.891Z'
    completionComment: true
    id: c-2026-11-30t19-06-16-891z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T19:06:16.891Z'
  - type: comment
    user: Agent
    comment: >-
      Option A merged (PR 1272). Picks pending at
      https://claude.ai/artifact/4mZGnGoi5EjjAJiYoLfB9x; a non-A pick becomes a
      follow-up.
    completionComment: true
    date: '2026-11-30T19:06:25.275Z'
    id: c-2026-11-30t19-06-25-275z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T19:06:27.441Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.730Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1272'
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
Setup asks which game once a PoE 2 install is found, looks for PoE 2's Client.txt, PoE 2 leagues kept apart; Settings › Game PoE 2 paths/rows; presets, What's new, welcome card, Report body per game. Branch poe2-setup (wt\poe2-setup). Picks: https://claude.ai/artifact/4mZGnGoi5EjjAJiYoLfB9x
