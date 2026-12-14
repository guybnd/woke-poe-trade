---
id: WOKEPOET-995
title: 'Alt+F: PoE 2 1.0 magic waystones fall to the catch-all (tier not read)'
status: In Progress
priority: High
effort: None
assignee: unassigned
tags:
  - poe2
  - loot-filter
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-14T16:03:42.783Z'
    comment: Created ticket.
---
Guy 2026-12-15: Alt+F on "Puncturing Waystone (Tier 2) of Smothering" (area 83) showed "Woke › The rest › Unknown", "can't tell WaystoneTier from the copy", Raise/Lower disabled, Go to rule did little.

Cause: PoE 2 1.0 copies have no "Waystone Tier:" line and a magic waystone names its tier only inside its name, so the tier wasn't parsed.

Fix (branch fix/altf-waystone-rule): read the tier from the name line too (shared waystoneTierOf for both PoE 2 fact paths), so the waystone lands on its tier band and the Loot row (Go to rule opens Loot › Waystones row); name our skeleton "Everything else" not "Woke › The rest"; Alt+F names a map/waystone band by its Loot row. Swept every PoE 2 fixture against Guy's real filter: no other class falls to the catch-all.
