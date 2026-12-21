---
id: WOKEPOET-761
title: 'Loot filter: one Strictness (per-slot min price, lowest step, overrides)'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-29T13:52:23.368Z'
    comment: Created ticket.
    id: a-2026-11-29t13-52-23-368z
  - type: activity
    user: Agent
    date: '2026-11-29T15:10:28.167Z'
    comment: >-
      PR 1 merged: https://github.com/guybnd/woke-poe-trade/pull/1169 (per-slot
      min price, fixed step prices, migration). Next: PR 2 (stack bar C3, Always
      on page A1, Lowest step, wording), PR 3 (overrides chip/note, Gear G2a,
      save toast).
    id: a-2026-11-29t15-10-28-167z
  - type: comment
    user: Agent
    comment: >-
      All four PRs merged: #1169 per-slot min price, #1176 stack bar, #1177
      Always on page, #1179 overrides chip, own-steps hint, Gear Small at high
      lines, save notes.
    date: '2026-11-29T15:56:49.458Z'
    completionComment: true
    id: c-2026-11-29t15-56-49-458z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-29T15:56:49.458Z'
  - type: comment
    user: Agent
    comment: >-
      One Strictness shipped in four PRs: #1169 (per-slot min price, fixed step
      prices, migration), #1176 (stack bar on Loot rows), #1177 (Always on
      page), #1179 (overrides chip, own-steps hint, Gear Small at high lines,
      save notes).
    completionComment: true
    date: '2026-11-29T15:56:54.975Z'
    id: c-2026-11-29t15-56-54-975z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-29T15:56:55.690Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.441Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1179'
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
From the strictness audit (thread "Audit loot filter strictness"). Guy's picks: F1 per-slot min price (0.05/0.1/0.2/0.42/0.9/1.9/4c a slot), fixed step prices, section Price bias + Lowest step, Always sections last, overrides chip + one-time note (B2), K2 hint, G2a Gear Normal ≥ line+10, wording glossary.

PR 1: https://github.com/guybnd/woke-poe-trade/pull/1169 (per-slot floor + migration).
