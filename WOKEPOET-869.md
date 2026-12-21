---
id: WOKEPOET-869
title: >-
  PoE 2 bug hunt follow-up: open items (waystone monster lines, listing
  currencies, regexText, missing stats, tablet names, league-start exhide,
  discord test)
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-863
history:
  - type: activity
    user: Agent
    date: '2026-12-01T16:31:15.219Z'
    comment: Created ticket.
    id: a-2026-12-01t16-31-15-219z
  - type: activity
    user: Agent
    date: '2026-12-01T16:31:15.219Z'
    comment: Created as subtask of WOKEPOET-863.
    id: a-2026-12-01t16-31-15-219z
  - type: activity
    user: Agent
    date: '2026-12-01T16:52:05.179Z'
    comment: >-
      Pick page (3 calls, recommended A built):
      https://claude.ai/artifact/Ta93KD3gWdFmHKu17s9Yt9
    id: a-2026-12-01t16-52-05-179z
  - type: activity
    user: Agent
    date: '2026-12-01T17:12:58.037Z'
    comment: Updated implementation link.
    id: a-2026-12-01t17-12-58-037z
  - type: comment
    user: Agent
    comment: >-
      PR 1370 merged: per-game Map mods paste key, waystone "to Monster Critical
      Damage Bonus" read (GAME_WORDINGS), tablet 6 / waystone 5 letter search
      words, league start skips NeverSink exhide catch-alls, discord test LF.
      Picks Ta93KD3gWdFmHKu17s9Yt9 pending (all A built).
    date: '2026-12-01T17:12:59.572Z'
    completionComment: true
    id: c-2026-12-01t17-12-59-572z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-01T17:12:59.572Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T17:13:00.475Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.770Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1370'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Follow-up to WOKEPOET-863 and PRs 1356/1358. Branch poe2-hunt-followup (wt\poe2-hunt-followup). Fix the sure ones in one PR with real PoE 2 item tests; the rest go on a short pick page with the recommended default built.
