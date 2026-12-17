---
id: WOKEPOET-1045
title: 'Loot filter: price-driven chancing bases (PoE 1 + PoE 2)'
status: Grooming
priority: Medium
effort: M
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-17T06:43:09.640Z'
    comment: Created ticket.
    id: a-2026-12-17t06-43-09-640z
  - type: comment
    user: Agent
    comment: >-
      Three picks before building: (1) replace NeverSink's chancing section or
      add to it? (2) count a base by its best unique or by the chance-weighted
      average? (3) default threshold, for example 5 div?
    date: '2026-12-17T06:43:12.093Z'
    id: c-2026-12-17t06-43-12-093z
  - type: swimlane_change
    swimlane: require-input
    action: set
    user: Agent
    date: '2026-12-17T06:43:12.093Z'
    comment: >-
      Three picks before building: (1) replace NeverSink's chancing section or
      add to it? (2) count a base by its best unique or by the chance-weighted
      average? (3) default threshold, for example 5 div?
swimlane: require-input
needsAction: null
---
> **TL;DR:** Highlight normal bases worth chancing (Heavy Belt, Utility Belt…) based on what their chanceable uniques are worth today, instead of only NeverSink's fixed chancing list.

## Today
- We keep NeverSink's own **Chancing bases** section as it is (`hh` = Leather and Heavy belts, `names.ts:201`; *Recipes and links* in `nav.ts:99`; PoE 2 *Gear › Chancing bases* in `poe2/sections.ts:77`; `7chancing.mp3` sound).
- That list is fixed. A base like Utility Belt only shows if NeverSink puts it there, and nothing checks current unique prices.
- We already price a base by the uniques it can be, with chances (Uniques tab, Alt+F card, `shared/uniques-on-base`). Boss-only and non-drop uniques are already marked as not chanceable. Today that is used for **unique** drops only.

## Ask
- Add a rule for **normal, non-corrupted** bases whose chanceable uniques are worth more than a threshold you set: top unique value, average weighted by chance, or both (open).
- Leave out uniques a Chance Orb can't make (boss-only, league rewards, vendor recipes).
- Settings: on/off, the threshold in chaos or divines, and maybe a minimum item level or a check on the influence/base variant. Its own look, with the chancing sound.
- Show it in the filter UI with a list of matching bases and the unique that drives each one, with item tooltips on each row.
- PoE 1 and PoE 2. PoE 2 chancing works differently, so check which uniques it can make there.

## Open questions
- Replace NeverSink's `chancing` section, or add to it?
- Which value counts: the best unique, or the chance-weighted average?
- Default threshold?
