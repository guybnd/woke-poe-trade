---
id: WOKEPOET-1200
title: Remove "Go back" to the old app (1.330.47) from Settings
status: Backlog
priority: None
effort: S
assignee: unassigned
tags: []
createdBy: Claude
updatedBy: Claude
type: chore
history:
  - type: activity
    user: Claude
    date: '2026-12-27T23:00:02.671Z'
    comment: Created ticket.
---
Guy, 28 Dec 2026: keep it in Settings for now, but remember to remove it. No date set.

The icon menu by the clock lost its line "Go back to 1.330.47, the app before this one" on 28 Dec (commit 99963cb45 on native-release-prep). Settings still has it.

**To remove**
- Settings > Install & updates: the row "The app before this one" with its "Go back" button (`spike/native/crates/settings-window/src/pages/general.rs`, row `today`, and the "Try again" that calls `rollback-today`).
- What only that button uses: `rollback-today` in `crates/install/src/update.rs`, `crates/pages` and `crates/settings-window/src/feature.rs`, its tests and the README part.
- The What's new line of 2.0.0 that says "You can go back to the old one here" (`renderer/src/web/woke/tab-bar/news/native-release-prep.ts`, then regenerate `crates/dock/data`).

**Look at first**
- `crates/install/README.md` says a new version that keeps failing at its start goes back by itself. For someone who just moved over, that can be to the old app. Decide whether that stays before deleting shared code.

**Keep**
- Going back to an earlier version of the native app.

**Done when** nothing in the app offers the old app, and going back to an earlier native version still works.
