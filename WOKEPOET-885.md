---
id: WOKEPOET-885
title: Own PoE 2 item and stat data instead of Exiled Exchange 2 (before 1.0)
status: Released
priority: High
effort: L
assignee: unassigned
tags:
  - data
  - poe2
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-880
history:
  - type: activity
    user: Agent
    date: '2026-12-02T05:12:14.202Z'
    comment: Created ticket.
    id: a-2026-12-02t05-12-14-202z
  - type: activity
    user: Agent
    date: '2026-12-02T05:12:14.202Z'
    comment: Created as subtask of WOKEPOET-880.
    id: a-2026-12-02t05-12-14-202z
  - type: activity
    user: Agent
    date: '2026-12-02T09:04:26.925Z'
    comment: Updated implementation link.
    id: a-2026-12-02t09-04-26-925z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1384 (merged). PoE 2 items.ndjson, stats.ndjson and
      client_strings.js are now built by our own script from RePoE PoE 2 exports
      plus the trade2 lists; EE2 no longer supplies data. Parity tests: 54 real
      PoE 2 copies read identically, 2,286 bases keep their mod tier page, rune
      lines snapshotted (25 old-data errors fixed). Launch-day guards: no quiet
      trade fallback, >10% shrink refuses to write. PoE 1 untouched; full CI
      green.
    date: '2026-12-02T09:04:31.684Z'
    completionComment: true
    id: c-2026-12-02t09-04-31-684z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-02T09:04:31.684Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-02T09:04:34.329Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.640Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1384'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
renderer/public/data/poe2/en (items.ndjson, stats.ndjson, client_strings) comes from Exiled Exchange 2 (refresh-poe2-data.mjs). Build it ourselves from repoe-fork poe2 exports + the trade2 sync (scripts/poe2-trade-sync.mjs) so PoE 2 1.0 (Dec 11) doesn't wait on their update. Diff test vs today's files (every item and stat present, same refs/ids, same trade ids); parse every PoE 2 fixture item before/after with identical results; bump data version. Separate PR.
