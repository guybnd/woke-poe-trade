---
id: WOKEPOET-1058
title: >-
  PoE 2 price check: "Exceptional Vaal Tower Shield" shows Unknown item base
  type
status: In Progress
priority: High
effort: S
assignee: unassigned
tags:
  - bug
  - poe2
createdBy: Agent
updatedBy: Agent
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
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1688'
---
> **TL;DR:** PoE 2 Verisium-made gear is named "Exceptional <base>". The price check read the whole name as the base and showed "Unknown item base type". Fix: a PoE 2-only parser step drops the "Exceptional " prefix when the rest is a known base.

Reported by Guy with a screenshot (Normal Exceptional Vaal Tower Shield, ilvl 80, 2 sockets).

Branch `fix/poe2-exceptional-base`, worktree `E:\Git\woke\wt\poe2-exceptional-base`.
