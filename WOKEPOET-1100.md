---
id: WOKEPOET-1100
title: >-
  Ctrl+Space search polish: closest name on no match, mod rows, group counts,
  footer key hints, price status
status: Released
priority: Medium
effort: M
assignee: unassigned
tags:
  - ui
createdBy: Agent
updatedBy: You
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
  - type: activity
    user: Agent
    date: '2026-12-19T15:20:37.306Z'
    comment: Updated implementation link.
    id: a-2026-12-19t15-20-37-306z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR #1731 (squash 3d9187e). Ctrl+Space search: when nothing
      matches, a Closest name row shows (typo finder); prices sit on the name
      line; can-roll is a die icon; headings show counts; fold rows read "N
      more"; the key hint moved to the footer ("Ctrl ← → kind"); and a dot shows
      price status (pulses while loading, amber when stale). App-wide: key caps
      draw Up/Down/Left/Right as arrows. Checked with unit tests and fake-game
      specs in PoE 1 and PoE 2. Open: not tried in the real game, and the amber
      stale state has no screenshot.
    date: '2026-12-19T15:20:39.838Z'
    completionComment: true
    id: c-2026-12-19t15-20-39-838z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-19T15:20:39.838Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-19T15:20:42.021Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.402Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1731'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** Build Guy's picks from the Ctrl+Space search polish page (2026-12-19): nomatch A, modrows A, groups A, keys A, status B; empty box stays (C).

Pick page: https://claude.ai/artifact/V7AsqRFeFSVGNc9GScwGJq

- **No match (A):** when nothing but the web rows matches, a quiet "No item, tool or setting has all these words" line and a picked "Closest name" row (one letter off, two in a long name); web rows stay below.
- **Mod rows (A):** price on the name line so the mod line gets full width; "CAN ROLL" box becomes a small framed die icon with a hover line.
- **Groups (A):** each heading shows its total at the right; the fold row reads "27 more ▾" (still an arrow-key stop).
- **Keys (A):** chip-step hint moves to the footer as "Ctrl ← → kind"; Up/Down/Left/Right key caps show arrows app-wide (shared WKbd); Esc only in the footer.
- **Status (B):** footer status dot (pulsing while loading, dim fresh, amber stale with "N h old"), and faint dots in price spots while prices load.

Both games: PoE 1 and PoE 2 fake-game specs.
