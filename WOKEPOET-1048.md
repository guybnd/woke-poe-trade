---
id: WOKEPOET-1048
title: >-
  PoE 1 unique tooltips: fill name-only uniques from the wiki; Skin of the Lords
  base stats
status: Released
priority: Medium
effort: S
assignee: unassigned
tags: []
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-17T07:50:20.341Z'
    comment: Created ticket.
    id: a-2026-12-17t07-50-20-341z
  - type: activity
    user: Agent
    date: '2026-12-17T07:50:22.296Z'
    comment: Updated implementation link.
    id: a-2026-12-17t07-50-22-296z
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1660.

      - 55 PoE 1 uniques now get their mods from poewiki through the new
      build-poe1-wiki-uniques.mjs. It never changes an entry that poe.ninja gave
      mods.

      - Skin of the Lords and Tabula Rasa now drop the base's Energy Shield and
      requirements, and show their sockets in dim text.

      - Mod search: a wiki note line in angle brackets no longer breaks the "can
      roll" filter.

      - 32 PoE 1 uniques still have no mods; they have none anywhere.

      - PoE 2: its data didn't change; the PoE 2 wiki and search tests pass.
    date: '2026-12-17T07:50:24.495Z'
    completionComment: true
    id: c-2026-12-17t07-50-24-495z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-17T07:50:24.495Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-17T07:50:26.092Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:43:59.211Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1660'
needsAction: null
reviewState: null
version: '0'
releasedAt: '2026-12-17T15:43:55.610Z'
releaseDocPath: release-notes/0
---
> **TL;DR:** 55 PoE 1 uniques that showed only a name (random-mod jewels, unique maps, idols, Atziri's Reign, The Wellhook) now show their mods, read from poewiki. Skin of the Lords and Tabula Rasa no longer show the Simple Robe's ES and requirements.

Follow-up to WOKEPOET-1046. Guy picked "Yes, find a source", then asked to fix Skin of the Lords too.

Open: 32 uniques still have no mods anywhere: Vaal Aspects, contracts, Curios, Harbinger pieces. Some "reduced"/"less" ranges are written bigger number first, which the wiki and poe.ninja already do across both games; left as is.
