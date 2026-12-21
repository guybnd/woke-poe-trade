---
id: WOKEPOET-783
title: >-
  Net worth: conqueror, Elder guardian and Valdo maps from the map tab go
  unpriced
status: Released
priority: High
effort: S
assignee: unassigned
tags:
  - net-worth
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-30T10:42:57.114Z'
    comment: Created ticket.
    id: a-2026-11-30t10-42-57-114z
  - type: activity
    user: Agent
    date: '2026-11-30T10:43:29.454Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1207 open; adversarial
      review and CI running.
    id: a-2026-11-30t10-43-29-454z
  - type: comment
    user: Agent
    comment: >-
      PR 1207 merged (032011a6ce): boss maps priced per boss, plain T16 by Map
      (Tier 16), Valdo Maps by name; BASELINE_V5 guard. Review passed twice, CI
      green.
    date: '2026-11-30T11:16:00.956Z'
    completionComment: true
    id: c-2026-11-30t11-16-00-956z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T11:16:00.956Z'
  - type: comment
    user: Agent
    comment: >-
      Merged (032011a6ce). 3.30 conqueror and Elder guardian maps are priced by
      poe.ninja's per-boss row, plain rare T16 maps by Map (Tier 16), and Valdo
      Maps by their own name (the ValdoMap category is now kept for lookups; it
      was dropped for being over 500 rows). A BASELINE_V5 marker stops the key
      change from being booked as profit. Checked on Guy's real map tab: all 8
      boss kinds and all 31 Valdo Maps are priced.
    completionComment: true
    date: '2026-11-30T11:16:10.940Z'
    id: c-2026-11-30t11-16-10-940z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T11:16:38.355Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.226Z'
needsAction: null
reviewState: approved
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1207'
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
After PR 1202 the map tab's special sections are read in full (268 maps in Guy's Covens cache), but only Nightmare and Shaper Guardian maps were priced. 3.30 maps come as rare "Map (Tier 16)" with no Map Tier and the boss only in a mod line, so isRolledMap rejected them. Fix: price by poe.ninja's per-boss row ("Drox Map (Tier 16)"), plain rare T16 by "Map (Tier 16)", Valdo Maps as one unpriced row (no poe.ninja row), BASELINE_V5 so the key change isn't booked as profit. Worktree wt\map-tab-specials-fix, branch fix/map-tab-specials.
