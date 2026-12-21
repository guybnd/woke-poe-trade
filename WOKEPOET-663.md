---
id: WOKEPOET-663
title: 'PoE2 2: detect the game at launch, with a Settings override'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-661
history:
  - type: activity
    user: Agent
    date: '2026-11-28T00:51:08.146Z'
    comment: Created ticket.
    id: a-2026-11-28t00-51-08-146z
  - type: activity
    user: Agent
    date: '2026-11-28T00:51:08.146Z'
    comment: Created as subtask of WOKEPOET-661.
    id: a-2026-11-28t00-51-08-146z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-11-30T14:22:46.134Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-11-30t14-22-46-134z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-11-30T14:22:46.134Z'
  - type: activity
    user: Agent
    date: '2026-11-30T14:22:50.652Z'
    comment: >-
      Branch game-autodetect: Auto by default (gameChosen flag migrates old
      'poe1' saves), fast Get-Process check by exe folder/title instead of
      tasklist /V (hung >2 min on Guy's PC), PoE 1 tools out of All tools in PoE
      2. Switching still restarts the app (overlay attaches to one window title
      for good).
    id: a-2026-11-30t14-22-50-652z
  - type: activity
    user: Event Horizon
    date: '2026-11-30T14:52:56.003Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-11-30t14-52-56-003z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-11-30T14:52:56.016Z'
  - type: comment
    user: Agent
    comment: >-
      Merged as PR 1222: Auto by default, fast Get-Process game check, PoE 1
      tools out of All tools in PoE 2.
    date: '2026-11-30T15:01:51.414Z'
    completionComment: true
    id: c-2026-11-30t15-01-51-414z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-11-30T15:01:51.414Z'
  - type: activity
    user: Agent
    date: '2026-12-01T16:37:03.733Z'
    comment: Updated implementation link.
    id: a-2026-12-01t16-37-03-733z
  - type: comment
    user: Agent
    comment: >-
      Board cleanup: merged as PR 1222 (game detect at launch, Settings
      override).
    date: '2026-12-01T16:37:06.120Z'
    completionComment: true
    id: c-2026-12-01t16-37-06-120z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T16:37:06.120Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.939Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1222'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Detect PoE1 vs PoE2 at launch; Settings override.
