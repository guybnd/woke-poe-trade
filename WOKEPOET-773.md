---
id: WOKEPOET-773
title: 'Loot tab clean-up: top bars, preview, wording, section header'
status: Released
priority: Medium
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
    date: '2026-11-30T03:44:38.969Z'
    comment: Created ticket.
    id: a-2026-11-30t03-44-38-969z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-11-30T03:44:42.720Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-11-30t03-44-42-720z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-11-30T03:44:42.720Z'
  - type: activity
    user: Agent
    date: '2026-11-30T03:52:45.608Z'
    comment: >-
      PR 1 code on branch loot-tidy (wt\loot-tidy), commit 9f840758d3; checks
      running on CI, bug review running. Picks:
      https://claude.ai/artifact/M8kxFo9ykJ2H115CBFhcpp
    id: a-2026-11-30t03-52-45-608z
  - type: activity
    user: Event Horizon
    date: '2026-11-30T04:14:51.067Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-11-30t04-14-51-067z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-11-30T04:14:51.073Z'
  - type: comment
    user: Agent
    comment: >-
      PRs 1188 and 1189 merged; checks green, adversarial reviews done and
      fixed.
    date: '2026-11-30T05:14:46.788Z'
    completionComment: true
    id: c-2026-11-30t05-14-46-788z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-11-30T05:14:46.788Z'
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1188 (top bars, Drops preview, Custom wording, Faint label,
      Legend on preview bar) and PR 1189 (one-line section header: palette +
      Customize hover icons with the section's step bar and price bias; mode
      chip is mode only). Picks:
      https://claude.ai/artifact/M8kxFo9ykJ2H115CBFhcpp
    completionComment: true
    date: '2026-11-30T05:14:53.801Z'
    id: c-2026-11-30t05-14-53-801z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T05:14:54.930Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.329Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1189'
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
Guy's picks on https://claude.ai/artifact/M8kxFo9ykJ2H115CBFhcpp (db picks/). PR 1: top bars, Drops preview, wording (own→Custom, ruler→step prices). PR 2: section header H4 (one line, hover palette + I3 sliders icon "Customize" opening step bar + price bias; BY PRICE = mode only).
