---
id: WOKEPOET-1150
title: 'Native app: move Woke off Electron (Windows, both games)'
status: Backlog
priority: None
effort: XL
assignee: unassigned
tags: []
createdBy: Claude (connector)
updatedBy: Claude (connector)
type: epic
history:
  - type: activity
    user: Claude (connector)
    date: '2026-12-24T00:44:38.610Z'
    comment: Created ticket.
    id: a-2026-12-24t00-44-38-610z
---
> Filed by Claude through the connector. The user did not write this text.

Guy picked "go, after the cut" on 24 Dec 2026: https://claude.ai/artifact/Ds2WRZuRKDpFDaiecUsTqR

**Shape:** price check, loot filter, toolbar (dock) and hotkeys are native Rust. The other windows open in a browser (WebView2) only when needed. Windows only for now; keep the Windows parts separate so Linux stays possible.

**Why:** on the laptop, launch 0.3 s instead of 2.5 s, about a third of the memory, and price checks readable in 59 ms instead of 105 to 114.

**Where:** branch `native-spike`, notes in `spike/native/PARKED.md`. It never merges to master as it is.

**Subtasks** (each names this epic in its text)
1. Price check matches today's app after the cut
2. Live trade checks from copied items
3. Loot filter and the Alt + F card
4. Hotkeys
5. Toolbar (dock)
6. WebView2 windows: opening and one simple window
7. Trade site sign-in
8. Background: game log, sessions, stash and character reading
9. Background: builds (PoB) and screen reading
10. The other windows running in a browser
11. Settings, setup and moving existing users over
12. Installer, updates and crash reports
13. Speed, memory and real-game proof
14. Switch over from the Electron app

**Done when:** players can use the native app in both games instead of today's, with nothing missing that Guy wants to keep, and Guy has played with it and approved the switch.
