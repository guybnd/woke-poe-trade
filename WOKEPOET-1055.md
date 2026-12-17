---
id: WOKEPOET-1055
title: >-
  League mechanics (PoE 2): Crisis/Calamity fragments belong on Citadels, not
  Trials
status: Released
priority: Low
effort: XS
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-17T12:13:57.330Z'
    comment: Created ticket.
    id: a-2026-12-17t12-13-57-330z
  - type: activity
    user: Agent
    date: '2026-12-17T12:19:35.202Z'
    comment: Updated implementation link.
    id: a-2026-12-17t12-19-35-202z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR #1677. On the PoE 2 Citadels card, Crisis and Calamity
      fragments now sit in a new Burning Monolith group, and the card also opens
      in MapUberBoss_Monolith. The Trials card's Sekhemas group keeps the Baryas
      and Zarokh's key. The tip and guide text are fixed. PoE 2 mechanics test:
      9/9 on the branch, with 2 failing on master's code. PoE 1 mechanics tests:
      34/34. CI is green.
    date: '2026-12-17T12:19:38.216Z'
    completionComment: true
    id: c-2026-12-17t12-19-38-216z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-17T12:19:38.216Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-17T12:19:39.874Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:43:55.961Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1677'
needsAction: null
reviewState: null
version: '0'
releasedAt: '2026-12-17T15:43:55.610Z'
releaseDocPath: release-notes/0
---
> **TL;DR:** The PoE 2 Trials card listed Crisis and Calamity fragments under Trial of the Sekhemas. They open the Burning Monolith (citadel drops), so they move to the Citadels card.

Guy, 17 Dec: "dont these belong in citadels and not trials". Game text for all six: "Can be placed in a door in The Burning Monolith."

- Citadels card: new "Burning Monolith" group (Crisis + Calamity fragments), zone adds MapUberBoss_Monolith.
- Trials card: Sekhemas group keeps Baryas and Zarokh's key; tip and guide text fixed.
