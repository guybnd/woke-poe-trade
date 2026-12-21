---
id: WOKEPOET-1114
title: 'Icon row slots: nicer look (outline, translucent ground, readout plate)'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - polish
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-20T00:48:38.651Z'
    comment: Created ticket.
    id: a-2026-12-20t00-48-38-651z
  - type: activity
    user: Agent
    date: '2026-12-20T01:16:26.092Z'
    comment: Updated implementation link.
    id: a-2026-12-20t01-16-26-092z
  - type: comment
    user: Agent
    comment: >-
      Shipped Guy's picks: A Smoked slot (half-strength art over a see-through
      warm tint, bronze line inside, dark edge outside) on the icon row and
      toolbar, and A One plate for readouts, in PR 1750 (squash 955e0a381). The
      off-centre bug was PoE 2's slot.png margin, fixed first in PR 1748. CI is
      green in PoE 1 and PoE 2. The four review findings were fixed before
      merge.
    date: '2026-12-20T01:16:29.192Z'
    completionComment: true
    id: c-2026-12-20t01-16-29-192z
  - type: status_change
    from: Require Input
    to: Ready
    user: Agent
    date: '2026-12-20T01:16:29.192Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-20T01:16:31.182Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.278Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1750'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** Guy found the new bag-slot icon row "kinda ugly". The pick page has 4 slot looks and 3 ways to place a readout such as Reload, each shown in PoE 1 and PoE 2 over busy game backgrounds. The off-centre bug is fixed separately in PR 1748.

Pick page: https://claude.ai/artifact/Bj2Nyo3EnkHfrCMrUoCPMS

- **Q1, the slot:**
  - A Smoked slot (recommended)
  - B Glass well
  - C Bronze ring
  - D Lifted art
- **Q2, the readout:**
  - A One plate (recommended)
  - B Tab beside
  - C Caption under

The build waits for Guy's picks. It changes `dock/DockIcon.vue` (art rules), and the toolbar's `.ic` slots follow the same Q1 pick.
