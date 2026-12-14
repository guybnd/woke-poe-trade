---
id: WOKEPOET-986
title: 'Price check: say when travel to hideout needs sign-in'
status: Done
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
  - type: activity
    user: Agent
    date: '2026-12-14T05:06:03.280Z'
    comment: Updated implementation link.
    id: a-2026-12-14t05-06-03-280z
  - type: comment
    user: Agent
    comment: >-
      PR 1551 merged: dim sign-in door on merchant rows when signed out (Stash
      reader on), PoE 1 + PoE 2 specs, review fixes in.
    date: '2026-12-14T05:06:04.167Z'
    completionComment: true
    id: c-2026-12-14t05-06-04-167z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-14T05:06:04.167Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-14T05:06:06.331Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1551'
needsAction: null
reviewState: null
---
> **TL;DR** Signed out of pathofexile.com, the trade site sends no travel pass, so merchant rows lose their door silently (Guy saw it in PoE 2; PoE 1 the same). Show a dimmed door on merchant rows that opens sign-in.

Cause checked on the live overlay 14 Dec: trade + trade2 fetches return `fee` but no `hideout_token`; /my-account answers 401.
