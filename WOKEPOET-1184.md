---
id: WOKEPOET-1184
title: 'Native design 6: one way to keep a file, and no lock that stays broken'
status: Backlog
priority: None
effort: M
assignee: unassigned
tags: []
createdBy: Claude (connector)
updatedBy: Claude (connector)
type: chore
history:
  - type: activity
    user: Claude (connector)
    date: '2026-12-24T15:05:29.647Z'
    comment: Created ticket.
---
> Filed by Claude through the connector. The user did not write this text.

Part of epic WOKEPOET-1150.

**Now:** `crates/base` has shared routines for whole-file writes and for telling "missing" from "can't be read". Several stores still treat an unreadable file as an empty one and then save over it (window places and looks in `overlay/place.rs` are an example). About 200 places also use `.lock().unwrap()`: after one crash in a part, every later use of that lock crashes too.

**Wanted:** a small kept-file type on `crates/base` that loads once, puts a damaged file aside, refuses to save over an unreadable one, and writes away from the window's thread. A shared lock helper that carries on after a crash.

**Done when:** every file the player would miss goes through it, a test per store proves an unreadable file is left alone, and no plain `.lock().unwrap()` is left outside tests.
