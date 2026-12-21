---
id: WOKEPOET-795
title: Release 1.330.25 (PoE 1)
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - release
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-30T14:31:59.423Z'
    comment: Created ticket.
    id: a-2026-11-30t14-31-59-423z
  - type: activity
    user: Agent
    date: '2026-11-30T15:00:55.861Z'
    comment: >-
      Bump PR #1237 open; asked Guy in the release thread for OK to publish
      1.330.25 (notes in scratch\release-25\body.md). Flasks deferred to next
      release.
    id: a-2026-11-30t15-00-55-861z
  - type: comment
    user: Agent
    comment: >-
      Published 1.330.25 (tag on 59ec5962e9 = master at #1256 + bump #1237,
      merged). Guy said "Release it".
    date: '2026-12-01T00:07:48.071Z'
    completionComment: true
    id: c-2026-12-01t00-07-48-071z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-01T00:07:48.071Z'
  - type: comment
    user: Agent
    comment: >-
      Published 1.330.25; installer, portable and checksums attached; Discord
      post sent; bump PR #1237 merged.
    completionComment: true
    date: '2026-12-01T00:07:52.238Z'
    id: c-2026-12-01t00-07-52-238z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T00:07:52.943Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.507Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/releases/tag/v1.330.25'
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
Release the current PoE 1 version: 90 PRs since v1.330.24 (#1131-#1221). Waiting on small in-flight PRs (Gear scoring #1223, Flasks/Tinctures, game auto-detect #1222, PoE 2 price check crash fix), then version bump PR, Guy's OK on notes, tag v1.330.25, publish draft.

Draft notes: E:\Git\woke\scratch\release-25\body.md
