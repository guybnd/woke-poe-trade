---
id: WOKEPOET-764
title: Retire the NeverSink-era screens once the new filter is done
status: Todo
priority: Low
effort: L
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-11-29T14:44:32.451Z'
    comment: Created ticket.
---
Guy (2026-11-29): once the new own-filter system is finished, retire the old NeverSink screens completely to clean up the app.

Scope to audit: FilterEditor.vue Rules page (RuleNav, tier table, StyleEditor right panel, Copy look from tier, LookStrip), Drop tiers (GearTab table view), Presets tab, Prices tab, NeverSink/GitHub/online source picking, filter-file banner/update flow, and anything only reachable when config.ownBase is false. Decide what happens to users still on a filter file (migrate to own filter, or keep a read-only view). Remove the code, i18n, tests and e2e specs that only serve those screens; watch the startup JS budget (should drop).

Blocked on: the new system being done. Related: WOKEPOET-763 (Preview click reached the hidden Rules page).
