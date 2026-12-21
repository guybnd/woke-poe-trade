---
id: WOKEPOET-813
title: 'PoE 2 Market: every ninja category, exalt prices, movers, watchlist (brief 17)'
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
    date: '2026-11-30T17:32:48.094Z'
    comment: Created ticket.
    id: a-2026-11-30t17-32-48-094z
  - type: activity
    user: Agent
    date: '2026-11-30T18:06:25.989Z'
    comment: Updated implementation link.
    id: a-2026-11-30t18-06-25-989z
  - type: comment
    user: Agent
    comment: >-
      PR 1267 merged (a188a54ce9). Market works in PoE 2; picks pending on
      https://claude.ai/artifact/QMyoohhwxCcSXW6ouSRBZT (A built).
    date: '2026-11-30T22:25:56.147Z'
    completionComment: true
    id: c-2026-11-30t22-25-56-147z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T22:25:56.147Z'
  - type: comment
    user: Agent
    comment: >-
      Merged as a188a54ce9. Market works in PoE 2: every poe.ninja PoE 2
      category, exalt prices, movers/watchlist/alerts in exalts, PoE 2's own
      watchlist, Ctrl+Space market card, Claude link prices. Picks pending on
      the pick page (A built).
    completionComment: true
    date: '2026-11-30T22:26:00.218Z'
    id: c-2026-11-30t22-26-00-218z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T22:26:01.201Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.585Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1267'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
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
Market in PoE 2. Branch poe2-market (off PR 1234 + master), worktree wt\poe2-market. Pick page (A built): https://claude.ai/artifact/QMyoohhwxCcSXW6ouSRBZT
