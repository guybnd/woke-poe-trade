---
id: WOKEPOET-780
title: 'Net worth: read the map tab''s special maps (/api/stash)'
status: In Progress
priority: Medium
effort: None
assignee: unassigned
tags:
  - feature
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-11-30T08:28:58.201Z'
    comment: Created ticket.
---
Guy picked: build it, special maps only. The map tab comes back empty from get-stash-items; /api/stash/<league>/<10-char id> with the same login lists its sections with counts. Read only `metadata.map.section === 'special'` sections, each again only when its count changed. Branch claude/map-tab-specials (worktree wt\map-tab-specials).
