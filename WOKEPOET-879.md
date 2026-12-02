---
id: WOKEPOET-879
title: Replace remaining upstream code piece by piece
status: Todo
priority: Low
effort: XL
assignee: unassigned
tags:
  - legal
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-02T04:11:56.691Z'
    comment: Created ticket.
    id: a-2026-12-02t04-11-56-691z
---
Guy's note on the licence audit (rewrite pick A): "ticket to replace stuff one by one as we progress later."

Upstream (Awakened PoE Trade) code left, by git blame on 2026-12-02 (7.8% of app code, a lower bound): price check window/filters/trade queries ~8.1k lines (51%), item parser ~2.4k (86%), overlay shell + hotkeys + windowing + main entry ~2.4k, old settings pages / old UI parts / stopwatch / item info / item search / map check ~1.9k, data loaders / background prices / host files / vision bridge ~1.5k. Blame script: E:\Git\woke\scratch\licence-audit\blame.mjs.

No rush and not for licence reasons (MIT lets us keep it with SnosMe's notice). Replace an area when a feature touches it anyway; start with the parts Woke already has its own version of (old settings pages, old UI parts). Every replacement tested in PoE 1 and PoE 2.
