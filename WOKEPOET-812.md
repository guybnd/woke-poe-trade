---
id: WOKEPOET-812
title: >-
  PoE 2 Session story: waystone maps, hideout time, toast, tonight's card (brief
  14)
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
    date: '2026-11-30T17:32:36.421Z'
    comment: Created ticket.
    id: a-2026-11-30t17-32-36-421z
  - type: activity
    user: Agent
    date: '2026-11-30T18:07:12.103Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1268 open; merge held for
      PRs 1234 and 1238. Picks:
      https://claude.ai/artifact/VfsViUJyJna6KYmnHhJBGS
    id: a-2026-11-30t18-07-12-103z
  - type: comment
    user: Agent
    comment: >-
      PR 1268 merged (b50c7c4). Session story works in PoE 2; picks pending on
      https://claude.ai/artifact/VfsViUJyJna6KYmnHhJBGS (A built).
    date: '2026-11-30T21:43:54.374Z'
    completionComment: true
    id: c-2026-11-30t21-43-54-374z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T21:43:54.374Z'
  - type: comment
    user: Agent
    comment: >-
      Session story works in PoE 2: waystone maps (T1-T16) and
      hideout/town/Realmgate time from PoE 2's area table, a toast per map,
      tonight's card, per-game story files, Ctrl+Space "this session"/"last
      maps". Picks pending on https://claude.ai/artifact/VfsViUJyJna6KYmnHhJBGS
      (A built). Open until a 1.0 log: claimable map hideouts, PoE 2 login line,
      league NPC lines.
    completionComment: true
    date: '2026-11-30T21:43:58.493Z'
    id: c-2026-11-30t21-43-58-493z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T21:43:59.273Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.629Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1268'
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
Port Session story to PoE 2 (parity brief 14). Branch poe2-session (wt\poe2-session), stacked on PR 1234 (ninja) and PR 1238 (Client.txt). Session analytics port stacks on this.

Pick page (A built): https://claude.ai/artifact/VfsViUJyJna6KYmnHhJBGS
