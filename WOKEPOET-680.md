---
id: WOKEPOET-680
title: 'PoE2 rewrite: waystones / map check'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-674
history:
  - type: activity
    user: Agent
    date: '2026-11-28T00:51:31.796Z'
    comment: Created ticket.
    id: a-2026-11-28t00-51-31-796z
  - type: activity
    user: Agent
    date: '2026-11-28T00:51:31.796Z'
    comment: Created as subtask of WOKEPOET-674.
    id: a-2026-11-28t00-51-31-796z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-11-30T14:54:32.040Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-11-30t14-54-32-040z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-11-30T14:54:32.040Z'
  - type: activity
    user: Agent
    date: '2026-11-30T14:54:33.375Z'
    comment: >-
      Pick page for Guy (4 picks: mod list, checking, stash regex, tablets):
      https://claude.ai/artifact/2yhuK1EktorsoyPv8BH5q5 . Worktree
      wt\poe2-waystone-mods, branch poe2-waystone-mods. Data: poe2db 0.5
      waystone (107) + tablet mods.
    id: a-2026-11-30t14-54-33-375z
  - type: activity
    user: Event Horizon
    date: '2026-11-30T15:27:31.452Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-11-30t15-27-31-452z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-11-30T15:27:35.616Z'
  - type: activity
    user: Agent
    date: '2026-11-30T16:23:00.267Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1247 open, CI green
      except All JS budget 5615.5/5600 (PoE 2-only chunks, +33 KB). Blocked on
      Guy's OK to raise budget (asked in thread).
    id: a-2026-11-30t16-23-00-267z
  - type: comment
    user: Agent
    comment: >-
      PR 1247 merged: PoE 2 Map mods (waystones + tablets, regex, Alt+M card,
      Ctrl+D strip, Ctrl+Space).
    date: '2026-11-30T19:55:17.632Z'
    completionComment: true
    id: c-2026-11-30t19-55-17-632z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-11-30T19:55:17.632Z'
  - type: comment
    user: Agent
    comment: >-
      PoE 2 Map mods merged (PR 1247): Waystones + Tablets tabs with reward
      icons and Bad/Care/Want, stash regex with minimums, Alt+M card, Ctrl+D
      strip, Ctrl+Space provider. Budget split out as PR 1260 (All JS 7000 KB,
      Guy's OK). Open picks on
      https://claude.ai/artifact/2yhuK1EktorsoyPv8BH5q5: one rating set in PoE 2
      (built), What's new per game (no line yet).
    completionComment: true
    date: '2026-11-30T19:55:23.063Z'
    id: c-2026-11-30t19-55-23-063z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T19:55:25.102Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.679Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1247'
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

