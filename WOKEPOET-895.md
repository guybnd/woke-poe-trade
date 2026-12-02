---
id: WOKEPOET-895
title: 'Beast price check: hide unsearchable mods, show Blood Altar keep chance'
status: In Progress
priority: None
effort: None
assignee: unassigned
tags:
  - price-check
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-02T16:09:14.977Z'
    comment: Created ticket.
    id: a-2026-12-02t16-09-14-977z
  - type: activity
    user: Agent
    date: '2026-12-02T16:21:56.150Z'
    comment: Updated implementation link.
    id: a-2026-12-02t16-21-56-150z
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1393'
---
Guy (2026-12-03): beast mods show as untradeable in the price check; hide them if they really are; the "chance not to be consumed" mod should be visible.

Checked: the trade site has no filter for any beast mod (empty hashes on listings). The keep mod still exists in 3.30 (Two-Hearted Hunt notable, 10%/20%).

Building: no Stats ignored / Add a mod for captured beasts; keep chance line in the Blood Altar panel; "N% keep" tag on listings that have it. Branch beast-mods-hide-keep.
