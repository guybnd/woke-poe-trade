---
id: WOKEPOET-819
title: 'PoE 2 Trades: whispers, quick replies, trade window (brief 16)'
status: Released
priority: None
effort: M
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-733
history:
  - type: activity
    user: Agent
    date: '2026-11-30T17:52:37.679Z'
    comment: Created ticket.
    id: a-2026-11-30t17-52-37-679z
  - type: activity
    user: Agent
    date: '2026-11-30T17:52:37.679Z'
    comment: Created as subtask of WOKEPOET-733.
    id: a-2026-11-30t17-52-37-679z
  - type: comment
    user: Agent
    comment: >-
      Merged in PR 1263. Trades works in PoE 2. Picks are pending on
      https://claude.ai/artifact/4Sfx9s1CVd6E4S9bMYPM4a (A built). Live-log
      checks of incoming whispers and the /tradewith, /kick and /hideout
      commands are still open.
    date: '2026-11-30T20:53:34.486Z'
    completionComment: true
    id: c-2026-11-30t20-53-34-486z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T20:53:34.486Z'
  - type: comment
    user: Agent
    comment: >-
      Trades works in PoE 2: trade2 whispers (bulk ones have no full stop),
      trade2 currency tags, the area line in place of "You have entered", and
      values from poe.ninja PoE 2 prices. Picks are pending on
      https://claude.ai/artifact/4Sfx9s1CVd6E4S9bMYPM4a (A built). Still
      unverified until a live log: incoming whispers, joined/left, "not online",
      and /tradewith /kick /hideout name.
    completionComment: true
    date: '2026-11-30T20:53:44.605Z'
    id: c-2026-11-30t20-53-44-605z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T20:53:46.072Z'
  - type: activity
    user: Agent
    date: '2026-11-30T21:49:23.762Z'
    comment: >-
      Follow-up PR 1277 merged: reads PoE 2's ": <name> is not online." so a
      buyer who logged off shows as offline. Also fixes the flaky trade.spec
      Reopen test. The reader now handles every trade line kind in Guy's real
      PoE 2 Client.txt.
    id: a-2026-11-30t21-49-23-762z
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.585Z'
needsAction: null
reviewState: approved
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1263'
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
Trades tool in PoE 2. PR https://github.com/guybnd/woke-poe-trade/pull/1263 (built on PR 1238, held until it merges). Pick page: https://claude.ai/artifact/4Sfx9s1CVd6E4S9bMYPM4a (option A built). Unverified until a live PoE 2 log: incoming whispers, joined/left, not online, /tradewith /kick /hideout name.
