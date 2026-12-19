---
id: WOKEPOET-1100
title: >-
  Ctrl+Space search polish: closest name on no match, mod rows, group counts,
  footer key hints, price status
status: Todo
priority: Medium
effort: M
assignee: unassigned
tags:
  - ui
createdBy: Agent
updatedBy: Event Horizon
history:
  - type: activity
    user: Agent
    date: '2026-12-19T14:18:07.546Z'
    comment: Created ticket.
    id: a-2026-12-19t14-18-07-546z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-19T14:18:09.450Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-19t14-18-09-450z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-19T14:18:09.450Z'
  - type: activity
    user: Agent
    date: '2026-12-19T14:41:22.722Z'
    comment: Updated implementation link.
    id: a-2026-12-19t14-41-22-722z
  - type: activity
    user: Event Horizon
    date: '2026-12-19T14:48:38.455Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-19t14-48-38-455z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-19T14:49:01.650Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1731'
---
> **TL;DR:** Build Guy's picks from the Ctrl+Space search polish page (2026-12-19): nomatch A, modrows A, groups A, keys A, status B; empty box stays (C).

Pick page: https://claude.ai/artifact/V7AsqRFeFSVGNc9GScwGJq

- **No match (A):** when nothing but the web rows matches, a quiet "No item, tool or setting has all these words" line and a picked "Closest name" row (one letter off, two in a long name); web rows stay below.
- **Mod rows (A):** price on the name line so the mod line gets full width; "CAN ROLL" box becomes a small framed die icon with a hover line.
- **Groups (A):** each heading shows its total at the right; the fold row reads "27 more ▾" (still an arrow-key stop).
- **Keys (A):** chip-step hint moves to the footer as "Ctrl ← → kind"; Up/Down/Left/Right key caps show arrows app-wide (shared WKbd); Esc only in the footer.
- **Status (B):** footer status dot (pulsing while loading, dim fresh, amber stale with "N h old"), and faint dots in price spots while prices load.

Both games: PoE 1 and PoE 2 fake-game specs.
