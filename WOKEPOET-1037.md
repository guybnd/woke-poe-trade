---
id: WOKEPOET-1037
title: Smaller gear step from Strict to Very strict (PoE 1 + PoE 2)
status: Released
priority: None
effort: S
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-16T14:54:13.843Z'
    comment: Created ticket.
    id: a-2026-12-16t14-54-13-843z
  - type: activity
    user: Agent
    date: '2026-12-16T14:54:33.437Z'
    comment: Updated implementation link.
    id: a-2026-12-16t14-54-33-437z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR #1638: gear line at Very strict 34 → 24 (PoE 2) and 44 → 31
      (PoE 1); PoE 2 Uber 40 → 34. rare-stages and PoE 1 corpus re-accepted (131
      items one level longer), NeverSink gap budget 6845.
    date: '2026-12-16T15:18:47.523Z'
    completionComment: true
    id: c-2026-12-16t15-18-47-523z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-16T15:18:47.523Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-16T15:18:49.059Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:04.086Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1638'
needsAction: null
reviewState: null
version: '0'
releasedAt: '2026-12-17T15:43:55.610Z'
releaseDocPath: release-notes/0
---
> **TL;DR:** Very strict's rare/magic gear line now sits between Strict's and Uber's instead of a ~4–6× jump. PoE 2: 15 → 24 → 34 (Uber) → Uber plus unchanged. PoE 1: Very strict 44 → 31.

Guy 2026-12-17: "the jump between strict and very strict is quite significant. does it make sense to jump from show 15+ to show 34+?" Agreed to smooth it.
