---
id: WOKEPOET-1003
title: >-
  Prices tab: fixes after round 2 (unique names, orb icons, Big/Tink contrast,
  chips, !)
status: Released
priority: High
effort: S
assignee: unassigned
tags: []
createdBy: Agent
updatedBy: Guy
parentId: WOKEPOET-996
history:
  - type: activity
    user: Agent
    date: '2026-12-15T06:18:22.613Z'
    comment: Created ticket.
    id: a-2026-12-15t06-18-22-613z
  - type: activity
    user: Agent
    date: '2026-12-15T06:18:22.613Z'
    comment: Created as subtask of WOKEPOET-996.
    id: a-2026-12-15t06-18-22-613z
  - type: activity
    user: Agent
    date: '2026-12-15T06:26:54.756Z'
    comment: Updated implementation link.
    id: a-2026-12-15t06-26-54-756z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR #1574 (merged as dc071395a3).

      - The chip line keeps its height.

      - The ! sits right after the name.

      - Labels need 4.5:1 text contrast, else the border colour or dark/white
      text.

      - Prices draw their orb (WPriceText).

      - Unique bases are in unique colour, followed by the unique that sets
      their price (with its tooltip) or "average of N uniques".

      Tested in PoE 1 and PoE 2 (fake-game spec with seeded unique bases). The
      contrast test fails on master. Proof:
      https://claude.ai/artifact/Msss4LmeQhkY1J2ULTeC1B
    date: '2026-12-15T06:26:57.982Z'
    completionComment: true
    id: c-2026-12-15t06-26-57-982z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-15T06:26:57.982Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-15T06:26:59.576Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:24.361Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1574'
needsAction: null
reviewState: null
version: '000'
releasedAt: '2026-12-17T15:44:36.116Z'
releaseDocPath: release-notes/000
---
> **TL;DR:** Six fixes Guy asked for after seeing the round-2 Prices tab live: squashed chips, the ! far from the name, pale Big/Tink, no orb icons on prices, white unique names, and no word on which unique sets a base's price.

Guy, 2026-12-15, from his dev-build screenshots:
1. Section chips squashed (borders through the text).
2. The doubtful-row ! sits by the labels, not after the name.
3. Big and Tink labels still pale on white.
4. Prices are text ("0.98 ex"), not with their orb icon.
5. Unique bases in white, as if they were plain bases.
6. Show the unique that sets the base's price.

PR: https://github.com/guybnd/woke-poe-trade/pull/1574
