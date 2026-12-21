---
id: WOKEPOET-768
title: 'Chaos Orb card: graph + bulk summary slop + junk 1-div listings'
status: Released
priority: Medium
effort: None
assignee: unassigned
tags:
  - price-check
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-30T02:58:57.865Z'
    comment: Created ticket.
    id: a-2026-11-30t02-58-57-865z
  - type: activity
    user: Agent
    date: '2026-11-30T03:00:42.627Z'
    comment: >-
      Graph fix PR 1182 (review clean, CI running). Picks for summary look +
      junk-ask fix: https://claude.ai/artifact/D58k8YqM1tWmfJdEtxMez2
    id: a-2026-11-30t03-00-42-627z
  - type: activity
    user: Agent
    date: '2026-11-30T03:02:38.609Z'
    comment: >-
      PR 1182 (graph) merged. Still open: summary look + junk-ask fix (X/Y/Z),
      waiting on Guy's picks. Also Buy line 127 div (real ~63): remainder lot
      filled from 1-div junk.
    id: a-2026-11-30t03-02-38-609z
  - type: comment
    user: Agent
    comment: 'Merged: PR 1182 (graph) and PR 1191 (picks A, Z, D1). Reviewed, CI green.'
    date: '2026-11-30T04:58:11.154Z'
    completionComment: true
    id: c-2026-11-30t04-58-11-154z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T04:58:11.154Z'
  - type: comment
    user: Agent
    comment: >-
      Graph (PR 1182) + Guy's picks A, Z, D1 (PR 1191): one-line bulk summary
      with item-first flip and detail in ?, asks >20× poe.ninja dropped (price,
      sellers, Buy), Chaos Orb never searches the trade site while poe.ninja's
      verdict shows, Stacked Deck chip "Your opens: Xc avg". Expired
      seller-spread Show me retired.
    completionComment: true
    date: '2026-11-30T04:58:21.849Z'
    id: c-2026-11-30t04-58-21-849z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T04:58:26.354Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.330Z'
needsAction: null
reviewState: approved
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1191'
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
Guy (2026-11-30): Chaos Orb hover card has no graph; bulk summary block above the window card is wordy; numbers look wrong (1 div each ≈ 144c, live 14260% over ninja).

Findings: graph was empty by design (chaosOrbRow graph: []). Fix PR 1182 uses the Divine Orb line inverted.
Numbers: trade-site divine side for Chaos Orb (Covens, online) had 12 offers: 1 real (2 div : 240c), 11 junk "1 div : 1 chaos" (stray stash notes). Median = 1 div. The real offer was flagged as "far under the rest". Not inverted math; junk listings beat the median. Open until Guy confirms a fix (mock picks).
