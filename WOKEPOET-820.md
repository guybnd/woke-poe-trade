---
id: WOKEPOET-820
title: >-
  PoE 2 Session analytics: profit per session, map and hour from sales (brief
  19)
status: Released
priority: None
effort: M
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-30T18:05:51.593Z'
    comment: Created ticket.
    id: a-2026-11-30t18-05-51-593z
  - type: comment
    user: Agent
    comment: >-
      PR 1265 merged (8624f5bcae): PoE 2 Session analytics uses trade-site sales
      as profit. Picks page https://claude.ai/artifact/Ace5JK6tz7aany2NSJwggD
      (all A built).
    date: '2026-11-30T22:43:27.209Z'
    completionComment: true
    id: c-2026-11-30t22-43-27-209z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T22:43:27.209Z'
  - type: comment
    user: Agent
    comment: >-
      Session analytics works in PoE 2: trade-site sales stand in for stash
      reads (profit, per hour, per map, Map history sales rows, Ctrl+Space).
      Picks pending on https://claude.ai/artifact/Ace5JK6tz7aany2NSJwggD (all A
      built).
    completionComment: true
    date: '2026-11-30T22:43:32.473Z'
    id: c-2026-11-30t22-43-32-473z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T22:43:33.412Z'
  - type: activity
    user: Agent
    date: '2026-11-30T22:54:14.623Z'
    comment: >-
      Follow-up PR 1287 merged: on Map history's All range, sales rows only
      count this league's maps, and the label says "sales from this league".
      https://github.com/guybnd/woke-poe-trade/pull/1287
    id: a-2026-11-30t22-54-14-623z
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.571Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1265'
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
PR https://github.com/guybnd/woke-poe-trade/pull/1265 (branch poe2-analytics). PoE 2 has no stash reads, so trade2 sales stand in: session card Profit + /h + Per map, Map history "N sold" lines between maps, Ctrl+Space profit/per hour/per map. Merge waits for the session story port (WOKEPOET-812). Picks page: https://claude.ai/artifact/Ace5JK6tz7aany2NSJwggD (A of each built, picks pending).
