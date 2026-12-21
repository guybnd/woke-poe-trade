---
id: WOKEPOET-755
title: One shared map runs tracker (Runs showed 0 maps with Session story off)
status: Released
priority: High
effort: L
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-29T11:55:41.446Z'
    comment: Created ticket.
    id: a-2026-11-29t11-55-41-446z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-11-29T11:55:52.289Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-11-29t11-55-52-289z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-11-29T11:55:52.289Z'
  - type: activity
    user: Agent
    date: '2026-11-29T12:00:19.153Z'
    comment: >-
      Scoped down: Runs now count maps from Client.txt via run-time.ts (same
      rule as Net worth's per hour), the larger of that and map history. The
      full single tracker for Session story / Drop counter / Death recap moved
      to WOKEPOET-756. Branch woke/map-runs.
    id: a-2026-11-29t12-00-19-153z
  - type: comment
    user: Agent
    comment: >-
      PR 1165 merged (bc2b85c7): Runs count maps from Client.txt too, larger of
      that and map history. Reviewed, all cloud checks green.
    date: '2026-11-29T12:31:45.094Z'
    completionComment: true
    id: c-2026-11-29t12-31-45-094z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-29T12:31:45.094Z'
  - type: comment
    user: Agent
    comment: >-
      Runs count maps from Client.txt too (run-time.ts, play-time rule), the
      larger of that and Session story's map history; glance cut fixed after
      review. Full shared tracker and untangling in WOKEPOET-756.
    completionComment: true
    date: '2026-11-29T12:31:55.386Z'
    id: c-2026-11-29t12-31-55-386z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-29T12:31:56.890Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.562Z'
needsAction: null
reviewState: approved
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1165'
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
A user (standalone, not admin, Client.txt right) saw every Net worth run at 0 maps. Runs read map counts only from Session story's map-history files, which only Session story's widget writes.

Build: one headless map tracker in shared code (one parser, one same-map rule), running whenever the game log is read, saving map-history. Session story, Net worth, Runs, Drop counter and Death recap read from it. Guy said build 2026-11-29.
