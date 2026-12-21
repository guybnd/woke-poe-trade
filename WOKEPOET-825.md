---
id: WOKEPOET-825
title: >-
  PoE 2: Expedition Logbook price check + remnant mod danger (feature map brief
  39)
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
    date: '2026-12-01T00:44:16.570Z'
    comment: Created ticket.
    id: a-2026-12-01t00-44-16-570z
  - type: comment
    user: Agent
    comment: >-
      PR 1290 merged (squash d251cdf9). Picks page GaVGyJ4w3YGhPdFD45VoCZ: no
      picks saved yet, A of each built.
    date: '2026-12-01T04:20:11.008Z'
    completionComment: true
    id: c-2026-12-01t04-20-11-008z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-01T04:20:11.008Z'
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1290: 0.5 Logbook/Saga price check fix, Map mods Expedition tab,
      strip on Logbook/Saga price check and Alt+M, Ctrl+Space answers.
    completionComment: true
    date: '2026-12-01T04:20:15.267Z'
    id: c-2026-12-01t04-20-15-267z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T04:20:24.581Z'
  - type: activity
    user: Agent
    date: '2026-12-01T08:33:45.638Z'
    comment: >-
      Guy's picks (GaVGyJ4w3YGhPdFD45VoCZ): strip A, tab A, Alt+M A (shipped in
      PR 1290), fresh-profile ratings B shipped in
      https://github.com/guybnd/woke-poe-trade/pull/1334 (merged).
    id: a-2026-12-01t08-33-45-638z
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.162Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1290'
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
Feature map brief 39 (Guy picked Build). 0.5 Logbooks/Sagas are stackable currency; price check crashed on them. Built option A: fix, Map mods Expedition tab (remnant ratings), strip on Logbook/Saga price check + Alt+M, Ctrl+Space. PR https://github.com/guybnd/woke-poe-trade/pull/1290. Picks page https://claude.ai/artifact/GaVGyJ4w3YGhPdFD45VoCZ (pending).
