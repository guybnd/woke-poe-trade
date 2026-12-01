---
id: WOKEPOET-861
title: Standalone filter export + stale-price warning with rebuild
status: Todo
priority: None
effort: None
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: Agent
parentId: WOKEPOET-856
history:
  - type: activity
    user: Agent
    date: '2026-12-01T09:53:13.935Z'
    comment: Created ticket.
    id: a-2026-12-01t09-53-13-935z
  - type: activity
    user: Agent
    date: '2026-12-01T09:53:13.935Z'
    comment: Created as subtask of WOKEPOET-856.
    id: a-2026-12-01t09-53-13-935z
  - type: comment
    user: Agent
    comment: >-
      Pick page: https://claude.ai/artifact/94o5Tg9cdnLRPTKQnf4zBb (5 questions:
      button place, what the no-app copy holds, after export, stale-price
      startup prompt, back-in-app notice). Branch standalone-filter in
      wt\standalone-filter.
    date: '2026-12-01T10:07:28.287Z'
    selfAttested: true
    id: c-2026-12-01t10-07-28-287z
  - type: activity
    user: Agent
    date: '2026-12-01T11:08:14.175Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1347 opened with the
      recommended picks (pick page still unanswered; re-read before merge).
      Review findings fixed; local checks green; CI running.
    id: a-2026-12-01t11-08-14-175z
---
> **TL;DR** Guy picked C: (A) one-click export of a filter one Strictness looser, safe for weeks without the app; (B) on startup, when the saved filter's prices are over 3 days old, suggest a rebuild and confirm the league is the right one (Guy's note).
