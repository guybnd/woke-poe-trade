---
id: WOKEPOET-809
title: 'Gear strictness: per-level Small/Normal/Big/Beam ladder'
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-30T16:21:26.035Z'
    comment: Created ticket.
    id: a-2026-11-30t16-21-26-035z
  - type: comment
    user: Agent
    comment: >-
      PR 1252 merged (a0f98294): per-level Gear ladder, Small hidden from Very
      strict, drags as offsets, special cases follow the ladder.
    date: '2026-11-30T18:10:22.234Z'
    completionComment: true
    id: c-2026-11-30t18-10-22-234z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T18:10:22.234Z'
  - type: comment
    user: Agent
    comment: >-
      Merged a0f98294. Per-level Gear ladder, Small hidden from Very strict,
      drags kept as offsets, special-case points moved into the new Strict
      steps. Review found 5 bugs, all fixed.
    completionComment: true
    date: '2026-11-30T18:10:32.303Z'
    id: c-2026-11-30t18-10-32-303z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T18:10:42.669Z'
  - type: activity
    user: Agent
    date: '2026-12-03T11:48:57.027Z'
    comment: >-
      Guy's "ladder ok" (3 Dec) on special-case points 42/54/56/66/80: already
      on master since PR 1252 (special-gear.ts CASE_PTS), released in
      v1.330.25+. No new change needed.
    id: a-2026-12-03t11-48-57-027z
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.224Z'
needsAction: null
reviewState: approved
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1252'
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
Guy 2026-11-30: Strictness no longer slides the whole Gear ruler; per-level step points (Soft 22/38/54/80 … Uber plus hidden/65/72/80), Small hidden from Very strict, drags are offsets. Fresh-profile default, no migration. PR https://github.com/guybnd/woke-poe-trade/pull/1252
