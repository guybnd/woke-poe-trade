---
id: WOKEPOET-780
title: 'Net worth: read the map tab''s special maps (/api/stash)'
status: Released
priority: Medium
effort: None
assignee: unassigned
tags:
  - feature
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-30T08:28:58.201Z'
    comment: Created ticket.
    id: a-2026-11-30t08-28-58-201z
  - type: comment
    user: Agent
    comment: 'PR 1202 merged (751d495c): map tab special maps read through /api/stash.'
    date: '2026-11-30T08:49:14.843Z'
    completionComment: true
    id: c-2026-11-30t08-49-14-843z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T08:49:14.843Z'
  - type: comment
    user: Agent
    comment: >-
      Merged (751d495c). The map tab can be picked; its special-map sections are
      read through /api/stash with their own rate limiter, a section is read
      again when its count changes or once a day, partial reads resume, and a
      refused map tab doesn't stop the rest of the read.
    completionComment: true
    date: '2026-11-30T08:49:16.093Z'
    id: c-2026-11-30t08-49-16-093z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T08:49:18.107Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.259Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1202'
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
Guy picked: build it, special maps only. The map tab comes back empty from get-stash-items; /api/stash/<league>/<10-char id> with the same login lists its sections with counts. Read only `metadata.map.section === 'special'` sections, each again only when its count changed. Branch claude/map-tab-specials (worktree wt\map-tab-specials).
