---
id: WOKEPOET-979
title: 'Builds: Solved Exile links explain how to import; accept pasted .xml'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-13T05:13:23.629Z'
    comment: Created ticket.
    id: a-2026-12-13t05-13-23-629z
  - type: comment
    user: Agent
    comment: >-
      Asked Guy in the project thread
      (cmsg_01TFAVQEVFL8KKQ8fhVfpfJoLPHjcgBzWdo8u4TkBa9xDU) whether to also
      build a hidden-window import of the bare link; default is the how-to
      message.
    date: '2026-12-13T05:13:33.357Z'
    selfAttested: true
    id: c-2026-12-13t05-13-33-357z
  - type: comment
    user: Agent
    comment: 'Guy: keep the how-to message, no hidden-window import. Shipping PR 1522.'
    date: '2026-12-13T05:21:09.078Z'
    selfAttested: true
    id: c-2026-12-13t05-21-09-078z
  - type: activity
    user: Agent
    date: '2026-12-13T05:23:19.403Z'
    comment: Updated implementation link.
    id: a-2026-12-13t05-23-19-403z
  - type: comment
    user: Agent
    comment: >-
      PR 1522 merged: Solved Exile links and SEB1 codes show the Share › Copy
      build code how-to; pasted build .xml accepted (game-checked, needs
      <Build>). Tests in both games.
    date: '2026-12-13T05:23:22.210Z'
    completionComment: true
    id: c-2026-12-13t05-23-22-210z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-13T05:23:22.211Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-13T05:23:24.382Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:45:02.377Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1522'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-17T15:45:01.273Z'
releaseDocPath: release-notes/0000
---
> **TL;DR** Solved Exile build links carry the site's own SEB1 format, not a PoB code, so the app can't download a build from them. The import now says how (Share › Copy build code) and also accepts a build's pasted .xml text. Branch solvedexile-import.

Found: page embeds `window.__SE_SHARED_BUILD__ = { code: "SEB1:..." }` (raw deflate of a binary format with item/template tables); the site builds the PoB XML with its own in-browser PoB (WASM). Share › Copy build code gives a real PoB code. Option left open for Guy: a hidden-window import that drives the site's export.
