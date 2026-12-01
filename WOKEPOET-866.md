---
id: WOKEPOET-866
title: 'PoE 2: one data refresh command + launch-day checklist'
status: In Progress
priority: High
effort: M
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: claude-code@guy-pc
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
needsAction: null
claim:
  holder: claude-code@guy-pc
  claimedAt: '2026-12-01T13:56:42.401Z'
  expiresAt: '2026-12-01T14:26:42.401Z'
---
npm run poe2-refresh: reruns every PoE 2 data build (EE2, trade2 sync, RePoE areas, Exile-UI route, GGG tree, poe2wiki, poe2db x4, poe.ninja shape check, PoE 2 tests), prints a diff report (new/removed/changed ids, versions) and fails on shape changes. Shape baseline in testing/fixtures/poe2-data-shapes.json guarded by poe2-data-shapes.test.ts. Checklist: renderer/scripts/poe2-launch-day.md. Dry-run on 0.5 data. Overnight, coordinator brief (pick page VKhLvZkvJZ9LaFaumQh6Y6 choice/v10).
