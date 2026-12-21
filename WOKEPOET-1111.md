---
id: WOKEPOET-1111
title: >-
  Smaller tools polish (round 2): regex, lookup, dust, pins, new item, solver,
  temple
status: Released
priority: None
effort: L
assignee: unassigned
tags:
  - ui
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-19T17:02:51.432Z'
    comment: Created ticket.
    id: a-2026-12-19t17-02-51-432z
  - type: activity
    user: Agent
    date: '2026-12-19T17:05:05.194Z'
    comment: >-
      Guy picked A on all seven sections (no notes). Building in
      wt\polish2-small-tools on branch polish2-small-tools. Solver: the dock
      card keeps PR #1725's later Passive / Always on design; A goes on the
      window.
    id: a-2026-12-19t17-05-05-194z
  - type: activity
    user: Agent
    date: '2026-12-19T17:24:08.742Z'
    comment: Updated implementation link.
    id: a-2026-12-19t17-24-08-742z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR #1740 (d12fc0c7c): Guy's seven A picks for the smaller
      tools: regex key slot + chips, Item lookup load bar / failure card / tab
      key caps, Disenchant filter chips (PoE 1), quiet pin heads, new item
      listing rows, Expedition Solver window tiles + rune grid (PoE 2; the card
      keeps #1725's design), and temple Search all ticked (PoE 1). Proof is in
      the PR, covering both games.
    date: '2026-12-19T18:06:12.263Z'
    completionComment: true
    id: c-2026-12-19t18-06-12-263z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-19T18:06:12.263Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-19T18:06:15.364Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.328Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1740'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR** Build Guy's seven A picks from the "Smaller tools: polish picks" page (https://claude.ai/artifact/Td1o8dnqubAEjeU7SYZ5D7) as one PR.

- regex (both games): fixed key spot with "+ key" on hover, clock/scissors chips + length bar, no hint lines, Generate as a button.
- lookup (both): load bar + placeholder, failure card with Try again / Open in your browser, keys in footer, key caps on tabs.
- dust (PoE 1): filter chips with art, edited in place; art heads; count badge; error banner + Try again.
- pins (both): clean head, controls fade in on hover in reserved space, crossed-out thumbtack unpin, head turns into slider.
- newitem (both): game-look listing rows in your unit, count badge, placeholder rows, banner + Try again.
- solver (PoE 2): Read once / Watch tiles with key caps, carried rune icon grid + badge, Area: auto chip.
- temple (PoE 1): My temple count badge, one search icon per room, Search all ticked button.
