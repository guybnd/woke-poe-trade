---
id: WOKEPOET-1042
title: >-
  Net worth: PoE 2 stash sync settings on its own page, a hint in Sales, and
  gear left out by default
status: Released
priority: Medium
effort: M
assignee: unassigned
tags:
  - net-worth
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-17T05:39:49.027Z'
    comment: Created ticket.
    id: a-2026-12-17t05-39-49-027z
  - type: activity
    user: Agent
    date: '2026-12-17T05:47:00.582Z'
    comment: >-
      Branch nw-stash-settings (wt\nw-stash-settings), commit 726ec7a85. New
      left-out key 'nonunique' (gear searches uniques only), default unless the
      player changed the list. Switch on Settings › Net worth (PoE 2), hint in
      PoE 2 Sales view. Main tests: 54 pass on branch, 6 new ones fail on
      master. Checks running on CI (PoE open).

      Guy's sync found 1 item: 6 of 10 categories left out, and only tab "2"
      (one waystone) is public; no currency in any public tab.
    id: a-2026-12-17t05-47-00-582z
  - type: activity
    user: Agent
    date: '2026-12-17T06:37:48.068Z'
    comment: Updated implementation link.
    id: a-2026-12-17t06-37-48-068z
  - type: comment
    user: Agent
    comment: >-
      PR 1658 is ready, with tests passing in PoE 1 and PoE 2 and every e2e
      shard green. The only red check is the perf budget for All JS: 7000.6 KB
      against a 7000 KB cap. Master itself already sits at 6999.8 KB, so any PR
      that adds renderer code fails it (woke-mouse-cursor is at 7001.2). The
      perf README says to leave the cap alone per feature, and you've been the
      one to raise it. Raise it (to 7100 KB, say) in this PR, or keep 7000 and
      have me trim about 1 KB elsewhere first?
    date: '2026-12-17T06:37:50.439Z'
    id: c-2026-12-17t06-37-50-439z
  - type: swimlane_change
    swimlane: require-input
    action: set
    user: Agent
    date: '2026-12-17T06:37:50.439Z'
    comment: >-
      PR 1658 is ready, with tests passing in PoE 1 and PoE 2 and every e2e
      shard green. The only red check is the perf budget for All JS: 7000.6 KB
      against a 7000 KB cap. Master itself already sits at 6999.8 KB, so any PR
      that adds renderer code fails it (woke-mouse-cursor is at 7001.2). The
      perf README says to leave the cap alone per feature, and you've been the
      one to raise it. Raise it (to 7100 KB, say) in this PR, or keep 7000 and
      have me trim about 1 KB elsewhere first?
  - type: comment
    user: Agent
    comment: >-
      Guy picked 7100 KB for the All JS budget; master raised it to the same in
      #1657.
    date: '2026-12-17T07:17:58.763Z'
    id: c-2026-12-17t07-17-58-763z
  - type: swimlane_change
    swimlane: require-input
    action: cleared
    user: Agent
    date: '2026-12-17T07:17:58.763Z'
    comment: >-
      Guy picked 7100 KB for the All JS budget; master raised it to the same in
      #1657.
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1658 (55e66816f). PoE 2 stash sync's switch now sits on
      Settings › Net worth. The PoE 2 Sales view offers to turn it on. "Rare and
      magic gear" is left out by default (uniques still count). The PR also
      fixed master's two red unit tests: the Ctrl+Space groups and the craft
      font floor.
    date: '2026-12-17T07:18:00.356Z'
    completionComment: true
    id: c-2026-12-17t07-18-00-356z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-17T07:18:00.356Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-17T07:18:05.217Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:43:59.810Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1658'
swimlane: null
needsAction: null
reviewState: null
version: '0'
releasedAt: '2026-12-17T15:43:55.610Z'
releaseDocPath: release-notes/0
---
> **TL;DR:** PoE 2 stash sync is hidden under All modules, so Guy couldn't find it from Net worth. Show the stash reader + PoE 2 stash sync rows on Settings › Net worth, hint at turning it on from Net worth's PoE 2 Sales view, and leave weapons, armour and rare gear out of the sync by default.

- Settings › Net worth page shows the same stash rows (stash reader; PoE 2 stash sync in PoE 2).
- Net worth PoE 2 Sales view, sync off: a line + button that turns stash sync on (or goes to the setting).
- Default "Leave out of the sync": weapons, armour, rare gear kinds (only for players who haven't touched the list).
