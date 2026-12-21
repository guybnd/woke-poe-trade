---
id: WOKEPOET-1064
title: 'Loot filter (PoE 1): should items with no price always show, like PoE 2?'
status: Released
priority: None
effort: XS
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-18T10:05:51.166Z'
    comment: Created ticket.
    id: a-2026-12-18t10-05-51-166z
  - type: comment
    user: Agent
    comment: >-
      Guy picked "Keep PoE 1 as is". Items with no price always show only in PoE
      2 (PR 1695). No code change.
    date: '2026-12-18T11:28:08.790Z'
    completionComment: true
    id: c-2026-12-18t11-28-08-790z
  - type: status_change
    from: Require Input
    to: Done
    user: Agent
    date: '2026-12-18T11:28:08.790Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.748Z'
needsAction: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** PoE 2 now always shows items with no price now or last league (PR 1695). PoE 1 still hides them past 1c at high Strictness (Guy's 30 Nov rule). Same in PoE 1?

Turning it on in PoE 1 would show about 40 unpriced divination cards (The Jester, The Hale Heart...) and Her Mask at Uber strict in the strictness corpus. The switch is one line: `noPriceShows` in `renderer/src/web/woke/loot-filter/currency-weights.ts`.
