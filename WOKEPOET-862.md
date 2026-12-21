---
id: WOKEPOET-862
title: PoE 2 tests for untested tools + shared price check
status: Released
priority: Medium
effort: None
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-01T13:43:54.808Z'
    comment: Created ticket.
    id: a-2026-12-01t13-43-54-808z
  - type: activity
    user: Agent
    date: '2026-12-01T14:27:21.906Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1358 open: real-data PoE
      2 tests (Client.txt nights, every fixture item vs trade2 lists, live
      trade2 fetch) + fixes (boss arenas as fights, Item info links/CoE in PoE
      2, PoE 2 listing currencies valued). Review done, fixes applied; CI
      running.
    id: a-2026-12-01t14-27-21-906z
  - type: activity
    user: Agent
    date: '2026-12-01T14:34:34.125Z'
    comment: Updated implementation link.
    id: a-2026-12-01t14-34-34-125z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1358: PoE 2 tests on real data (two of Guy's Client.txt
      nights, every PoE 2 fixture item vs trade2 stat/item lists, a live trade2
      fetch, Megalomaniac vs trade2 options, Claude link trade search on trade2)
      and fixes: PoE 2 boss arenas are fights in the zone kind, Item info's
      waystone/uncut gem links + Craft of Exile only for craftable classes, PoE
      2 listings in transmute/aug/chance/greater/perfect orbs valued. Open for
      Guy: logbook time reads as a break in Session story; PoE 2 online bulk
      exchange nearly empty.
    date: '2026-12-01T14:34:34.549Z'
    completionComment: true
    id: c-2026-12-01t14-34-34-549z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-01T14:34:34.549Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T14:34:37.177Z'
  - type: activity
    user: Agent
    date: '2026-12-02T01:02:44.751Z'
    comment: >-
      Open calls on pick page https://claude.ai/artifact/9eD94LwnWJBFeLySkPX7Kj
      (logbook-break, poe2-bulk).
    id: a-2026-12-02t01-02-44-751z
  - type: activity
    user: Agent
    date: '2026-12-02T01:32:11.890Z'
    comment: >-
      Guy's picks built and merged in
      https://github.com/guybnd/woke-poe-trade/pull/1377: Session story counts
      logbook runs as maps (B); PoE 2 bulk says when too few sellers are online
      (A).
    id: a-2026-12-02t01-32-11-890z
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.683Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1358'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Overnight project (pick page VKhLvZkvJZ9LaFaumQh6Y6, choice/tests). Add PoE 2 tests (unit + fake-game game:'poe2') for drop counter, boss runs, session story, death recap, Megalomaniac, item lookup, Claude link, and PoE 2 coverage of TradeListing, TradeBulk, FilterModifier, InstantNinjaCard, PriceCheckWindow. Real PoE 2 items/Client.txt lines. Fix bugs found. Never raise CI budgets.
