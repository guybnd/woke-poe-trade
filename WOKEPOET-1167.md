---
id: WOKEPOET-1167
title: 'Native port 1: Trades and Trade searches windows'
status: Backlog
priority: None
effort: L
assignee: unassigned
tags: []
createdBy: Claude (connector)
updatedBy: Claude (connector)
type: feature
history:
  - type: activity
    user: Claude (connector)
    date: '2026-12-24T15:05:13.837Z'
    comment: Created ticket.
---
> Filed by Claude through the connector. The user did not write this text.

Part of epic WOKEPOET-1150, follows WOKEPOET-1160. Today these are Vue pages in WebView2.

**Why first:** Trades has to listen all the time, so it is one of the pages that keep the browser loaded while you play. Moving the always-on windows (ports 1 to 4) is what lets the browser stay closed.

**Size today:** `renderer/src/web/woke/trade` about 2,350 lines, `trade-searches` about 1,700.

**Already native:** reading the game log, the shared sign-in, trade site calls, the saved search list the price check writes.

**To port:** whisper cards and their states, sending answers, trade history, the saved search list with folders. The live trade site inside Trade searches stays a browser window, opened only on demand.

**Done when:** both windows work in PoE 1 and PoE 2 with no page loaded for them, whispers that arrive with the window closed are kept, the same tests as today's pass, and memory with both used is lower than before.
