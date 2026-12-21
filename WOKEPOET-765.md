---
id: WOKEPOET-765
title: 'Alt+F card: label chips only on hover'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - loot-filter
  - bug
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-29T14:44:59.220Z'
    comment: Created ticket.
    id: a-2026-11-29t14-44-59-220z
  - type: comment
    user: Agent
    comment: >-
      PR 1171 is merged and CI is green. The label chips show only on hover of
      the label or its answer, on the currency and rare cards.
    date: '2026-11-29T14:45:11.674Z'
    completionComment: true
    id: c-2026-11-29t14-45-11-674z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-29T14:45:11.674Z'
  - type: comment
    user: Agent
    comment: >-
      Merged as 63cb8d84. LabelParts is a pop-up on hover (or keyboard focus) of
      the label and its answer on CurrencyCard and ScoreCard; the duplicate
      lookWhy pop-up on ScoreCard is gone. An adversarial review found that a
      click left the chips stuck open, fixed with focus-visible. CI is green.
    completionComment: true
    date: '2026-11-29T14:45:16.124Z'
    id: c-2026-11-29t14-45-16-124z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-29T14:45:17.185Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.517Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1171'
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
> **TL;DR:** The Alt+F card's label chips (step and price, background, text, map icon) were always shown (PR 1158). Now they only show on hover of the label or its answer, on currency and rare cards.

Regression fix, PR https://github.com/guybnd/woke-poe-trade/pull/1171.
