---
id: WOKEPOET-810
title: 'Strictness slider: stay open, hold until Save + reload / Discard'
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
    date: '2026-11-30T16:44:02.904Z'
    comment: Created ticket.
    id: a-2026-11-30t16-44-02-904z
  - type: comment
    user: Agent
    comment: >-
      Merged: PR 1253 (slider holds the level until Save + reload / Discard) and
      PR 1256 (Discard keeps a saved Loot multiplier). All checks green.
    date: '2026-11-30T18:56:12.347Z'
    completionComment: true
    id: c-2026-11-30t18-56-12-347z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T18:56:12.347Z'
  - type: comment
    user: Agent
    comment: >-
      Slider holds the level until Save + reload / Discard (PR 1253); Discard
      keeps a saved Loot multiplier (PR 1256). Both merged green.
    completionComment: true
    date: '2026-11-30T18:56:15.553Z'
    id: c-2026-11-30t18-56-15-553z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T18:56:17.017Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.730Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1253'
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
Guy: moving Strictness saved + reloaded the filter at once and closed the window. Cause: the editor's StrictnessSlider called store.setLevel, which saves and sends /itemfilter (PoE takes focus, overlay hides). Fix: slider loads the level without saving; Unsaved bar lists "Strictness: A → B"; Save + reload or Discard. Branch strict-slider-hold.
