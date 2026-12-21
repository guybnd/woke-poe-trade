---
id: WOKEPOET-884
title: Mod tiers from RePoE instead of poedb (PoE 1 and PoE 2)
status: Released
priority: None
effort: M
assignee: unassigned
tags:
  - data
  - poe2
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-880
history:
  - type: activity
    user: Agent
    date: '2026-12-02T05:12:11.717Z'
    comment: Created ticket.
    id: a-2026-12-02t05-12-11-717z
  - type: activity
    user: Agent
    date: '2026-12-02T05:12:11.717Z'
    comment: Created as subtask of WOKEPOET-880.
    id: a-2026-12-02t05-12-11-717z
  - type: comment
    user: Agent
    comment: >-
      Done for PoE 1 in PR 1383 (mod tiers from RePoE). PoE 2 tiers stay on
      poe2db: RePoE's PoE 2 export lacks essences and real spawn weights. Its
      stat_translations exist per-file (used by PR 1384), so PoE 2 tiers could
      move to RePoE later with those per-file translations, if that's ever worth
      it.
    date: '2026-12-02T09:04:35.942Z'
    selfAttested: true
    id: c-2026-12-02t09-04-35-942z
  - type: status_change
    from: Todo
    to: Done
    user: Agent
    date: '2026-12-02T09:04:36.546Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.640Z'
needsAction: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
data/mod-tiers.json (900 KB, build-mod-tiers.mjs) and data/poe2/mod-tiers.json (build-poe2-mod-tiers.mjs) are scraped from poedb/poe2db. Rebuild from repoe-fork mods.json (PoE 1) and poe2 mods, deriving tier numbers by mod level within each group/base as poedb does. Diff test vs shipped files over every mod/base; tier labels on real items (PoE 1 and PoE 2 fixtures) must match; accepted differences listed with reasons. Keep the poedb scripts until the diff is clean.
