---
id: WOKEPOET-925
title: 'Patch labels: keep them off the price line on the League chart'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - price-check
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-03T05:40:02.411Z'
    comment: Created ticket.
    id: a-2026-12-03t05-40-02-411z
  - type: activity
    user: Agent
    date: '2026-12-03T06:25:32.737Z'
    comment: Updated implementation link.
    id: a-2026-12-03t06-25-32-737z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1422. Patch labels on the price history chart now avoid the
      price line: each tries the top edge, then the bottom edge, then the gap
      between the lines. Last league's line only breaks ties. Labels are
      measured at the real text size. Both games. Tests: patch-marks.test.ts
      (28), patch-label-placement.spec.ts (3: PoE 1 at 100% and 130%, PoE 2).
    date: '2026-12-03T06:25:36.199Z'
    completionComment: true
    id: c-2026-12-03t06-25-36-199z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-03T06:25:36.200Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-03T06:25:38.531Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.225Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1422'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** Patch mark labels (e.g. "3.30.0c") can sit right on the price line's peak (The Doctor, around 15 Nov). Move the labels to the chart's top edge, or to whichever side the line isn't on, and keep the dashed mark.

Follow-up to WOKEPOET-903 (PR 1411), reported by the dev build owner 2026-12-03. Both games. Needs a fake-game check that labels don't overlap the line.
