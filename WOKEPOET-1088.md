---
id: WOKEPOET-1088
title: 'Expedition Solver: clearer dock card (Watch button, 3 steps, marks legend)'
status: Released
priority: Medium
effort: S
assignee: unassigned
tags:
  - ui
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-19T10:29:55.347Z'
    comment: Created ticket.
    id: a-2026-12-19t10-29-55-347z
  - type: activity
    user: Agent
    date: '2026-12-19T10:34:30.131Z'
    comment: >-
      Picks in (B revised + name A, pick page
      https://claude.ai/artifact/STfLR1XPZqYExuBnbquPbr). Built on branch
      expedition-card (worktree wt\expedition-card); CI checks and an
      adversarial review running.
    id: a-2026-12-19t10-34-30-131z
  - type: activity
    user: Agent
    date: '2026-12-19T11:31:02.157Z'
    comment: Updated implementation link.
    id: a-2026-12-19t11-31-02-157z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1725 (merged 4ad99470): Expedition Solver dock card (PoE 2)
      with a Passive / Always on switch, three technical steps, marks legend
      under step 2, list renamed "Taking to the next Remnant" with a Clear list
      row. Proof: testing/e2e/runeshape-card.spec.ts (2 passed),
      runeshape-scan.spec.ts incl. the PoE 1 check unchanged.
    date: '2026-12-19T11:35:29.360Z'
    completionComment: true
    id: c-2026-12-19t11-35-29-360z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-19T11:35:29.360Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-19T11:35:35.027Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.502Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1725'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR** Rewrite the Expedition Solver dock card (PoE 2) to Guy's pick B: a Watch/Stop button, three technical steps with the marks legend under step 2, and the list renamed "Taking to the next Remnant".

Pick page: https://claude.ai/artifact/STfLR1XPZqYExuBnbquPbr (layout B revised, name A).
