---
id: WOKEPOET-1004
title: 'Loot tab: Always show pin on currency rows'
status: Released
priority: None
effort: M
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: Guy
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
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR #1577: Always show pin beside each Loot tab row (supply 1,
      every stack at least Small), clickable striped bar piece with hint, "·
      always" tag, Always on page wording, What's new line with a spot.
      Playwright pin spec passes in PoE 1 and PoE 2.
    date: '2026-12-15T06:57:56.281Z'
    completionComment: true
    id: c-2026-12-15t06-57-56-281z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-15T06:57:56.281Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-15T06:58:02.095Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:23.194Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1577'
needsAction: null
reviewState: null
version: '000'
releasedAt: '2026-12-17T15:44:36.116Z'
releaseDocPath: release-notes/000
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
