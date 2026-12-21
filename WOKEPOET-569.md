---
id: WOKEPOET-569
title: 'Flaky e2e: map-mods-tabs ''checking a chart shows the verdict card'''
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - test
  - flaky
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-24T12:33:14.323Z'
    comment: Created ticket.
    id: a-2026-11-24t12-33-14-323z
  - type: comment
    user: Agent
    comment: >-
      Also flaked once each: trade.spec "reopen" and pins.spec "hideout-to-map
      spot".
    date: '2026-11-24T14:29:13.554Z'
    selfAttested: true
    id: c-2026-11-24t14-29-13-554z
  - type: comment
    user: Agent
    comment: >-
      Also flaked once each (PR 894 CI): glance-bar-fields.spec.ts "with the
      overlay open, the cog opens the bar settings"; dock-menu "undoing one
      dismissal".
    date: '2026-11-24T17:26:36.557Z'
    selfAttested: true
    id: c-2026-11-24t17-26-36-557z
  - type: comment
    user: Agent
    comment: >-
      Lead from the PR 904 thread: on master, map-mods-tabs.spec.ts > "checking
      a chart shows the verdict card with its mods" fails ~1 in 3. After Alt+M
      the Map check card says "That item isn't a map…" for
      items/chart-sandy-seabed.txt.
    date: '2026-11-25T03:34:13.221Z'
    selfAttested: true
    pin: true
    id: c-2026-11-25t03-34-13-221z
  - type: comment
    user: Agent
    comment: >-
      Also flaky on master: dock-menu :136 and chip-settings-layout :60. Cause:
      the Ctrl+Space search box is missing when they run after other specs in
      the same worker.
    date: '2026-11-25T06:22:15.855Z'
    selfAttested: true
    id: c-2026-11-25t06-22-15-855z
  - type: comment
    user: Agent
    comment: >-
      Ctrl+Space flakes (forbidden-pair, search-settings, chip-settings-layout
      :60) fixed in PR 927: early hotkey press before the lazy search widget
      mounted was lost. Not covered: map-mods-tabs chart, dock-menu :136.
    date: '2026-11-25T07:25:14.572Z'
    selfAttested: true
    pin: true
    id: c-2026-11-25t07-25-14-572z
  - type: comment
    user: Agent
    comment: >-
      map-mods-tabs chart-spec flake: root cause was a lost early Alt+M (lazy
      card chunk not loaded yet), fixed in PR 940
      (https://github.com/guybnd/woke-poe-trade/pull/940, c69f8a0). Still not
      covered: dock-menu :136.
    date: '2026-11-25T13:09:52.932Z'
    selfAttested: true
    pin: true
    id: c-2026-11-25t13-09-52-932z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-01T16:31:19.169Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-01t16-31-19-169z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-01T16:31:19.169Z'
  - type: activity
    user: Event Horizon
    date: '2026-12-01T17:01:21.938Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-01t17-01-21-938z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-01T17:01:34.118Z'
  - type: activity
    user: Agent
    date: '2026-12-01T17:12:42.586Z'
    comment: >-
      dock-menu :136 ("undoing one dismissal") was rewritten in PR 1205 (Nov 30:
      undoes the latest note; older-note case in dock-dismiss-undo.test.ts).
      Fake-game reports of 17 master runs on Dec 1: dock-menu never failed or
      flaked. Also fixed master-red run-timeline-poe2.spec.ts:33 (Act 2 split
      rounded to 0 s with all lines in one 450 ms log read) in PR 1368:
      https://github.com/guybnd/woke-poe-trade/pull/1368
    id: a-2026-12-01t17-12-42-586z
  - type: activity
    user: Agent
    date: '2026-12-01T17:54:33.285Z'
    comment: Updated implementation link.
    id: a-2026-12-01t17-54-33-285z
  - type: comment
    user: Agent
    comment: >-
      dock-menu :136 already fixed by PR 1205 (no dock-menu flake in 17 master
      runs on Dec 1). Master-red run-timeline-poe2 spec fixed in PR 1368. Other
      flakes seen on master today (price-check-add-mod timeouts,
      poe2-price-check-chips, loot-filter-editor, scarab-flip) are separate.
    date: '2026-12-01T17:54:38.765Z'
    completionComment: true
    id: c-2026-12-01t17-54-38-765z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-01T17:54:38.765Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T17:54:42.339Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.731Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1368'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Failed once in shard 2/4 on PR 864's CI run, passed on re-run. Investigate the timing/flake.
