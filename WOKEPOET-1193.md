---
id: WOKEPOET-1193
title: 'Native PoE 2 price graphs: only draw days that were really saved'
status: Backlog
priority: None
effort: S
assignee: unassigned
tags: []
createdBy: Claude (connector)
updatedBy: Claude (connector)
type: bug
history:
  - type: activity
    user: Claude (connector)
    date: '2026-12-25T13:29:37.080Z'
    comment: Created ticket.
---
> Filed by Claude through the connector. The user did not write this text.

Part of WOKEPOET-1150, follows WOKEPOET-1170. In progress.

Days without a saved price were filled with the first saved one, which draws a flat line and a jump. Native also lost 23 Dec from its record. Draw only real days, join the records, bring back lost days, and give the change per 24h / 3d / 7d only where there is enough data.

Done when the graphs match the saved prices in both games.
