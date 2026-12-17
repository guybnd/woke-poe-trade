---
id: WOKEPOET-952
title: 'PoE 2: port the whole PoE 1 loot filter (editor, Alt+F window, dock) as is'
status: Released
priority: High
effort: XL
assignee: unassigned
tags:
  - poe2
  - loot-filter
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-11T23:52:13.951Z'
    comment: Created ticket.
    id: a-2026-12-11t23-52-13-951z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-11T23:52:18.004Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-11t23-52-18-004z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-11T23:52:18.004Z'
  - type: activity
    user: Event Horizon
    date: '2026-12-12T00:47:37.173Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-12t00-47-37-173z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-12T00:47:37.445Z'
  - type: activity
    user: Agent
    date: '2026-12-12T01:32:39.995Z'
    comment: >-
      Part 1 merged: PR 1485
      (https://github.com/guybnd/woke-poe-trade/pull/1485). It ports the PoE 1
      editor, Alt+F card and dock to PoE 2, prices in exalts, uniques sorted
      like PoE 1 (chase / boss-only / boss+world), and makes the Alt+F card
      draggable. Next is part 2: waystone strictness, charms, runes/soul cores,
      league start and PoB rules. Then part 3: delete loot-filter/poe2 and the
      Delivered page.
    id: a-2026-12-12t01-32-39-995z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-12T01:32:43.543Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-12t01-32-43-543z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-12T01:32:43.543Z'
  - type: activity
    user: Event Horizon
    date: '2026-12-12T02:04:07.559Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-12t02-04-07-559z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-12T02:04:07.565Z'
  - type: activity
    user: Agent
    date: '2026-12-12T03:35:37.235Z'
    comment: >-
      PR 1492 merged (https://github.com/guybnd/woke-poe-trade/pull/1492): PoE 2
      now has Levelling & build. Other builds' weapons hide in the campaign, and
      the shared levelling and build modules take the game. Next: the Gear tab
      in PoE 2.
    id: a-2026-12-12t03-35-37-235z
  - type: activity
    user: Agent
    date: '2026-12-12T04:38:08.459Z'
    comment: >-
      PR 1496 merged: campaign gear, flask and quest rules (nothing falls to
      unknown, all-bases test). Parity table for Guy's picks:
      https://claude.ai/artifact/KmMBKYodSV5HCa6iRqoR1G (19 missing rows; the
      old PoE 2 Gear/Charms/waystone/safety-net code isn't wired into the shared
      window). PR 1495 waits for the picks.
    id: a-2026-12-12t04-38-08-459z
  - type: activity
    user: Agent
    date: '2026-12-12T05:59:31.988Z'
    comment: Updated implementation link.
    id: a-2026-12-12t05-59-31-988z
  - type: comment
    user: Agent
    comment: >-
      PR 1500 merged: PoE 2 loot filter parity (Gear tab, campaign
      flasks/boots/jewellery/armour, off-hand chips in both games, Vaal uniques,
      id flasks, exotic bases, safety net, waystone floor + ladder, Preview/rule
      counts, Waystones/Charms/Flasks rail rows). Open: identified-mod scoring
      in PoE 2 (no affix table).
    date: '2026-12-12T05:59:33.514Z'
    completionComment: true
    id: c-2026-12-12t05-59-33-514z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-12T05:59:33.514Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-12T05:59:37.139Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:45:07.932Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1500'
reviewState: null
version: '0000'
releasedAt: '2026-12-17T15:45:01.273Z'
releaseDocPath: release-notes/0000
---
Guy 2026-12-12: the PoE 2 loot filter window and its Alt+F rule window look nothing like PoE 1's and can't be moved; port the entire PoE 1 filter to PoE 2 as is, on our own filter (no reference filter).

Plan (thread "Port the PoE 1 loot filter to PoE 2"):
- M1: PoE 1's WidgetLootFilter runs in PoE 2 (index.ts swap removed), own skeleton with PoE 2 classes, Loot tab sections from PoE 2 item data + poe.ninja PoE 2 prices, PoE 2 matcher for Alt+F, PoE 2 file syntax check.
- M2: PoE 2-only pieces moved in: waystone-tier strictness ladder, charms, runes/soul cores, league start, PoB rules, carry-over of saved PoE 2 changes.
- M3: parity check in both games, remove loot-filter/poe2.
Parked first pass: branch poe2-own-filter (own2 as base, PoE 1 step names).
