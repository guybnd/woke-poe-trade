---
id: WOKEPOET-1070
title: >-
  Loot filter (PoE 2): Gear weights skips traps (Hook Trap → Everything else ›
  Rares)
status: Released
priority: Medium
effort: XS
assignee: unassigned
tags:
  - loot-filter
  - poe2
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-19T03:44:47.234Z'
    comment: Created ticket.
    id: a-2026-12-19t03-44-47-234z
  - type: activity
    user: Agent
    date: '2026-12-19T03:50:45.646Z'
    comment: Updated implementation link.
    id: a-2026-12-19t03-50-45-646z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1709 (91db5a6): PoE 2 Gear weights now covers Traps. A new
      audit test (gear-weight-classes.test.ts) checks every gear base in both
      games: Traps was the only class missing in PoE 2, and PoE 1 had none. CI
      green.
    date: '2026-12-19T03:50:50.404Z'
    completionComment: true
    id: c-2026-12-19t03-50-50-404z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-19T03:50:50.404Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-19T03:50:53.050Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.661Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1709'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** PoE 2's gear weight class list left out Traps, so a rare Hook Trap fell to Everything else › Rares. Traps added; audit test confirms no other class is missing in either game.

Guy 2026-12-19: rare Hook Trap at AL 81 showed "Woke Everything else › Rares" instead of a Gear weights rule.

Cause: `GEAR_CLASSES_POE2` in `renderer/src/web/woke/loot-filter/weights.ts` filtered out 'Traps' (from PR 1500), while Gear weights still ranks traps (Hook Trap R2).

Fix: PR https://github.com/guybnd/woke-poe-trade/pull/1709, plus `renderer/test/woke/gear-weight-classes.test.ts` (per-game audit: every gear base's class is weighed).
