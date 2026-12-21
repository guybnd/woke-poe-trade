---
id: WOKEPOET-1131
title: Missing data hunt Dec 20 (PoE 1 + PoE 2)
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - data
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-20T11:09:50.001Z'
    comment: Created ticket.
    id: a-2026-12-20t11-09-50-001z
  - type: activity
    user: Agent
    date: '2026-12-20T11:34:48.620Z'
    comment: >-
      Pick page (9 questions): https://claude.ai/artifact/2TzYzJosk9VHkMvwnWgzzp
      (slug 0bddf1ae-2091-47b6-ada6-53cd1a930e25, choice/<id>). Batch fixes on
      branch data-hunt-1220.
    id: a-2026-12-20t11-34-48-620z
  - type: activity
    user: Agent
    date: '2026-12-20T12:44:33.364Z'
    comment: >-
      PR 1775 merged (1803073860): sure fixes from the hunt. Picks (all A,
      scarab B) being built in a follow-up PR.
    id: a-2026-12-20t12-44-33-364z
  - type: comment
    user: Agent
    comment: >-
      Shipped: PR 1775 (hunt sure fixes) + PR 1776 (Guy's picks:
      imbued/Scrying/Vaal transfigured/Screams prices, Essence tag + jewel
      tiers, retired old scarabs outside Standard/HC, PoE 2 Forgemarks from game
      files + old names gone). Both reviewed adversarially, CI green.
    date: '2026-12-20T15:00:08.163Z'
    completionComment: true
    id: c-2026-12-20t15-00-08-163z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-20T15:00:08.163Z'
  - type: activity
    user: Agent
    date: '2026-12-20T15:00:18.638Z'
    comment: Updated implementation link.
    id: a-2026-12-20t15-00-18-638z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-20T15:00:21.460Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:01.914Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1776'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Hunt for mods, items, bases, uniques, currencies, fragments the app doesn't know, parse, price or show. Compare against game files, trade/trade2 lists and poe.ninja categories; verify mods on live trade. Sure gaps in one batch PR, open questions on a pick page.
