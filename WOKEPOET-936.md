---
id: WOKEPOET-936
title: >-
  Price check: tick several Chronicle rooms (and My temple) to price that exact
  temple
status: Released
priority: Medium
effort: S
assignee: unassigned
tags:
  - woke
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-03T12:44:02.250Z'
    comment: Created ticket.
    id: a-2026-12-03t12-44-02-250z
  - type: activity
    user: Agent
    date: '2026-12-03T12:44:04.306Z'
    comment: Updated implementation link.
    id: a-2026-12-03t12-44-04-306z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1435 (squash 5dba949fac). Chronicle rooms strip:

      - a tick box on each room drives one search for every ticked room, and
      ticks in a row make one search;

      - My temple ticks the Tier 3 rooms, the Apex and rooms poe.ninja prices at
      2x the median or more, and unticking it clears them;

      - each room line ends with a search icon (that room alone) and a bulk
      search icon (that room plus every ticked room);

      - the rooms leave the stat rows.

      Two adversarial reviews were addressed. CI is green, with startup JS at
      1639.6 of 1640 KB. PoE 2 is unaffected.
    date: '2026-12-03T14:11:14.250Z'
    completionComment: true
    id: c-2026-12-03t14-11-14-250z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-03T14:11:14.250Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-03T14:11:15.584Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.085Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1435'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Guy (thread 58fc274a): "can i not pick multiple rooms to price search my exact temple?" + follow-up "a tick box above for 'my temple' that ticks all 'important' mods".

Built in PR https://github.com/guybnd/woke-poe-trade/pull/1435 (branch chronicle-multi-room): tick boxes on the rooms strip are the price check's own room filters (one search for all ticked), My temple ticks Tier 3 + Apex + rooms poe.ninja prices at ≥2× median Chronicle; untick clears. PoE 1 only; PoE 2 has no temple strip.
