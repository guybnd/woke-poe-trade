---
id: WOKEPOET-841
title: 'Net worth Per hour card numbers don''t add up (Today, + Hideout, + Inflation)'
status: In Progress
priority: High
effort: None
assignee: unassigned
tags:
  - net-worth
  - bug
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-01T03:40:13.889Z'
    comment: Created ticket.
---
Guy's screenshot 2026-12-01: Played 44m vs bar Maps 20m + Hideout 32m, Net +199 not explained by Sold/Stash, +272/h.

Found with his real data (CDP): Client.txt was read only from the windows' start - 2h (22:00). The first read today began 21:22 last night, so (a) its whole overnight price move (~156 div) counted in full on today, (b) hideout time 00:00-02:00 counted as closed. Fixed: read back to that read's start; prorate inflation over the known part. Played/Net hovers say what they add up from; Net shows "incl. X inflation". Branch session-card-sums.

Open: inflation is measured in chaos and shown in divines, so a divine price rise counts as inflation even when you hold divines.
