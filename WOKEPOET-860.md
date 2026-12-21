---
id: WOKEPOET-860
title: 'League start mode: first 3 days show all currency, cap strictness'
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
    date: '2026-12-01T09:53:12.962Z'
    comment: Created ticket.
    id: a-2026-12-01t09-53-12-962z
  - type: activity
    user: Agent
    date: '2026-12-01T09:53:12.962Z'
    comment: Created as subtask of WOKEPOET-856.
    id: a-2026-12-01t09-53-12-962z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-01T09:59:59.860Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-01t09-59-59-860z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-01T09:59:59.860Z'
  - type: activity
    user: Agent
    date: '2026-12-01T10:02:27.493Z'
    comment: >-
      Pick page (show/cap/scope/end):
      https://claude.ai/artifact/V2GnPnCF9T9whBz8hBneZW — building the A picks
      meanwhile on branch league-start-mode.
    id: a-2026-12-01t10-02-27-493z
  - type: activity
    user: Agent
    date: '2026-12-01T10:43:32.140Z'
    comment: Updated implementation link.
    id: a-2026-12-01t10-43-32-140z
  - type: comment
    user: Agent
    comment: >-
      PR 1344 merged: league start mode. For a new league's first 3 days every
      Currency and Fragments row shows and Strictness is capped at Semi-strict.
      It ends early once poe.ninja currency settles, and a chip beside
      Strictness turns it off. PoE 1 only, with a game check; PoE 2 is tested
      and the mode never turns on there. Picks page
      https://claude.ai/artifact/V2GnPnCF9T9whBz8hBneZW: the A options are built
      and Guy's picks are pending.
    date: '2026-12-01T10:43:38.107Z'
    completionComment: true
    id: c-2026-12-01t10-43-38-107z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-01T10:43:38.107Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T10:43:41.641Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.055Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1344'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR** Guy picked A: for a new league's first 3 days, all currency shows and Strictness is capped, then it turns off once poe.ninja data is solid. Builds on day-1 prices.
