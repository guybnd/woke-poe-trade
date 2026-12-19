---
id: WOKEPOET-1094
title: >-
  Craft polish pass: locks, history, essence grid, tier column, rail keys, loose
  ends
status: In Progress
priority: Medium
effort: L
assignee: unassigned
tags:
  - craft
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-19T14:17:54.393Z'
    comment: Created ticket.
    id: a-2026-12-19t14-17-54-393z
  - type: activity
    user: Agent
    date: '2026-12-19T14:40:18.427Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1730 open; review fixes
      in; waiting on CI.
    id: a-2026-12-19t14-40-18-427z
---
> **TL;DR:** Build Guy's 19 Dec Craft polish picks in one PR, PoE 1 + PoE 2.

Pick page: https://claude.ai/artifact/FscUSjXY5nPsM8j7FEiq2p (source E:\Git\woke\scratch\polish-craft\build.mjs)

- locks A: a full side's rows fade but keep their odds (no row lock; heading lock + pips); a row blocked for its own reason gets its own mark: link icon (mod group taken), "ilvl N" (item level), grade mark (below orb level), lock otherwise.
- history A: the folded Craft log heading is the last press (icon + note, steps · spent); the "Last" box and the spent count beside the strip go.
- essgrid A: roman rank heads (hover names the rank), Prefixes then Suffixes groups (no P/S letters), one-rank essences in one row ("Corrupted" PoE 1, "One of a kind" PoE 2).
- rowtags A: tier range keeps its T ("T1–T11") but loses the gold box (plain faint text); on-item rows keep the green box; essence-only rows show the essence icon alone.
- rail B: hairline gap between action groups (basic / other / bone / forge / essences); keys 1–9 pick up the nth rail orb (faint number in the corner), Space uses the held orb; off while typing.
- leftovers A: data source as an "i" in the tab row; no implicit = one-line "Implicits none" heading; from-scratch shows a white card of the picked base instead of the dashed sentence.

Branch woke/craft-polish-pass, worktree E:\Git\woke\wt\craft-polish-pass.
