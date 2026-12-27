---
id: WOKEPOET-890
title: 'Core items, stats and client strings from game tables (all languages)'
status: Done
priority: None
effort: XL
assignee: unassigned
tags:
  - data
createdBy: Agent
updatedBy: Agent
parentId: WOKEPOET-880
history:
  - type: activity
    user: Agent
    date: '2026-12-02T12:24:48.344Z'
    comment: Created ticket.
    id: a-2026-12-02t12-24-48-344z
  - type: activity
    user: Agent
    date: '2026-12-02T12:24:48.344Z'
    comment: Created as subtask of WOKEPOET-880.
    id: a-2026-12-02t12-24-48-344z
  - type: activity
    user: Agent
    date: '2026-12-02T14:03:51.174Z'
    comment: >-
      Stats part merged: PR https://github.com/guybnd/woke-poe-trade/pull/1388
      (b2b3b7f). stats.ndjson (en) refreshed from game .csd + trade list by
      renderer/scripts/refresh-poe1-stats.mjs; +1,317 lines, no old read/search
      changed (poe1-data-parity.test.ts vs stats-before.json baseline). Map mods
      left to hand-kept lines. Left: items.ndjson, client_strings,
      ru/ko/cmn-Hant stats.
    id: a-2026-12-02t14-03-51-174z
  - type: activity
    user: Agent
    date: '2026-12-02T14:59:04.614Z'
    comment: >-
      Part 2 merged: PR 1389 (f9af304), renderer/scripts/refresh-poe1-items.mjs.
      items.ndjson additions now come from game tables + trade lists. Gem max
      level comes from the experience tables: 825 of 826 gems agree;
      Convocation's table is wrong (game is lvl 1). Replay of 3.29 → 3.30: 220
      of 225 found, 0 extras, 5 reported for hand lines. Left: client strings,
      ru/ko/cmn-Hant stats.
    id: a-2026-12-02t14-59-04-614z
  - type: activity
    user: Agent
    date: '2026-12-02T15:24:42.063Z'
    comment: >-
      Part 3 merged: PR 1390
      (https://github.com/guybnd/woke-poe-trade/pull/1390). The English wording
      sheet is checked against the game's ClientStrings every week (111/111
      match). Next: gem tooltips (tips/gems.json) from game files instead of
      RePoE.
    id: a-2026-12-02t15-24-42-063z
  - type: activity
    user: Agent
    date: '2026-12-02T16:10:41.653Z'
    comment: >-
      PR 1392 merged (https://github.com/guybnd/woke-poe-trade/pull/1392): gem
      tooltips (tips/gems.json) now built from game files (build-gem-tips.mjs +
      scripts/game-data/stat-text.mjs). Next: base/currency/tattoo text
      (own-bases branch).
    id: a-2026-12-02t16-10-41-653z
  - type: activity
    user: Agent
    date: '2026-12-02T19:55:38.191Z'
    comment: >-
      More merged on 2026-12-02:

      - PR 1399: gem_quality guard on the PoE 1 builds (no data change).

      - PR 1400: loot filter item lists now come from game tables (all 1,592
      rows identical).

      - PR 1401: trade-data-patch game wordings now come from stat_descriptions
      with statHash trade ids, not RePoE (2,340 of 2,346 on a replay, none
      wrong).


      Can't come from the client files: the gear placement for the Delve/Temple
      mod-tier carry-over. Temple *EnhancedMod* and Delve *Delve item mods carry
      only default:0 weights, so they stay with poedb.


      Left: upstream-data.yml still merges APT's items and stats for
      en/ru/ko/cmn-Hant. Retiring it for English is a call for Guy.
    id: a-2026-12-02t19-55-38-191z
  - type: comment
    user: Agent
    date: '2026-12-27T23:08:25.453Z'
    comment: >-
      Board check 28 Dec 2026. English items and stats come from the game files
      and the trade site, checked every three hours (PRs 1978, 2013). The other
      languages were dropped on purpose (PR 1961).
    completionComment: true
    id: c-2026-12-27t23-08-25-453z
  - type: status_change
    from: Todo
    to: Done
    user: Agent
    date: '2026-12-27T23:08:25.454Z'
subtasks:
  - WOKEPOET-897
  - WOKEPOET-898
needsAction: null
---
Owner: thread "Audit licences and plan dropping the fork".

Goal of the epic: prove feature-complete PoE 1 systems run on our own game-file extraction, no third party.

Build the core en/ru/ko/cmn-Hant items.ndjson, stats.ndjson and client_strings from game tables plus GGG trade data, replacing the upstream APT data merge (upstream-data.yml). Estimate: about 3 to 5 days.
