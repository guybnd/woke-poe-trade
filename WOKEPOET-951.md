---
id: WOKEPOET-951
title: 'Bug hunt after PoE 2 1.0 port, then release'
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - poe2
  - bug
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-11T18:11:34.325Z'
    comment: Created ticket.
    id: a-2026-12-11t18-11-34-325z
  - type: activity
    user: Agent
    date: '2026-12-11T19:29:15.704Z'
    comment: Updated implementation link.
    id: a-2026-12-11t19-29-15-704z
  - type: comment
    user: Agent
    comment: >-
      PR 1477 merged: 20 bug-hunt fixes across both games (mechanics tabs under
      rail, Alt+F label overlap, PoE 2 Alt+F net/undo, wombgifts group, PoB
      points/acts/gem text, HC league start, poe.ninja any primary, PoE 2 orb
      rates, gameIcon null, base art). Release 1.330.32 building.
    date: '2026-12-11T19:30:17.188Z'
    completionComment: true
    id: c-2026-12-11t19-30-17-188z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-11T19:30:17.188Z'
  - type: comment
    user: Agent
    comment: >-
      Released 1.330.32. Overview with decisions:
      https://claude.ai/artifact/NQ4neFod6Mst2MXpKBRSAy
    date: '2026-12-11T19:39:26.694Z'
    completionComment: true
    id: c-2026-12-11t19-39-26-694z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-11T19:39:26.694Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:45:12.148Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1477'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-17T15:45:01.273Z'
releaseDocPath: release-notes/0000
---
Guy (11 Dec): when porting is finished, big bug hunt, then release without asking; morning overview. Whole app, both games, weighted to PRs 1463-1476. Also: League mechanics tab labels clipped; Divine Orb price labels overlap on Alt+F card. Branch hunt-1211.
