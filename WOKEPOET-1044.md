---
id: WOKEPOET-1044
title: 'Runeshape scan: fold RuneTracker (rune + rumour marks) into Woke, PoE 2 only'
status: Released
priority: Medium
effort: L
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-17T06:42:13.132Z'
    comment: Created ticket.
    id: a-2026-12-17t06-42-13-132z
  - type: comment
    user: Agent
    comment: >-
      Pick page: https://claude.ai/artifact/9jDz1WFsMM3apKxA8yCSAg. Six picks:
      (1) is Runeshape / Uncharted Waters still in PoE 2 1.0 (Runes of Aldur
      ended; Conquerors of Wraeclast opened 11 Dec), (2) when the scan runs, (3)
      rune mark look, (4) rumour tags, (5) prices on reward rows, (6) where
      weights and carried runes live. Mocks are drawn over RuneTracker's own
      1080p and rumour test captures. Building starts once all are picked.
    date: '2026-12-17T06:47:24.755Z'
    id: c-2026-12-17t06-47-24-755z
  - type: swimlane_change
    swimlane: require-input
    action: set
    user: Agent
    date: '2026-12-17T06:47:24.756Z'
    comment: >-
      Pick page: https://claude.ai/artifact/9jDz1WFsMM3apKxA8yCSAg. Six picks:
      (1) is Runeshape / Uncharted Waters still in PoE 2 1.0 (Runes of Aldur
      ended; Conquerors of Wraeclast opened 11 Dec), (2) when the scan runs, (3)
      rune mark look, (4) rumour tags, (5) prices on reward rows, (6) where
      weights and carried runes live. Mocks are drawn over RuneTracker's own
      1080p and rumour test captures. Building starts once all are picked.
  - type: comment
    user: Agent
    comment: >-
      Picked on the page: still=A (both in 1.0), when=B (hotkey toggle like
      Essence scan), marks=B (Woke look), rumours=A (tier + map + what's there
      beside the panel), prices=A (reward row prices, Woke's PoE 2 prices),
      library=A (carried runes on dock panel, weights in scan settings).
    date: '2026-12-17T07:17:31.444Z'
    id: c-2026-12-17t07-17-31-444z
  - type: swimlane_change
    swimlane: require-input
    action: cleared
    user: Agent
    date: '2026-12-17T07:17:31.444Z'
    comment: >-
      Picked on the page: still=A (both in 1.0), when=B (hotkey toggle like
      Essence scan), marks=B (Woke look), rumours=A (tier + map + what's there
      beside the panel), prices=A (reward row prices, Woke's PoE 2 prices),
      library=A (carried runes on dock panel, weights in scan settings).
  - type: activity
    user: Agent
    date: '2026-12-17T07:17:51.077Z'
    comment: Updated description.
    id: a-2026-12-17t07-17-51-077z
  - type: status_change
    from: Grooming
    to: Todo
    user: Agent
    date: '2026-12-17T07:17:52.838Z'
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-17T07:18:35.633Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-17t07-18-35-633z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-17T07:18:35.633Z'
  - type: activity
    user: Event Horizon
    date: '2026-12-17T07:49:15.402Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-17t07-49-15-402z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-17T07:49:15.597Z'
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-17T08:15:42.245Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-17t08-15-42-245z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-17T08:15:42.245Z'
  - type: activity
    user: Event Horizon
    date: '2026-12-17T08:46:15.678Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-17t08-46-15-678z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-17T08:46:15.680Z'
  - type: activity
    user: Agent
    date: '2026-12-17T09:29:50.021Z'
    comment: Updated implementation link.
    id: a-2026-12-17t09-29-50-021z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1666 (merged): Runeshape scan, PoE 2's RuneTracker in Woke.


      What it does:

      - Alt+U marks the gilded runes on the Combinations panel: gold glow, green
      line, slash, and a star on the best pick.

      - Each reward gets its poe.ninja price.

      - Alt+G or a right-click marks a rune carried. Alt+G also works over a
      socketed rune's tooltip.

      - A rune the scan can't name shows "?" and you name it once.

      - Island Rumours get tier chips left of the panel. A charted island's
      tooltip shows which rumour it was.

      - Settings has the weights (with tier colours) and the named glyphs (with
      Forget).

      - PoE 1 is unchanged; tests confirm the tool is hidden there.


      Proof: about 50 runeshape tests across the vision, unit and fake-game
      suites, and every CI check passed. The 1080p, 1440p and 4K (upscaled)
      captures all read correctly.


      Not shown: the live game, a real 4K capture, and a real socketed-rune
      tooltip.
    date: '2026-12-17T09:29:54.643Z'
    completionComment: true
    id: c-2026-12-17t09-29-54-643z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-17T09:29:54.643Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-17T09:29:56.101Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:43:58.378Z'
swimlane: null
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1666'
reviewState: null
version: '0'
releasedAt: '2026-12-17T15:43:55.610Z'
releaseDocPath: release-notes/0
---
> **TL;DR:** Port Guy's RuneTracker app (E:\Git\RuneshapePriceChecker) into Woke as a PoE 2-only "Runeshape scan" on the Essence scan model: a hotkey toggles it; it marks gilded runes in the Runeshape Combinations panel, prices reward rows, and rates Island Rumours in Uncharted Waters. Port Guy's rune/rumour logic to TypeScript; drop the C# app's own capture, OCR, dashboard, updater and pricing.

## Picks (2026-12-17, pick page https://claude.ai/artifact/9jDz1WFsMM3apKxA8yCSAg)
- Both mechanics are still in PoE 2 1.0: build both.
- When: hotkey on/off like Essence scan (dock icon while on, stops after 30 min away).
- Rune marks, Woke look: carried = dimmed + red (#ff8a7a) slash; valuable = gold (#ffe2a0) glow outline; top pick = gold star in bronze disc; new normal-weight rune = thin green line. No name tags.
- Rumours: tier chip (S+ pink, A+ yellow, A green, B blue, C grey, D red), map name and what it holds, beside the panel lined up with each line; star on the best of three.
- Reward rows: price chip before each reward's name, Woke's own PoE 2 prices, item tooltip on hover.
- Carried runes + Reset run on the scan's dock panel; per-rune weights in the scan's settings editor.

## Source
- `E:\Git\RuneshapePriceChecker` (C# .NET 8). Fork of Barragek0/RuneshapePriceChecker with no LICENSE: port only Guy's own code (`src/Runes`, `src/Rumours`, `RuneIconFingerprinter`, marker/rumour overlays, `ocr/*.json`, `ocr/rune-icons`). Reward-row pricing is written fresh on Woke's price list.
- Shipped weights are in `ocr/rune-catalog.json` (Opulent 20, Power 18, Rebirth 16, Death 14, Bond 12, Life 10, most 2). Its README's "Opulent 3, Power 2" is stale.

## Reuse in Woke
- `main/src/woke/map-scan.ts`, `essence-scan-vision.ts`, `renderer/src/web/woke/essence-scan/*` (widget, hotkey, overlay layer, editor), PoE 2 ninja prices.

## PRs (in order)
1. Rumours: rumour table + nearest match, Uncharted Waters read, tier tags.
2. Rune rows: gilded-cell detection, Combinations-table naming, marks, reward-row prices.
3. Rune icon fingerprinting for rows whose name can't be read.
4. Weights in settings, carried runes + reset on the dock panel, mark hotkey, What's new line, release note.

## Acceptance criteria
- [ ] Runeshape scan exists only in PoE 2; in PoE 1 it is hidden and never starts.
- [ ] Hotkey toggles the scan; dock icon shows while it runs.
- [ ] Uncharted Waters: each of the three rumours gets tier, map and what it holds beside the panel; best one starred.
- [ ] Combinations panel: gilded runes marked per the picks; top pick starred; carried runes slashed.
- [ ] Reward rows show a price chip from Woke's PoE 2 prices, with item tooltip.
- [ ] Carried runes list + Reset run on the dock panel; weights editable in the scan's settings.
- [ ] What's new line and release note.

## Test plan
- Port RuneTracker's fixtures (`tests/fixtures/runeicons/1920x1080`, `2560x1440`, `tests/fixtures/rumours/*`) into `testing/fixtures/poe2` and run the vision code against them in vitest: 1080p rows give Power at cell 3 and Toxic at cell 7 of the 10x row; the rumour captures match Cold as ice / Nothin' to drink / Stardrinker.
- Unit tests for the rumour nearest-match (mangled OCR strings from RuneTracker's RumourSimulator), the Combinations lookup, and the row scorer.
- Fake-game spec with `game: 'poe2'` showing the marks, and a PoE 1 spec proving the widget is absent.
- Not provable without the game: live panel reads at other resolutions.
