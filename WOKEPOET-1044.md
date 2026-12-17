---
id: WOKEPOET-1044
title: 'Runeshape scan: fold RuneTracker (rune + rumour marks) into Woke, PoE 2 only'
status: Grooming
priority: Medium
effort: L
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: Agent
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
swimlane: require-input
needsAction: null
---
> **TL;DR:** Port Guy's RuneTracker app (E:\Git\RuneshapePriceChecker) into Woke as a PoE 2-only scan mode built on the existing essence/map scan: gilded-rune marks in the Runeshape Combinations panel and tier marks on Island Rumours. Port the rune/rumour logic to TypeScript; drop the C# app's own capture, OCR, dashboard, updater and pricing, which Woke already has.

## Source
- Repo: `E:\Git\RuneshapePriceChecker` (C# .NET 8, WPF + WinForms, ~33k lines). Fork of Barragek0/RuneshapePriceChecker with no LICENSE file: port only Guy's own rune/rumour code (`src/Runes`, `src/Rumours`, `RuneIconFingerprinter`, the marker/rumour overlays, `ocr/*.json`, `ocr/rune-icons`), not the upstream pricing/OCR core.

## Port (to TS)
- Rune catalog (34 runes, tier, weight: Opulent 3, Power 2, blue tier 0.5, rest 1), Combinations table (`rune-combinations.json`, poe2db refresh script), row scorer, carried-this-run state, reset.
- Rumour table (19 rumours, `rumour-tiers.json`), nearest-match on mangled OCR, charted-node tooltip read.
- Rune icon fingerprinting (unbound sprites) in the OpenCV vision worker.
- Marks: grey slash (carried), green (new), orange (weight >= 2), one star on the top pick; rumour tier + map + what it's for, star on best of three.

## Reuse in Woke
- `main/src/woke/map-scan.ts` / `essence-scan-vision.ts` capture + OCR worker, overlay, hotkeys, settings, logs, PoE 2 ninja pricing.

## Drop
- WPF dashboard, Settings window, capture-box setup overlay, Windows OCR / native Tesseract, updater, Sentry, bug report tool, poe2scout client.

## Risks
- Tesseract (wasm) vs Windows OCR quality on Combinations row names: test early against the repo's 1080p fixtures.
- PoE 2 only: hidden behind a game check in PoE 1, with a test that it never runs there.

## Order
1. Rumours (smallest, proves the scan path). 2. Rune rows: names + marks. 3. Icon matching. 4. Library / carried-runes tab + What's new.

Design picks: pick page (link in history).
