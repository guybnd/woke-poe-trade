---
id: WOKEPOET-1077
title: >-
  Craft: roll bars on hover with range ends; bar no longer vanishes after
  setting a roll
status: Released
priority: None
effort: S
assignee: unassigned
tags:
  - craft
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-19T05:06:42.844Z'
    comment: Created ticket.
    id: a-2026-12-19t05-06-42-844z
  - type: activity
    user: Agent
    date: '2026-12-19T05:36:21.037Z'
    comment: Updated implementation link.
    id: a-2026-12-19t05-36-21-037z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1710 (squash e68c3fd9a): Craft roll bars show only on
      mod-row hover, with the roll's low/high beside each bar, two-roll lines
      fit, and the bar stays after a roll is set. PoE 1 + PoE 2 covered in
      craft-polish.spec.ts; the new test fails on master at the vanishing bar.
    date: '2026-12-19T05:36:23.883Z'
    completionComment: true
    id: c-2026-12-19t05-36-23-883z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-19T05:36:23.883Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-19T05:36:25.910Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.660Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1710'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** Craft item card roll bars show only on mod-row hover, with the roll's low/high numbers beside each bar, and stay visible after you set a roll (bug: they hid until the next action).

Guy, 19 Dec. PR https://github.com/guybnd/woke-poe-trade/pull/1710 (branch craft-roll-hover). PoE 1 + PoE 2 covered in testing/e2e/craft-polish.spec.ts.
