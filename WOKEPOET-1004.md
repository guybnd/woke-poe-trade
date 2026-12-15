---
id: WOKEPOET-1004
title: 'Loot tab: Always show pin on currency rows'
status: In Progress
priority: None
effort: M
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-15T06:35:04.040Z'
    comment: Created ticket.
    id: a-2026-12-15t06-35-04-040z
  - type: activity
    user: Agent
    date: '2026-12-15T06:52:54.876Z'
    comment: Updated implementation link.
    id: a-2026-12-15t06-52-54-876z
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1577'
---
> **TL;DR:** A one-click pin on each Loot tab row keeps that item showing at every stack size (at least Small), with a hint on the bar's striped part that says why stacks are hidden and offers the pin.

Guy (2026-12-15): rows like Regal Orb hide small stacks at stricter levels and there's no obvious way to say "always show this". The pencil's Step / stack setting does it, but nobody finds it.

- Pin button beside the pencil (shows on hover, stays lit when on). Sets `supply: 1` (Always show from a stack of 1). Click again clears it.
- Pinned row: "always" tag, never greyed out.
- Striped part of the bar: hover says which stacks are hidden and why; click pins.
- Always on page already lists supply rows with a reset.
- What's new line + release note. Works in Standard and Woke tuned (it's an own edit).

Mock: E:\Git\woke\scratch\always-show-pin\mock.png
Related: Woke tuned Strict currency floor (0.2 ex) is a separate session.
