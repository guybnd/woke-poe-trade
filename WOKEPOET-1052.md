---
id: WOKEPOET-1052
title: 'Tab look: redesign tool-window tabs (pick page)'
status: Released
priority: None
effort: M
assignee: unassigned
tags: []
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-17T10:04:30.102Z'
    comment: Created ticket.
    id: a-2026-12-17t10-04-30-102z
  - type: activity
    user: Agent
    date: '2026-12-17T10:09:41.291Z'
    comment: Updated implementation link.
    id: a-2026-12-17t10-09-41-291z
  - type: status_change
    from: Require Input
    to: In Progress
    user: Agent
    date: '2026-12-17T10:09:41.786Z'
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1671: Guy's picks, tabs as a lit underline (B), switches
      stay buttons with the same glow bar. Bronze/gold in PoE 1, steel in PoE 2.
      Review fixes: no hover box on tabs, Base ranks lane colour kept, mode
      track glow. CI green incl. PoE 1 and PoE 2 fake-game specs.
    date: '2026-12-17T10:35:49.750Z'
    completionComment: true
    id: c-2026-12-17t10-35-49-750z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-17T10:35:49.750Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-17T10:35:52.337Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:43:57.271Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1671'
needsAction: null
reviewState: null
version: '0'
releasedAt: '2026-12-17T15:43:55.610Z'
releaseDocPath: release-notes/0
---
> **TL;DR:** The tabs in Woke's tool windows (WTabs, 16 tools) look cheap. Guy is picking a new style on the pick page; then build it for PoE 1 and PoE 2.

Pick page: https://claude.ai/artifact/T49bwBhUUknBzkaNXznQRf
Options: A gem panel tabs (recommended, like PoE 2's skill gem panel), B lit underline, C header plaque, D stone tabs cleaned up. Q2: whether the small switches (WSegmented, 45 places) follow the new style.
Code: renderer/src/web/woke/ui/WTabs.vue, controls.css (game look tabs), poe-content.css (art tabs).
