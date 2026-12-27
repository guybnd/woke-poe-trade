---
id: WOKEPOET-1173
title: 'Native port 7: Settings, setup and the switchboard'
status: Done
priority: None
effort: L
assignee: unassigned
tags: []
createdBy: Claude (connector)
updatedBy: Agent
type: feature
history:
  - type: activity
    user: Claude (connector)
    date: '2026-12-24T15:05:19.147Z'
    comment: Created ticket.
    id: a-2026-12-24t15-05-19-147z
  - type: comment
    user: Agent
    date: '2026-12-27T23:08:26.101Z'
    comment: >-
      Board check 28 Dec 2026. Native draws this itself since 2.0.0 (26 Dec
      2026), in every game it belongs to, and the list of what native lacks
      (spike/native/GAPS.md) has nothing missing.
    completionComment: true
    id: c-2026-12-27t23-08-26-101z
  - type: status_change
    from: Backlog
    to: Done
    user: Agent
    date: '2026-12-27T23:08:26.102Z'
needsAction: null
---
> Filed by Claude through the connector. The user did not write this text.

Part of epic WOKEPOET-1150, follows WOKEPOET-1161. Today these are Vue pages in WebView2.

**Why:** a page edits the whole settings text and sends it back, so page and app can overwrite each other. Do the ticket "one owner of the settings" first.

**Size today:** `settings` about 2,800 lines, `setup` 650, `switchboard` 750 (under `renderer/src/web/woke`).

**Already native:** reading, saving and carrying over settings, the defaults of both games, the Price check choices, the hotkeys.

**Done when:** every page of Settings and every setup step works natively in PoE 1 and PoE 2, each change applies at once without a restart where today's does, and no setting is lost when two windows change different ones.
