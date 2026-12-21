---
id: WOKEPOET-866
title: 'PoE 2: one data refresh command + launch-day checklist'
status: Released
priority: High
effort: M
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-736
history:
  - type: activity
    user: Agent
    date: '2026-12-01T13:56:39.738Z'
    comment: Created ticket.
    id: a-2026-12-01t13-56-39-738z
  - type: activity
    user: Agent
    date: '2026-12-01T13:56:39.738Z'
    comment: Created as subtask of WOKEPOET-736.
    id: a-2026-12-01t13-56-39-738z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-01T13:56:42.401Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-01t13-56-42-401z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-01T13:56:42.401Z'
  - type: activity
    user: Event Horizon
    date: '2026-12-01T14:26:49.270Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-01t14-26-49-270z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-01T14:26:49.337Z'
  - type: activity
    user: Agent
    date: '2026-12-01T14:30:06.282Z'
    comment: Updated implementation link.
    id: a-2026-12-01t14-30-06-282z
  - type: comment
    user: Agent
    comment: >-
      Shipped PR 1355: npm run poe2-refresh
      (renderer/scripts/refresh-poe2-all.mjs) reruns every PoE 2 data build,
      reports new/removed/changed ids, fails on shape changes
      (testing/fixtures/poe2-data-shapes.json, guarded by
      poe2-data-shapes.test.ts). Launch-day checklist
      renderer/scripts/poe2-launch-day.md. 0.5 dry run reproduces every file.
    date: '2026-12-01T14:30:06.595Z'
    completionComment: true
    id: c-2026-12-01t14-30-06-595z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-01T14:30:06.595Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T14:30:09.417Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.973Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1355'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
npm run poe2-refresh: reruns every PoE 2 data build (EE2, trade2 sync, RePoE areas, Exile-UI route, GGG tree, poe2wiki, poe2db x4, poe.ninja shape check, PoE 2 tests), prints a diff report (new/removed/changed ids, versions) and fails on shape changes. Shape baseline in testing/fixtures/poe2-data-shapes.json guarded by poe2-data-shapes.test.ts. Checklist: renderer/scripts/poe2-launch-day.md. Dry-run on 0.5 data. Overnight, coordinator brief (pick page VKhLvZkvJZ9LaFaumQh6Y6 choice/v10).
