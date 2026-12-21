---
id: WOKEPOET-777
title: >-
  Alt+F on a plain T16 map (Shrouded Vale) opens the old NeverSink card on our
  own filter
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - bug
  - loot-filter
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-649
history:
  - type: activity
    user: Agent
    date: '2026-11-30T05:03:45.447Z'
    comment: Created ticket.
    id: a-2026-11-30t05-03-45-447z
  - type: activity
    user: Agent
    date: '2026-11-30T05:03:45.447Z'
    comment: Created as subtask of WOKEPOET-649.
    id: a-2026-11-30t05-03-45-447z
  - type: activity
    user: claude-code@GUY-PC
    date: '2026-11-30T05:25:52.051Z'
    comment: Claimed by claude-code@GUY-PC
    id: a-2026-11-30t05-25-52-051z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@GUY-PC
    date: '2026-11-30T05:25:52.052Z'
  - type: comment
    user: Agent
    comment: >-
      Merged in PR 1193: Alt+F on a normal map opens the Loot card on the Maps
      slider place instead of the old tier keys. Fake-game test added.
    date: '2026-11-30T05:25:55.928Z'
    completionComment: true
    id: c-2026-11-30t05-25-55-928z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T05:25:55.928Z'
  - type: comment
    user: Agent
    comment: >-
      Alt+F on a normal map (rare T16 Shrouded Vale) now opens the Loot card on
      the Maps slider place ("normal maps show from tier N, so this tier 16 map
      shows" + Open) instead of the old card with tier keys 1-5. Fake-game test
      added. Open: plain maps have no Loot row of their own, so the card shows
      the place line, not a full ruler.
    completionComment: true
    date: '2026-11-30T05:26:01.627Z'
    id: c-2026-11-30t05-26-01-627z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T05:26:02.292Z'
  - type: comment
    user: Agent
    comment: >-
      PR 1193 (https://github.com/guybnd/woke-poe-trade/pull/1193) is a partial
      fix: plain maps now open a slim Loot card on the Maps slider; full map
      rows are pending Guy's call.
    date: '2026-11-30T05:28:21.990Z'
    selfAttested: true
    id: c-2026-11-30t05-28-21-990z
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.329Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1193'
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
Reported, open and unconfirmed: Alt+F on a plain T16 map (Shrouded Vale) opens the old NeverSink card instead of the Loot card while our own filter is on. Not yet reproduced.
