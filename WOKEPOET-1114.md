---
id: WOKEPOET-1114
title: 'Icon row slots: nicer look (outline, translucent ground, readout plate)'
status: Require Input
priority: None
effort: None
assignee: unassigned
tags:
  - polish
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-20T00:48:38.651Z'
    comment: Created ticket.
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
