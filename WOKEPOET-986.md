---
id: WOKEPOET-986
title: 'Price check: say when travel to hideout needs sign-in'
status: In Progress
priority: Medium
effort: S
assignee: unassigned
tags: []
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-14T04:27:05.072Z'
    comment: Created ticket.
    id: a-2026-12-14t04-27-05-072z
  - type: activity
    user: Agent
    date: '2026-12-14T04:34:21.013Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1551 open; CI +
      adversarial review running.
    id: a-2026-12-14t04-34-21-013z
---
> **TL;DR** Signed out of pathofexile.com, the trade site sends no travel pass, so merchant rows lose their door silently (Guy saw it in PoE 2; PoE 1 the same). Show a dimmed door on merchant rows that opens sign-in.

Cause checked on the live overlay 14 Dec: trade + trade2 fetches return `fee` but no `hideout_token`; /my-account answers 401.
