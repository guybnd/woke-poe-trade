---
id: WOKEPOET-859
title: 'Drop corpus: real PoE 1 drops with expected steps, checked on every PR'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-856
history:
  - type: activity
    user: Agent
    date: '2026-12-01T09:53:12.118Z'
    comment: Created ticket.
    id: a-2026-12-01t09-53-12-118z
  - type: activity
    user: Agent
    date: '2026-12-01T09:53:12.118Z'
    comment: Created as subtask of WOKEPOET-856.
    id: a-2026-12-01t09-53-12-118z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-01T09:54:23.680Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-01t09-54-23-680z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-01T09:54:23.680Z'
  - type: activity
    user: Event Horizon
    date: '2026-12-01T10:25:28.119Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-01t10-25-28-119z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-01T10:25:37.523Z'
  - type: activity
    user: Agent
    date: '2026-12-01T10:38:35.987Z'
    comment: >-
      Corpus PR https://github.com/guybnd/woke-poe-trade/pull/1346 (1,252 drops,
      CI running). Open looks pick page:
      https://claude.ai/artifact/UpVkVm85kKn8nvyzMcBnmy (choice/maps,
      choice/viscera).
    id: a-2026-12-01t10-38-35-987z
  - type: activity
    user: Agent
    date: '2026-12-01T10:50:45.856Z'
    comment: Updated implementation link.
    id: a-2026-12-01t10-50-45-856z
  - type: comment
    user: Agent
    comment: >-
      Shipped PR 1346: 1,252 real PoE 1 drops with expected steps, run through a
      fresh profile's saved filter at frozen Covens prices in the unit job. No
      clearly wrong step found. Open picks (maps look, Greater Viscera) on
      https://claude.ai/artifact/UpVkVm85kKn8nvyzMcBnmy, owned by this thread.
    date: '2026-12-01T10:50:49.207Z'
    completionComment: true
    id: c-2026-12-01t10-50-49-207z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-01T10:50:49.207Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T10:50:50.177Z'
  - type: activity
    user: Agent
    date: '2026-12-01T12:19:57.231Z'
    comment: >-
      Picks read: maps A built and merged in PR 1348
      (https://github.com/guybnd/woke-poe-trade/pull/1348); viscera A = no
      change.
    id: a-2026-12-01t12-19-57-231z
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.023Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1346'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR** Guy picked A: a few hundred real PoE 1 drops (fixtures/logs) with the step each should get at default settings and fixed prices, run through the compiled filter in unit tests on every PR.
