---
id: WOKEPOET-1043
title: 'Ctrl+Space: weapon dps, xp penalty, price history, item compare (B picks)'
status: Released
priority: Medium
effort: M
assignee: unassigned
tags:
  - search
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-17T05:47:24.010Z'
    comment: Created ticket.
    id: a-2026-12-17t05-47-24-010z
  - type: activity
    user: Agent
    date: '2026-12-17T05:47:31.400Z'
    comment: Updated implementation link.
    id: a-2026-12-17t05-47-31-400z
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1653 with CI green. In PoE 1 and PoE 2: weapon DPS, XP (PoE 1
      with the formula and the over-70 adjustment, PoE 2 the level gap only),
      price history from poe.ninja's day and week points, and a two-item compare
      with mods lined up. It adds 4 What's new lines, a release note, unit tests
      (dps-xp 7, price-compare 5), and a fake-game spec in both games. Passive
      cards no longer count as items, which fixes the flaky tooltip gate.
    date: '2026-12-17T05:47:33.638Z'
    completionComment: true
    id: c-2026-12-17t05-47-33-638z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-17T05:47:33.638Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-17T05:47:34.243Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:01.084Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1653'
needsAction: null
reviewState: null
version: '0'
releasedAt: '2026-12-17T15:43:55.610Z'
releaseDocPath: release-notes/0
---
> **TL;DR:** Ctrl+Space now answers "dps 45-87 1.5", "xp 92 t16", "mageblood history" and "mageblood vs headhunter", in PoE 1 and PoE 2. These are Guy's B picks from 17 Dec. PoE 2's XP card shows only the level gap, because its penalty isn't published.

The PR also stops passive tree results from counting as items, which fixes a flaky tooltip gate on PoE 2's "Magnum Opus" notable.

PR: https://github.com/guybnd/woke-poe-trade/pull/1653. Follows WOKEPOET-1041.
