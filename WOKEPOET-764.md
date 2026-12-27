---
id: WOKEPOET-764
title: Retire the NeverSink-era screens once the new filter is done
status: Done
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
    id: a-2026-11-29t14-44-32-451z
  - type: activity
    user: Agent
    date: '2026-12-01T01:56:01.783Z'
    comment: >-
      PR 1297 merged (1f52a64): NeverSink PoE 1 update check/offer, GitHub
      download and ns-* IPC removed; filters still on NeverSink from GitHub move
      onto our own (file name kept). Left here: the NeverSink-era screens for
      filter-file users and NeverSink wording in tab help.
    id: a-2026-12-01t01-56-01-783z
  - type: comment
    user: Agent
    date: '2026-12-27T23:08:25.392Z'
    comment: >-
      Board check 28 Dec 2026. Done with "Loot filter: only our own filter" (PR
      1946), and native never had the old screens.
    completionComment: true
    id: c-2026-12-27t23-08-25-392z
  - type: status_change
    from: Todo
    to: Done
    user: Agent
    date: '2026-12-27T23:08:25.394Z'
needsAction: null
---
Guy (2026-11-29): once the new own-filter system is finished, retire the old NeverSink screens completely to clean up the app.

Scope to audit: FilterEditor.vue Rules page (RuleNav, tier table, StyleEditor right panel, Copy look from tier, LookStrip), Drop tiers (GearTab table view), Presets tab, Prices tab, NeverSink/GitHub/online source picking, filter-file banner/update flow, and anything only reachable when config.ownBase is false. Decide what happens to users still on a filter file (migrate to own filter, or keep a read-only view). Remove the code, i18n, tests and e2e specs that only serve those screens; watch the startup JS budget (should drop).

Blocked on: the new system being done. Related: WOKEPOET-763 (Preview click reached the hidden Rules page).
