---
id: WOKEPOET-861
title: Standalone filter export + stale-price warning with rebuild
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: You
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
  - type: activity
    user: Agent
    date: '2026-12-01T11:28:28.401Z'
    comment: Updated implementation link.
    id: a-2026-12-01t11-28-28-401z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1347. The No-app copy (editor footer and dock menu) writes
      the filter one Strictness looser to "<name> (no app).filter" in PoE 1 and
      PoE 2. It keeps your changes, build rules and the safety net, plus only
      the price moves that show more. In PoE 1, the dock card offers Rebuild /
      Other league when the saved file's prices are over 3 days old or from
      another league, and Switch back when the game is on the no-app copy. Built
      with the recommended picks; the pick page had no picks at merge time
      (https://claude.ai/artifact/94o5Tg9cdnLRPTKQnf4zBb).
    date: '2026-12-01T11:28:31.184Z'
    completionComment: true
    id: c-2026-12-01t11-28-31-184z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-01T11:28:31.185Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T11:28:33.598Z'
  - type: comment
    user: Agent
    comment: >-
      Follow-up PR https://github.com/guybnd/woke-poe-trade/pull/1349 merged,
      from Guy's comments on the pick page. It renames the feature to Export
      filter, writing "<name> (export).filter". The export now uses your
      Strictness by default, with a Looser switch and an info icon beside the
      button. Guy's 5 original picks are all A, as built. The new Strictness and
      Name questions are unpicked, so the recommended A is built for both.
    date: '2026-12-01T12:31:33.877Z'
    selfAttested: true
    id: c-2026-12-01t12-31-33-877z
  - type: comment
    user: Agent
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1352 merged. The feature
      is renamed Offline copy and writes "<name> (offline).filter". It follows
      Guy's pick C: the copy's Strictness is chosen as you save it (yours, one
      looser or two looser).
    date: '2026-12-01T13:04:55.919Z'
    selfAttested: true
    id: c-2026-12-01t13-04-55-919z
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.012Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1347'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR** Guy picked C: (A) one-click export of a filter one Strictness looser, safe for weeks without the app; (B) on startup, when the saved filter's prices are over 3 days old, suggest a rebuild and confirm the league is the right one (Guy's note).
