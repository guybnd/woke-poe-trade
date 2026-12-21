---
id: WOKEPOET-934
title: 'Ctrl+Space anoints: show each oil''s icon (PoE 2: emotion)'
status: Released
priority: Low
effort: None
assignee: unassigned
tags:
  - ctrl-space
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-03T12:38:48.291Z'
    comment: Created ticket.
    id: a-2026-12-03t12-38-48-291z
  - type: activity
    user: Agent
    date: '2026-12-03T12:39:15.435Z'
    comment: Updated implementation link.
    id: a-2026-12-03t12-39-15-435z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1432 (7a80c96): Ctrl+Space anoint rows show each oil's game
      icon (PoE 2: each Distilled Emotion's) before its name, item tooltip +
      price on hover. E2E icon checks in both games; separate review clear; CI
      green.
    date: '2026-12-03T12:45:54.428Z'
    completionComment: true
    id: c-2026-12-03t12-45-54-428z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-03T12:45:54.428Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-03T12:46:00.576Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.133Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1432'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Guy's comment on the Ctrl+Space review page (thread 86e30724): "anoints should show the icon of the oils". The anoint rows from PR 1410 named the oils as text only. Each oil (PoE 2: Distilled Emotion) now shows its game art before its short name, in recipe order, with the item tooltip and price on hover. Branch anoint-oil-icons.
