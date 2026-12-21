---
id: WOKEPOET-872
title: >-
  PoE 2 shadow filter: close NeverSink gaps (rares by base, exotic bases,
  unpriced currency)
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-853
history:
  - type: activity
    user: Agent
    date: '2026-12-01T16:43:06.333Z'
    comment: Created ticket.
    id: a-2026-12-01t16-43-06-333z
  - type: activity
    user: Agent
    date: '2026-12-01T16:43:06.333Z'
    comment: Created as subtask of WOKEPOET-853.
    id: a-2026-12-01t16-43-06-333z
  - type: activity
    user: Agent
    date: '2026-12-01T17:02:06.897Z'
    comment: Updated implementation link.
    id: a-2026-12-01t17-02-06-897z
  - type: comment
    user: Agent
    comment: >-
      PR 1367 merged: own base-ranks2.json, rare bands by rank per strictness,
      exotic bases at any rarity, unpriced items beam. Rares in maps 1470 -> 43
      disagreements per level; currency/omens/runes/lineage cut to about a
      third. Switch untouched (locked).
    date: '2026-12-01T17:02:08.151Z'
    completionComment: true
    id: c-2026-12-01t17-02-08-151z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-01T17:02:08.151Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T17:02:11.425Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.771Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1367'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Follow-up to WOKEPOET-853. Our own PoE 2 filter (shadow, beside NeverSink 2) disagreed most on: rares by base (ours: ilvl>=82 from Strict), exotic bases (ours hid normal/magic ones in maps), unpriced stackables (ours: Temp beam, NeverSink: lasting beam). Scope: loot-filter/poe2/shadow/ only. Done = disagreement counts down per level, Switch stays locked.
