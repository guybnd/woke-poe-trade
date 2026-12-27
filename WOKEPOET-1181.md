---
id: WOKEPOET-1181
title: 'Native design 3: the input thread never waits on a window'
status: Backlog
priority: None
effort: L
assignee: unassigned
tags: []
createdBy: Claude (connector)
updatedBy: Claude
type: chore
history:
  - type: activity
    user: Claude (connector)
    date: '2026-12-24T15:05:26.821Z'
    comment: Created ticket.
    id: a-2026-12-24t15-05-26-821z
  - type: comment
    user: Claude
    date: '2026-12-27T23:08:27.222Z'
    comment: >-
      Board check 28 Dec 2026, against the native app. Partly there: after a
      second without an answer from the overlay, clicks and keys go back to the
      game. platform.rs is still about 2,700 lines and not split as wanted.
    selfAttested: true
    id: c-2026-12-27t23-08-27-222z
---
> Filed by Claude through the connector. The user did not write this text.

Part of epic WOKEPOET-1150.

**Now:** `crates/app/src/platform.rs` (over 1,400 lines) does hotkeys, focus, the clipboard, pasting and window placement. Some of its calls wait for the overlay's thread, so a stuck window can hold up keys, also the key that should rescue you.

**Wanted:** split it into input, focus, clipboard and placement. The input side only sends messages. One place knows which keys are really held and which window is in front. Windows calls that other crates repeat (clipboard, front window, starting a program) move there too.

**Done when:** with the overlay's thread deliberately stopped, hotkeys still reach the game and the rescue key still gives the game its focus back, in both games' stand-in runs.
