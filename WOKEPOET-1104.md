---
id: WOKEPOET-1104
title: 'Price check (PoE 2): Rite of Passage spirit line has no mod row'
status: In Progress
priority: Medium
effort: XS
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-19T14:47:21.474Z'
    comment: Created ticket.
---
> **TL;DR:** Unique charms (Rite of Passage) showed no row for their rolled "Possessed by Spirit Of The X" line, so you couldn't search by spirit. Fixed by sending unique charms down the unique preset path.

Every Charm took the "exact" preset in `create-presets.ts`, which keeps only implicits for a unique. Each spirit already has its own trade stat (explicit.stat_3463873033 for Ox, etc.).

Branch: fix/rite-of-passage-spirit. Test: renderer/test/woke/poe2/rite-of-passage-spirit.test.ts.
