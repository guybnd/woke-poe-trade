---
id: WOKEPOET-1042
title: >-
  Net worth: PoE 2 stash sync settings on its own page, a hint in Sales, and
  gear left out by default
status: In Progress
priority: Medium
effort: M
assignee: unassigned
tags:
  - net-worth
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-17T05:39:49.027Z'
    comment: Created ticket.
    id: a-2026-12-17t05-39-49-027z
  - type: activity
    user: Agent
    date: '2026-12-17T05:47:00.582Z'
    comment: >-
      Branch nw-stash-settings (wt\nw-stash-settings), commit 726ec7a85. New
      left-out key 'nonunique' (gear searches uniques only), default unless the
      player changed the list. Switch on Settings › Net worth (PoE 2), hint in
      PoE 2 Sales view. Main tests: 54 pass on branch, 6 new ones fail on
      master. Checks running on CI (PoE open).

      Guy's sync found 1 item: 6 of 10 categories left out, and only tab "2"
      (one waystone) is public; no currency in any public tab.
    id: a-2026-12-17t05-47-00-582z
---
> **TL;DR:** PoE 2 stash sync is hidden under All modules, so Guy couldn't find it from Net worth. Show the stash reader + PoE 2 stash sync rows on Settings › Net worth, hint at turning it on from Net worth's PoE 2 Sales view, and leave weapons, armour and rare gear out of the sync by default.

- Settings › Net worth page shows the same stash rows (stash reader; PoE 2 stash sync in PoE 2).
- Net worth PoE 2 Sales view, sync off: a line + button that turns stash sync on (or goes to the setting).
- Default "Leave out of the sync": weapons, armour, rare gear kinds (only for players who haven't touched the list).
