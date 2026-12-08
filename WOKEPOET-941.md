---
id: WOKEPOET-941
title: PoE 2 stash value without a stash API
status: Grooming
priority: None
effort: None
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: Agent
parentId: WOKEPOET-661
history:
  - type: activity
    user: Agent
    date: '2026-12-08T05:50:27.243Z'
    comment: Created as subtask of WOKEPOET-661.
---
> **TL;DR:** GGG gives no PoE 2 stash API. The app's pathofexile.com sign-in can't read PoE 2 characters or stashes, but the PoE 2 trade search by account finds every item in public (priced) tabs, with tab name, x/y and price. Guy picks the approach on the pick page.

Pick page: https://claude.ai/artifact/Brb5nHFPhzsnVigvvFutLh

## Spike 2026-12-08 (through the dev build's /proxy, app session + UA)
- /my-account: signed in.
- /api/trade2/data/leagues: only Standard + Hardcore (poe2) right now.
- character-window get-characters / get-stash-items with realm=poe2: realm ignored, returns PoE 1 data.
- /api/stash/poe2/Standard 404; /api/character/poe2 403 (OAuth only).
- trade2 search status any + account filter, Standard: 1588 results, 100 ids per search. Fetch: item + listing.stash {name,x,y} + price + indexed date.
- Limits: search account 3/5s, IP 8/10s 15/60s 60/300s 600/3h; fetch (10 items) account 6/4s, IP 12/4s 16/12s 100/300s 1000/3h.
- Open: unpriced/private tabs not visible (all fetched items priced); full read needs query splitting past 100 ids.
