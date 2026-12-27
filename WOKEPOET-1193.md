---
id: WOKEPOET-1193
title: 'Native PoE 2 price graphs: only draw days that were really saved'
status: Done
priority: None
effort: S
assignee: unassigned
tags: []
createdBy: Claude (connector)
updatedBy: Agent
type: bug
history:
  - type: activity
    user: Claude (connector)
    date: '2026-12-25T13:29:37.080Z'
    comment: Created ticket.
    id: a-2026-12-25t13-29-37-080z
  - type: comment
    user: Agent
    date: '2026-12-27T23:08:26.408Z'
    comment: >-
      Board check 28 Dec 2026. Shipped in 2.0.0: PoE 2 prices show only the days
      there are prices of (said when the old app's PR 1996 was closed). 2.0.4
      gave the charts their new box.
    completionComment: true
    id: c-2026-12-27t23-08-26-408z
  - type: status_change
    from: Backlog
    to: Done
    user: Agent
    date: '2026-12-27T23:08:26.410Z'
needsAction: null
---
> Filed by Claude through the connector. The user did not write this text.

Part of WOKEPOET-1150, follows WOKEPOET-1170. In progress.

Days without a saved price were filled with the first saved one, which draws a flat line and a jump. Native also lost 23 Dec from its record. Draw only real days, join the records, bring back lost days, and give the change per 24h / 3d / 7d only where there is enough data.

Done when the graphs match the saved prices in both games.
