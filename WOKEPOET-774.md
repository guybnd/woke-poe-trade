---
id: WOKEPOET-774
title: 'Gold pile look: no outlines, gold glass, louder by sound and beam'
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
    date: '2026-11-30T03:51:13.873Z'
    comment: Created ticket.
    id: a-2026-11-30t03-51-13-873z
  - type: activity
    user: Agent
    date: '2026-11-30T03:51:41.279Z'
    comment: >-
      Pick page posted to Guy: https://claude.ai/artifact/PHm5rkPF8CDbArVkhb3KuA
      (choice/look, sound, tink, all).
    id: a-2026-11-30t03-51-41-279z
  - type: activity
    user: Agent
    date: '2026-11-30T04:01:38.141Z'
    comment: >-
      Guy's picks: look C (one glass), gold sound 14, G1 (sound on Big+Tink
      only), Tink T2 orange. Plus a Gold section sound on/off setting. Waiting
      for "build".
    id: a-2026-11-30t04-01-38-141z
  - type: comment
    user: Agent
    comment: >-
      Built from Guy's picks C, 14, G1 and T2, plus the Gold sound switch. PR
      1190 merged.
    date: '2026-11-30T04:27:11.373Z'
    completionComment: true
    id: c-2026-11-30t04-27-11-373z
  - type: status_change
    from: Require Input
    to: Ready
    user: Agent
    date: '2026-11-30T04:27:11.373Z'
  - type: comment
    user: Agent
    comment: >-
      Gold piles get one see-through dark gold glass with no border, and the
      text gets brighter each step. Big and Tink play sound 14, which only gold
      uses. Tink has an orange beam and cross. The Gold page has a new Gold
      sound switch.
    completionComment: true
    date: '2026-11-30T04:27:16.029Z'
    id: c-2026-11-30t04-27-16-029z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T04:27:17.010Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.367Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1190'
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
Guy (2026-11-30): gold piles on Classic must never have outlines, always a semi-transparent ground, always gold-tint colours; steps still clearly louder Small to Tink via sounds and beams. Pick page: https://claude.ai/artifact/PHm5rkPF8CDbArVkhb3KuA (db choice/look|sound|tink|all {pick,note}). Code: CAT_FILL gold + currencyLook in renderer/src/web/woke/loot-filter/currency-weights.ts. Not built until Guy says build.
