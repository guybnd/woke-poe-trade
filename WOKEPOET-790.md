---
id: WOKEPOET-790
title: 'Loot filter editor feels sluggish: performance pass'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - perf
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-30T12:12:15.931Z'
    comment: Created ticket.
    id: a-2026-11-30t12-12-15-931z
  - type: activity
    user: Agent
    date: '2026-11-30T12:17:23.982Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1213 open, checks
      running.
    id: a-2026-11-30t12-17-23-982z
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1213: rule index for finished filters, one-pass safety-net
      audit, cached name checks, faster rule tree and time formatting. Live:
      Preview 0.6-1.1 s → 35-65 ms, Equipment 0.4-0.6 s → 130-240 ms, Gear →
      35-50 ms, Alt+F card 0.5-0.6 s → 60-115 ms, rebuild 0.5-0.6 → ~0.4 s.
    date: '2026-11-30T12:44:55.578Z'
    completionComment: true
    id: c-2026-11-30t12-44-55-578z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T12:44:55.578Z'
  - type: comment
    user: Agent
    comment: Merged; dev build picks it up from master.
    completionComment: true
    date: '2026-11-30T12:45:00.529Z'
    id: c-2026-11-30t12-45-00-529z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T12:45:25.662Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.134Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1213'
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
Profile the loot filter editor in the dev overlay over CDP (tab switches, sections, ruler, search typing, Alt+F card) and fix the main causes with before/after numbers. Branch perf/loot-editor.
