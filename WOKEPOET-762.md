---
id: WOKEPOET-762
title: Instant card side list fits its rows; card drops chip per stacked deck
status: Released
priority: Medium
effort: S
assignee: unassigned
tags:
  - price-check
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-29T14:28:05.462Z'
    comment: Created ticket.
    id: a-2026-11-29t14-28-05-462z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-11-29T14:28:08.319Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-11-29t14-28-08-319z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-11-29T14:28:08.319Z'
  - type: activity
    user: Event Horizon
    date: '2026-11-29T14:58:11.734Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-11-29t14-58-11-734z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-11-29T14:58:11.739Z'
  - type: comment
    user: Agent
    comment: >-
      PR #1174 merged (squash 953ade09): pick B + C and the Stacked Deck chip.
      Reviewed by a separate reviewer and all checks were green.
    date: '2026-11-29T15:04:04.918Z'
    completionComment: true
    id: c-2026-11-29t15-04-04-918z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-11-29T15:04:04.918Z'
  - type: comment
    user: Agent
    comment: >-
      Merged in PR #1174. The instant card's side list now ends after its rows,
      and stretches only when it already comes to 2/3 of the card column. A
      divination card has no Full stack group beside the instant card, and the
      reward on its Full set line checks the reward. The drops chip reads "1 in
      N" with a Stacked Deck icon. Still open: corrupted unique rewards are
      priced as the plain unique on the Full set line.
    completionComment: true
    date: '2026-11-29T15:04:09.696Z'
    id: c-2026-11-29t15-04-09-696z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-29T15:04:10.681Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.481Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1174'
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
Guy 2026-11-29: Full stack side panel beside a divination card's instant card stretched to the graph box with nothing in it, and repeats the card's Full set line.

Pick B + C (pick page https://claude.ai/artifact/8p6xmquzD5U9ULSWFXrrvE):
- B: beside the instant card, a divination card has no Full stack panel; the card's Full set reward line is clickable to check the reward.
- C: side lists stretch to the card's height only when they're already close (≥ 2/3); shorter ones fit their rows.
- Drops chip: "1 in 178k cards" → "1 in 178k" + stacked deck icon.
