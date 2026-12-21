---
id: WOKEPOET-803
title: 'PoE 2 Ctrl+Space: item lookups + provider registry (brief 9)'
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
    date: '2026-11-30T14:50:33.085Z'
    comment: Created ticket.
    id: a-2026-11-30t14-50-33-085z
  - type: activity
    user: Agent
    date: '2026-11-30T16:01:48.133Z'
    comment: >-
      PR 1232 merged (registry + item cards). Parity PR (item buttons/keys, wiki
      text, unique mod search) on branch poe2-ctrlspace-parity, in review; mod
      tiers after PR 1240.
    id: a-2026-11-30t16-01-48-133z
  - type: comment
    user: Agent
    comment: >-
      Merged: PR 1232 (registry + item cards), PR 1251 (item buttons/keys,
      unique mods, gem details, item text, unique mod search, base mod tiers),
      PR 1269 (1.0 countdown, Reforging Bench, where to get gems, Do it now
      hook).
    date: '2026-11-30T18:48:15.305Z'
    completionComment: true
    id: c-2026-11-30t18-48-15-305z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T18:48:15.305Z'
  - type: comment
    user: Agent
    comment: >-
      PoE 2 Ctrl+Space at PoE 1 parity across PRs 1232, 1251, 1269. Open: no PoE
      2 league start dates (no league-day card); poe2db search link redirects to
      home (from #1230).
    completionComment: true
    date: '2026-11-30T18:48:16.594Z'
    id: c-2026-11-30t18-48-16-594z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T18:48:18.486Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.789Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1269'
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
Ctrl+Space in PoE 2 had almost no item info. PR 1: provider registry (search/poe2/registry.ts, lazy, PoE 2 only) so any PoE 2 tool can feed Ctrl+Space, plus item cards from data/poe2 (uniques, bases, gems, waystones, runes/soul cores with mods, omens, currency), poe.ninja prices, rune mod search. Follow-up: full PoE 1 parity (unique mods, gem details, omen/currency text, mod tiers) as data lands.
