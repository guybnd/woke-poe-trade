---
id: WOKEPOET-1104
title: 'Price check (PoE 2): Rite of Passage spirit line has no mod row'
status: Released
priority: Medium
effort: XS
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-19T14:47:21.474Z'
    comment: Created ticket.
    id: a-2026-12-19t14-47-21-474z
  - type: activity
    user: Agent
    date: '2026-12-19T15:17:14.502Z'
    comment: Updated implementation link.
    id: a-2026-12-19t15-17-14-502z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1735. PoE 2 unique charms now use the unique price-check
      path, so Rite of Passage's spirit line gets a ticked row. Before, every
      Charm went to the exact preset, which keeps only implicits. Proof:
      rite-of-passage-spirit.test.ts fails 3 of 5 on master and passes 5 of 5 on
      the branch. Still open: (1) the spirit row also sets a minimum duration of
      about 14 s or more; (2) unique charms above 20% quality no longer get a
      quality chip.
    date: '2026-12-19T15:17:24.155Z'
    completionComment: true
    id: c-2026-12-19t15-17-24-155z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-19T15:17:24.155Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-19T15:17:25.606Z'
  - type: comment
    user: Agent
    comment: 'Guy, 2026-12-20: keep the duration minimum on the spirit row (as shipped).'
    date: '2026-12-20T01:40:51.207Z'
    selfAttested: true
    id: c-2026-12-20t01-40-51-207z
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.224Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1735'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** Unique charms (Rite of Passage) showed no row for their rolled "Possessed by Spirit Of The X" line, so you couldn't search by spirit. Fixed by sending unique charms down the unique preset path.

Every Charm took the "exact" preset in `create-presets.ts`, which keeps only implicits for a unique. Each spirit already has its own trade stat (explicit.stat_3463873033 for Ox, etc.).

Branch: fix/rite-of-passage-spirit. Test: renderer/test/woke/poe2/rite-of-passage-spirit.test.ts.
