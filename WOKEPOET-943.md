---
id: WOKEPOET-943
title: 'PoE 2 1.0 launch readiness: league name and hour, Acts 5 and 6, maps build'
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-661
history:
  - type: activity
    user: Agent
    date: '2026-12-10T01:05:12.047Z'
    comment: Created ticket.
    id: a-2026-12-10t01-05-12-047z
  - type: activity
    user: Agent
    date: '2026-12-10T01:05:12.047Z'
    comment: Created as subtask of WOKEPOET-661.
    id: a-2026-12-10t01-05-12-047z
  - type: comment
    user: Agent
    comment: >-
      PoE 2 1.0 readiness page with nine picks for Guy:
      https://claude.ai/artifact/WypWbmnTYApazAMzyPgsXy. Launch fixes: PR 1450.
    date: '2026-12-10T01:13:59.068Z'
    selfAttested: true
    id: c-2026-12-10t01-13-59-068z
  - type: activity
    user: Agent
    date: '2026-12-10T01:30:50.022Z'
    comment: Updated implementation link.
    id: a-2026-12-10t01-30-50-022z
  - type: comment
    user: Agent
    comment: >-
      Merged in PR 1450: 1.0 league name and hour, six-act run timer, Act 6
      areas, poe2db maps and mod weights steps, shield classes from launch. Open
      picks: https://claude.ai/artifact/WypWbmnTYApazAMzyPgsXy
    date: '2026-12-10T01:30:53.604Z'
    completionComment: true
    id: c-2026-12-10t01-30-53-604z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-10T01:30:53.604Z'
  - type: comment
    user: Agent
    comment: Merged (83c43359).
    date: '2026-12-10T01:30:58.152Z'
    completionComment: true
    id: c-2026-12-10t01-30-58-152z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-10T01:30:58.152Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.966Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1450'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Launch blockers found against GGG's 1.0.0 patch notes (pathofexile2.com/news/683) and launch FAQ (news/93):

- League start mode was set for "Forbidden Rites" at 21:00 UTC. 1.0's league is Conquerors of Wraeclast, 11 Dec 19:00 UTC.
- Fresh PoE 2 profiles pointed at Runes of Aldur, which has ended.
- Run timer and area build stop at Act 4/5; 1.0 has Acts 5 and 6 and no interludes.
- poe2db hides area ids in its links now, so the maps step of npm run poe2-refresh reads 0 maps.
- Loot filter rules for Tower Shields, Crest Shields and Targes were held back as unknown classes.

Launch-day data swap stays WOKEPOET-736.
