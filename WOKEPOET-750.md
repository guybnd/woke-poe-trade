---
id: WOKEPOET-750
title: 'Alt+F card: Can be uniques have no hover tooltip'
status: Released
priority: Medium
effort: XS
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-29T11:11:11.998Z'
    comment: Created ticket.
    id: a-2026-11-29t11-11-11-998z
  - type: comment
    user: Agent
    comment: >-
      Fixed in PR 1156 (merged): vItemTip import + drop base name passed as
      type. Verified over CDP.
    date: '2026-11-29T11:20:20.016Z'
    completionComment: true
    id: c-2026-11-29t11-20-20-016z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-29T11:20:20.016Z'
  - type: comment
    user: Agent
    comment: >-
      Can be uniques (and UniqueTierLine's dearest unique) show their item
      tooltip. Two causes: vItemTip not imported; base name passed as poe.ninja
      type. Source checks added in item-tip-rule.test.ts. Follow-up idea:
      uniques on several bases show their default base (ItemTipRef has no base
      field).
    completionComment: true
    date: '2026-11-29T11:20:25.315Z'
    id: c-2026-11-29t11-20-25-315z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-29T11:20:27.020Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.801Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1156'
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
Hovering a unique in the Alt+F card's Can be list (unid base, e.g. Headhunter Leather Belt) shows no tooltip. Cause: CurrencyCard.vue / CurrencyItemEditor.vue use v-item-tip without importing vItemTip. Fix + source-scan guard in PR https://github.com/guybnd/woke-poe-trade/pull/1156.
