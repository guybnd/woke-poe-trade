---
id: WOKEPOET-1012
title: >-
  Loot tab pin untick, wheel only on a focused number, price check Not group,
  ninja runic copies
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - bug
  - loot-filter
  - price-check
createdBy: Agent
updatedBy: Guy
parentId: WOKEPOET-1008
history:
  - type: activity
    user: Agent
    date: '2026-12-15T07:33:44.052Z'
    comment: Created ticket.
    id: a-2026-12-15t07-33-44-052z
  - type: activity
    user: Agent
    date: '2026-12-15T07:33:44.052Z'
    comment: Created as subtask of WOKEPOET-1008.
    id: a-2026-12-15t07-33-44-052z
  - type: activity
    user: Agent
    date: '2026-12-15T08:50:16.849Z'
    comment: Updated implementation link.
    id: a-2026-12-15t08-50-16-849z
  - type: comment
    user: Agent
    comment: >-
      Shipped in #1588: unticking a pinned Loot row drops the pin, pinning an
      unticked row shows it again; the wheel steps only a clicked-into number
      (unfocused it scrolls the page), one step per notch; pin Show me flashes
      Regal Orb's pin; a lone Not/If/Count group keeps its Added list; PoE 2
      runic copies don't count toward listed; wheel up from a price's minimum
      returns to whole steps. Unit tests (row-pin 6, click-num-wheel 6,
      added-groups 10, poe2-day1-prices 17), 6 fail on master; fake-game specs
      for pin, wheel and add-mod in PoE 1 and PoE 2. Open: touchpad threshold
      not tried on a real touchpad; the loot-always-show-pin What's new line
      shows in PoE 1 only.
    date: '2026-12-15T08:50:19.358Z'
    completionComment: true
    id: c-2026-12-15t08-50-19-358z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-15T08:50:19.358Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-15T08:50:19.770Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:20.237Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1588'
needsAction: null
reviewState: null
version: '000'
releasedAt: '2026-12-17T15:44:36.116Z'
releaseDocPath: release-notes/000
---
> **TL;DR:** Unticking a pinned Loot row still says "always" but hides it; the wheel over any number box hijacks scrolling and saves; the pin Show me flashes the wrong thing; a lone Not group loses its label; a runic copy drops the plain unique's guess.

Findings 7, 8, 18, 20, 21, 22b in `E:\Git\woke\scratch\bughunt-1215\findings.md` (group C).
