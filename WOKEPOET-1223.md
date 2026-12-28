---
id: WOKEPOET-1223
title: 'Boss runs: filter for bosses you can farm'
status: Backlog
priority: None
effort: None
assignee: unassigned
tags:
  - boss-runs
  - native
createdBy: Claude
updatedBy: Claude
type: feature
history:
  - type: activity
    user: Claude
    date: '2026-12-28T05:59:52.625Z'
    comment: Created ticket.
---
Guy, 28 December 2026, for later, not now.

A filter in Boss runs that splits the bosses in two:

- **Farmable**: its entry item can be bought on the Currency Exchange, so you can run it again and again (an invitation, a fragment set, a breachstone).
- **Not farmable**: you have to find it on the Atlas, like the four anomaly maps.

Notes for whoever builds it:

- PoE 2's bosses are in `spike/native/crates/net/data/poe2-bosses.json` (branch `boss-drops`). `entry: []` means found on the Atlas, no `entry` means not known. Whether an entry item is really on the exchange still has to be checked for each one.
- Works in PoE 1 and PoE 2. In PoE 1 nearly every boss has an entry item.
- Open: what to do with bosses whose entry isn't known, and whether the Lineage gems tab gets the same filter.
