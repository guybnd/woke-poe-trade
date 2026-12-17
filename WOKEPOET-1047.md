---
id: WOKEPOET-1047
title: >-
  Craft: use the empty left side (essence grid, held outcomes, craft log,
  sticky) + orb let-go fix
status: Released
priority: None
effort: M
assignee: unassigned
tags:
  - craft
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-17T07:35:45.094Z'
    comment: Created ticket.
    id: a-2026-12-17t07-35-45-094z
  - type: activity
    user: Agent
    date: '2026-12-17T07:35:47.343Z'
    comment: Updated implementation link.
    id: a-2026-12-17t07-35-47-343z
  - type: comment
    user: Agent
    comment: >-
      Shipped: PR 1656 (let go of a picked orb, roll bars drag freely) and PR
      1661 (essence grid under the card, Vaal outcomes under the held orb,
      folded craft log, sticky left column, real essence icon + framed grades,
      sides beside each other from 36rem, no repeated range tooltip). Tested in
      PoE 1 and PoE 2 (unit + fake-game), CI green. Main and dev clones on
      master f961efbc4.
    date: '2026-12-17T07:35:51.112Z'
    completionComment: true
    id: c-2026-12-17t07-35-51-112z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-17T07:35:51.112Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-17T07:35:59.377Z'
  - type: comment
    user: Agent
    comment: >-
      Follow-up shipped: https://github.com/guybnd/woke-poe-trade/pull/1663
      (left column scrolls within the window; narrower left column and one-line
      mod rows). PoE 1 + PoE 2 fake-game spec, CI green.
    date: '2026-12-17T08:04:39.965Z'
    selfAttested: true
    id: c-2026-12-17t08-04-39-965z
  - type: comment
    user: Agent
    comment: >-
      Follow-up shipped: https://github.com/guybnd/woke-poe-trade/pull/1667
      (Essence button lit only when one is held; another pick folds the grid;
      PoE 2 one essence modifier per item, Guy's rule, not checked in game).
    date: '2026-12-17T09:45:39.656Z'
    selfAttested: true
    id: c-2026-12-17t09-45-39-656z
  - type: comment
    user: Agent
    comment: >-
      Follow-up shipped: https://github.com/guybnd/woke-poe-trade/pull/1670
      (steps row atop the left column; right side starts at the top). Next up:
      mod tags pick page https://claude.ai/artifact/JXnR6fhWNcQZ6Pn1Le5i36
    date: '2026-12-17T10:15:23.169Z'
    selfAttested: true
    id: c-2026-12-17t10-15-23-169z
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:43:57.542Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1661'
needsAction: null
reviewState: null
version: '0'
releasedAt: '2026-12-17T15:43:55.610Z'
releaseDocPath: release-notes/0
---
> **TL;DR:** Guy's 17 Dec picks: essences in a grid under the card, Vaal outcomes under the held orb, folded craft log, sticky left column, real essence icon and framed I/II/III, Prefixes beside Suffixes from 36rem, no repeated range tooltip. Also the fix for letting go of a picked orb and dragging roll bars.

Pick page: https://claude.ai/artifact/98H9ajAXZjvBinfJmP7Ypn
PRs: https://github.com/guybnd/woke-poe-trade/pull/1656 (let go + roll drag), https://github.com/guybnd/woke-poe-trade/pull/1661 (left side).
