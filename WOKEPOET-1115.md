---
id: WOKEPOET-1115
title: >-
  Expedition Solver card (PoE 2): uncentred step circles, tall lines, legend
  marks, Empty.
status: Released
priority: None
effort: S
assignee: unassigned
tags:
  - ui
  - bug
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-20T00:50:27.541Z'
    comment: Created ticket.
    id: a-2026-12-20t00-50-27-541z
  - type: activity
    user: Agent
    date: '2026-12-20T01:29:36.726Z'
    comment: Updated implementation link.
    id: a-2026-12-20t01-29-36-726z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR #1749 (cbcc20eb2). On the Expedition Solver card, the step
      circles now sit on their first line at any text size, whole and with
      centred digits. Lines are at 1.35. The star stays in its cell and the
      legend column scales with text size. "Empty." and the message lines use
      the card's size and padding. The spec measures all of this at 100% and
      130%; it failed on master and passes on the branch.
    date: '2026-12-20T01:29:41.743Z'
    completionComment: true
    id: c-2026-12-20t01-29-41-743z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-20T01:29:41.743Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-20T01:29:46.457Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.224Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1749'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR** Guy saw "some uncentered stuff" on the Expedition Solver dock card. Fix the alignment only (no design change). PR #1749.

- Step circles sit high and left, with their digits off-centre and the circle clipped.
- The intro and step text have about double line height.
- The legend marks are off their column; the star spills out of its cell.
- "Empty." is bigger and indented differently.
