---
id: WOKEPOET-787
title: Overlay vanishes from Win+Shift+S snips
status: In Progress
priority: Medium
effort: S
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-11-30T11:52:39.808Z'
    comment: Created ticket.
---
> **TL;DR** Win+Shift+S (Snipping Tool) takes focus from PoE, and the overlay library hides the overlay on any game focus loss, so snips no longer show it. Fix: after Win+Shift+S / Print Screen, a hide waits 2 s (until the snip froze the screen); Alt+Tab still hides at once.

Cause: electron-overlay-window 4.1.0 `blur` → `electronWindow.hide()` (unchanged since 2022; no woke commit changed it). Likely Windows' snip UI started taking foreground before freezing.

Fix: main/src/windowing/snip-hold.ts, wired in OverlayWindow (wraps window.hide) and OverlayVisibility (keydown arms it). Branch fix/snip-keeps-overlay.
