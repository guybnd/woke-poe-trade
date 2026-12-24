---
id: WOKEPOET-1173
title: 'Native port 7: Settings, setup and the switchboard'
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
    date: '2026-12-24T15:05:19.147Z'
    comment: Created ticket.
---
> Filed by Claude through the connector. The user did not write this text.

Part of epic WOKEPOET-1150, follows WOKEPOET-1161. Today these are Vue pages in WebView2.

**Why:** a page edits the whole settings text and sends it back, so page and app can overwrite each other. Do the ticket "one owner of the settings" first.

**Size today:** `settings` about 2,800 lines, `setup` 650, `switchboard` 750 (under `renderer/src/web/woke`).

**Already native:** reading, saving and carrying over settings, the defaults of both games, the Price check choices, the hotkeys.

**Done when:** every page of Settings and every setup step works natively in PoE 1 and PoE 2, each change applies at once without a restart where today's does, and no setting is lost when two windows change different ones.
