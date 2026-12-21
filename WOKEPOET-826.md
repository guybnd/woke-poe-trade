---
id: WOKEPOET-826
title: 'PoE 2: Omen guide in Ctrl+Space (feature map idea)'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-01T01:03:19.870Z'
    comment: Created ticket.
    id: a-2026-12-01t01-03-19-870z
  - type: comment
    user: Agent
    comment: 'PR 1294 merged (ce9d87f): PoE 2 Ctrl+Space omen guide.'
    date: '2026-12-01T01:24:02.820Z'
    completionComment: true
    id: c-2026-12-01t01-24-02-820z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-01T01:24:02.820Z'
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1294: PoE 2 Ctrl+Space omen guide (all 50 omens by craft,
      priced, effects). Also fixed PoE 2 What's new lines showing to PoE 1
      players. Open choice: pick page
      https://claude.ai/artifact/8P9wpZRvimBnvPMEYtTKnb
    completionComment: true
    date: '2026-12-01T01:24:10.040Z'
    id: c-2026-12-01t01-24-10-040z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T01:24:10.673Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.462Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1294'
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
Every omen's effect and price, grouped by the craft it changes; Ctrl+Space answers. Guy picked Build on the feature map (idea-omen-guide). PR https://github.com/guybnd/woke-poe-trade/pull/1294
