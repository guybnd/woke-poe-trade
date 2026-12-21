---
id: WOKEPOET-1058
title: >-
  PoE 2 price check: "Exceptional Vaal Tower Shield" shows Unknown item base
  type
status: Released
priority: High
effort: S
assignee: unassigned
tags:
  - bug
  - poe2
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-17T16:19:45.124Z'
    comment: Created ticket.
    id: a-2026-12-17t16-19-45-124z
  - type: activity
    user: Agent
    date: '2026-12-17T16:22:47.731Z'
    comment: Updated implementation link.
    id: a-2026-12-17t16-22-47-731z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1688 (squash 594f7cdf). PoE 2 price check: "Exceptional
      <base>" (Verisium gear) reads as its base; "Exceptional Verisium" keeps
      its name. Quick item lookup (wiki/poedb) skips PoE 2's "You cannot use
      this item" line and drops "Exceptional". Tests: exceptional-base.test.ts
      7/7 (PoE 1 + PoE 2), lookup + parity 64/64. Open: the search matches all
      bases of that type, not only Exceptional ones (no trade filter known).
    date: '2026-12-17T17:00:23.067Z'
    completionComment: true
    id: c-2026-12-17t17-00-23-067z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-17T17:00:23.067Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-17T17:00:25.738Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.846Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1688'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** PoE 2 Verisium-made gear is named "Exceptional <base>". The price check read the whole name as the base and showed "Unknown item base type". Fix: a PoE 2-only parser step drops the "Exceptional " prefix when the rest is a known base.

Reported by Guy with a screenshot (Normal Exceptional Vaal Tower Shield, ilvl 80, 2 sockets).

Branch `fix/poe2-exceptional-base`, worktree `E:\Git\woke\wt\poe2-exceptional-base`.
