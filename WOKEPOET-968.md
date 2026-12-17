---
id: WOKEPOET-968
title: Base uniques in price check + Ctrl+Space
status: Released
priority: Medium
effort: M
assignee: unassigned
tags: []
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-12T11:08:24.489Z'
    comment: Created ticket.
    id: a-2026-12-12t11-08-24-489z
  - type: activity
    user: Agent
    date: '2026-12-12T11:15:04.611Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1511 opened (recommended
      A/A from pick page https://claude.ai/artifact/Ls37kyZ5og3Cq6xNap2RuW). CI
      and adversarial review running.
    id: a-2026-12-12t11-15-04-611z
  - type: activity
    user: Agent
    date: '2026-12-12T11:54:45.284Z'
    comment: Updated implementation link.
    id: a-2026-12-12t11-54-45-284z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1511 (picks B/B): the price check side list "Uniques on
      <base>" for normal, magic and rare gear bases in both games (PoE 2 never
      showed it before), and Ctrl+Space tucks a base's uniques, priced or not,
      under the base's row.
    date: '2026-12-12T11:54:55.618Z'
    completionComment: true
    id: c-2026-12-12t11-54-55-618z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-12T11:54:55.618Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-12T11:54:57.634Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:45:05.352Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1511'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-17T15:45:01.273Z'
releaseDocPath: release-notes/0000
---
> **TL;DR** A price checked gear base (normal/magic/rare) shows the uniques it can become with prices (hover for detail); Ctrl+Space lists a base's uniques in the results, unpriced ones too. PoE 1 + PoE 2.

Picks: https://claude.ai/artifact/Ls37kyZ5og3Cq6xNap2RuW (building recommended A/A meanwhile). Branch base-uniques.
