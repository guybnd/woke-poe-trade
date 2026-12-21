---
id: WOKEPOET-787
title: Overlay vanishes from Win+Shift+S snips
status: Released
priority: Medium
effort: S
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-30T11:52:39.808Z'
    comment: Created ticket.
    id: a-2026-11-30t11-52-39-808z
  - type: comment
    user: Agent
    comment: >-
      PR 1211 merged (checks green, separate review done, 2 fixes from it
      applied).
    date: '2026-11-30T12:20:58.768Z'
    completionComment: true
    id: c-2026-11-30t12-20-58-768z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T12:20:58.768Z'
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1211: after Win+Shift+S or plain Print Screen the overlay's hide
      waits 2 s, so the snip captures it; Alt+Tab still hides at once. Cause was
      the overlay library's hide-on-game-blur (no woke change); a Windows snip
      change is the likely trigger, unconfirmed. Needs a live snip test by Guy.
    completionComment: true
    date: '2026-11-30T12:21:02.311Z'
    id: c-2026-11-30t12-21-02-311z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T12:21:03.364Z'
  - type: activity
    user: Agent
    date: '2026-11-30T12:50:13.623Z'
    comment: >-
      Take 2: Guy's Snipping Tool takes many seconds to start, so the 2 s hold
      failed. PR 1215 merged: after the snip keys a PowerShell foreground
      watcher runs; the overlay stays while SnippingTool/ScreenClippingHost is
      in front, waits 3 s through the shell, hides 300 ms after another program.
      Dev build restarted on master. Live test pending; log lines "Screen snip:
      X in front" show what Windows put in front.
    id: a-2026-11-30t12-50-13-623z
  - type: activity
    user: Agent
    date: '2026-11-30T12:53:00.249Z'
    comment: Updated implementation link.
    id: a-2026-11-30t12-53-00-249z
  - type: activity
    user: Agent
    date: '2026-11-30T12:53:01.249Z'
    comment: >-
      Guy confirmed on the dev build that snips include the overlay now (PR
      1215). Worktree sweep ran.
    id: a-2026-11-30t12-53-01-249z
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.134Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1215'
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
> **TL;DR** Win+Shift+S (Snipping Tool) takes focus from PoE, and the overlay library hides the overlay on any game focus loss, so snips no longer show it. Fix: after Win+Shift+S / Print Screen, a hide waits 2 s (until the snip froze the screen); Alt+Tab still hides at once.

Cause: electron-overlay-window 4.1.0 `blur` → `electronWindow.hide()` (unchanged since 2022; no woke commit changed it). Likely Windows' snip UI started taking foreground before freezing.

Fix: main/src/windowing/snip-hold.ts, wired in OverlayWindow (wraps window.hide) and OverlayVisibility (keydown arms it). Branch fix/snip-keeps-overlay.
