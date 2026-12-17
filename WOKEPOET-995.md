---
id: WOKEPOET-995
title: 'Alt+F: PoE 2 1.0 magic waystones fall to the catch-all (tier not read)'
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - poe2
  - loot-filter
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-14T16:03:42.783Z'
    comment: Created ticket.
    id: a-2026-12-14t16-03-42-783z
  - type: activity
    user: Agent
    date: '2026-12-14T16:34:41.340Z'
    comment: Updated implementation link.
    id: a-2026-12-14t16-34-41-340z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1561. Alt+F now reads a PoE 2 1.0 waystone's tier from its
      name, so a magic waystone lands on its tier band. Go to rule on any of our
      own map or waystone rules opens the Waystones page. The rules are named
      "Everything else" instead of "Woke › The rest". All 62 PoE 2 item fixtures
      were checked against Guy's real filter, and none falls to the catch-all.
    date: '2026-12-14T16:34:43.234Z'
    completionComment: true
    id: c-2026-12-14t16-34-43-234z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-14T16:34:43.234Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-14T16:34:43.649Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:27.318Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1561'
needsAction: null
reviewState: null
version: '000'
releasedAt: '2026-12-17T15:44:36.116Z'
releaseDocPath: release-notes/000
---
Guy 2026-12-15: Alt+F on "Puncturing Waystone (Tier 2) of Smothering" (area 83) showed "Woke › The rest › Unknown", "can't tell WaystoneTier from the copy", Raise/Lower disabled, Go to rule did little.

Cause: PoE 2 1.0 copies have no "Waystone Tier:" line and a magic waystone names its tier only inside its name, so the tier wasn't parsed.

Fix (branch fix/altf-waystone-rule): read the tier from the name line too (shared waystoneTierOf for both PoE 2 fact paths), so the waystone lands on its tier band and the Loot row (Go to rule opens Loot › Waystones row); name our skeleton "Everything else" not "Woke › The rest"; Alt+F names a map/waystone band by its Loot row. Swept every PoE 2 fixture against Guy's real filter: no other class falls to the catch-all.
