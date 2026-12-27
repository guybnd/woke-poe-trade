---
id: WOKEPOET-1175
title: 'Native port 9: PoB builds window'
status: Done
priority: None
effort: XL
assignee: unassigned
tags: []
createdBy: Claude (connector)
updatedBy: Agent
type: feature
history:
  - type: activity
    user: Claude (connector)
    date: '2026-12-24T15:05:21.016Z'
    comment: Created ticket.
    id: a-2026-12-24t15-05-21-016z
  - type: comment
    user: Agent
    date: '2026-12-27T23:08:26.156Z'
    comment: >-
      Board check 28 Dec 2026. Native draws this itself since 2.0.0 (26 Dec
      2026), in every game it belongs to, and the list of what native lacks
      (spike/native/GAPS.md) has nothing missing.
    completionComment: true
    id: c-2026-12-27t23-08-26-156z
  - type: status_change
    from: Backlog
    to: Done
    user: Agent
    date: '2026-12-27T23:08:26.157Z'
needsAction: null
---
> Filed by Claude through the connector. The user did not write this text.

Part of epic WOKEPOET-1150, follows WOKEPOET-1159. Today it is a Vue page in WebView2.

**Size today:** `renderer/src/web/woke/pob-builds`, about 9,650 lines.

**Already native:** reading Path of Building files and codes, the passive tree picture reader, builds used by the loot filter and price check (`crates/pob`, `crates/screen`).

**To port:** the build list, gear with what to search for next, skills and gems, the tree view, notes and levelling steps.

**Done when:** the same set of saved builds shows the same gear, gems and tree as today in PoE 1 and PoE 2, and the build in use still drives the loot filter and price check.
