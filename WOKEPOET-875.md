---
id: WOKEPOET-875
title: 'Listed at Faustus bar: wrong-unit Set buttons and chip wall'
status: In Progress
priority: None
effort: None
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: Agent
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
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1374'
---
> **TL;DR** The price check's Listed at Faustus bar suggested "Set 14c / 15c" for a 15 div Watcher's Eye (it undercut a bait ask the verdict had set aside) and showed a chip for every Watcher's Eye listed, pushing the trade listings out of view.

Fix (branch fix/listed-suggest): asksOf skips asks the insight dropped (fixer/underbuy/wall/dump/stale); the bar narrows to your listing of this very copy by its explicit mods; at most 4 chips + "+N more"; Set buttons your price already meets are hidden ("Already the cheapest").
