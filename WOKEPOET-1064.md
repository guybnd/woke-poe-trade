---
id: WOKEPOET-1064
title: 'Loot filter (PoE 1): should items with no price always show, like PoE 2?'
status: Require Input
priority: None
effort: XS
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-18T10:05:51.166Z'
    comment: Created ticket.
---
> **TL;DR:** PoE 2 now always shows items with no price now or last league (PR 1695). PoE 1 still hides them past 1c at high Strictness (Guy's 30 Nov rule). Same in PoE 1?

Turning it on in PoE 1 would show about 40 unpriced divination cards (The Jester, The Hale Heart...) and Her Mask at Uber strict in the strictness corpus. The switch is one line: `noPriceShows` in `renderer/src/web/woke/loot-filter/currency-weights.ts`.
