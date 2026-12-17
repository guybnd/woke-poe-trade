---
id: WOKEPOET-980
title: 'PoE 2 gems: uncut gem chip in gem tooltips'
status: Released
priority: Medium
effort: S
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-13T06:31:19.640Z'
    comment: Created ticket.
    id: a-2026-12-13t06-31-19-640z
  - type: activity
    user: Agent
    date: '2026-12-13T06:35:38.117Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1526 open (option A
      built). Pick page https://claude.ai/artifact/VnVqVL1TC8NPNd55bHPCZg
      awaiting Guy's pick. CI + adversarial review running.
    id: a-2026-12-13t06-35-38-117z
  - type: activity
    user: Agent
    date: '2026-12-13T06:44:25.458Z'
    comment: Updated implementation link.
    id: a-2026-12-13t06-44-25-458z
  - type: comment
    user: Agent
    comment: >-
      Shipped PR 1526: uncut gem chip (icon, name, level N+) under the name in
      every PoE 2 gem tooltip (hover, Ctrl+Space, Builds window); foot line
      removed; lineage/granted say why in the chip. PoE 1 untouched (test). Pick
      page still open for Guy (A built).
    date: '2026-12-13T06:44:27.058Z'
    completionComment: true
    id: c-2026-12-13t06-44-27-058z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-13T06:44:27.058Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-13T06:44:27.488Z'
  - type: comment
    user: Agent
    comment: >-
      Follow-up: Guy found the chip too intrusive. PR
      https://github.com/guybnd/woke-poe-trade/pull/1527 (merged) moves it into
      the tooltip header's corner as the uncut gem icon with a roman numeral.
      Delivered page updated: https://claude.ai/artifact/WsuHPrTk7BLPrurbEyZxRV
    date: '2026-12-13T07:38:39.512Z'
    selfAttested: true
    id: c-2026-12-13t07-38-39-512z
  - type: comment
    user: Agent
    comment: >-
      Delivered picks shipped: PR
      https://github.com/guybnd/woke-poe-trade/pull/1529 (merged). Inline badge
      on Ctrl+Space gem results, no doubled tooltip on the selected row.
      Delivered page updated.
    date: '2026-12-13T10:23:38.507Z'
    selfAttested: true
    id: c-2026-12-13t10-23-38-507z
  - type: comment
    user: Agent
    comment: >-
      Bug hunt pick A (uncut-line) shipped: PR
      https://github.com/guybnd/woke-poe-trade/pull/1531 merged. PoE 2 gem
      tooltips now show the "Cut from an Uncut ... of level N or higher"
      sentence as a dim line beside the badge.
    date: '2026-12-13T11:47:29.235Z'
    selfAttested: true
    id: c-2026-12-13t11-47-29-235z
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:31.686Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1526'
needsAction: null
reviewState: null
version: '000'
releasedAt: '2026-12-17T15:44:36.116Z'
releaseDocPath: release-notes/000
---
> **TL;DR** Show which uncut gem cuts a PoE 2 gem as a chip (uncut gem icon + "level N+") at the top of the gem tooltip, instead of a grey foot line. PoE 1 untouched.

Guy's ask (13 Dec): show the gemcutter source more clearly. Pick page: https://claude.ai/artifact/VnVqVL1TC8NPNd55bHPCZg (A tooltip chip, recommended and being built; B list badges; C both). Branch gemcutter-chip.
