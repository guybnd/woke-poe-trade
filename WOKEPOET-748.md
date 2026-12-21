---
id: WOKEPOET-748
title: 'Loot filter: Rare gear legend card (live looks, edge order, real ranked bases)'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-29T09:53:34.070Z'
    comment: Created ticket.
    id: a-2026-11-29t09-53-34-070z
  - type: comment
    user: Agent
    comment: PR 1154 merged.
    date: '2026-11-29T10:07:21.831Z'
    completionComment: true
    id: c-2026-11-29t10-07-21-831z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-29T10:07:21.831Z'
  - type: comment
    user: Agent
    comment: >-
      Merged 87ce24ed: Rare gear Legend fold (edge/ground/text order with
      valuable exotic first, base ranks per rarity with real droppable bases
      from one class, steps, drop tiers, marks, map icons), What's new line +
      Show me opens it.
    completionComment: true
    date: '2026-11-29T10:07:27.755Z'
    id: c-2026-11-29t10-07-27-755z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-29T10:07:28.794Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.817Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1154'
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
Guy 2026-11-29: show the rare legend in the Rare gear section; explain which edge wins (marks order, then corrupted, then drop tier); each rank cell uses a real base of that rank from the same class per row. Built from live settings (weightLook).
