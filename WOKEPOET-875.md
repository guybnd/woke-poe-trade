---
id: WOKEPOET-875
title: 'Listed at Faustus bar: wrong-unit Set buttons and chip wall'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-01T23:18:05.441Z'
    comment: Created ticket.
    id: a-2026-12-01t23-18-05-441z
  - type: activity
    user: Agent
    date: '2026-12-01T23:20:21.218Z'
    comment: Updated implementation link.
    id: a-2026-12-01t23-20-21-218z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1374: Listed at Faustus bar skips bait/wall/dump/ghost asks
      (grouped members too), shows only the checked copy by its mods, max 4
      chips + "+N more", hides Set buttons your price already meets.
    date: '2026-12-01T23:26:16.675Z'
    completionComment: true
    id: c-2026-12-01t23-26-16-675z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-01T23:26:16.675Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T23:26:21.086Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.729Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1374'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR** The price check's Listed at Faustus bar suggested "Set 14c / 15c" for a 15 div Watcher's Eye (it undercut a bait ask the verdict had set aside) and showed a chip for every Watcher's Eye listed, pushing the trade listings out of view.

Fix (branch fix/listed-suggest): asksOf skips asks the insight dropped (fixer/underbuy/wall/dump/stale); the bar narrows to your listing of this very copy by its explicit mods; at most 4 chips + "+N more"; Set buttons your price already meets are hidden ("Already the cheapest").
