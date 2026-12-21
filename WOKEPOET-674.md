---
id: WOKEPOET-674
title: 'PoE2 13: rewrites'
status: Done
priority: None
effort: None
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: Agent
parentId: WOKEPOET-661
history:
  - type: activity
    user: Agent
    date: '2026-11-28T00:51:22.573Z'
    comment: Created ticket.
    id: a-2026-11-28t00-51-22-573z
  - type: activity
    user: Agent
    date: '2026-11-28T00:51:22.573Z'
    comment: Created as subtask of WOKEPOET-661.
    id: a-2026-11-28t00-51-22-573z
  - type: agent_session
    sessionId: d286a3cb-e230-4e47-b38e-fa1966fd2a80
    startedAt: '2026-12-21T16:18:50.943Z'
    status: completed
    progress:
      - timestamp: '2026-12-21T16:18:56.910Z'
        message: Reading WOKEPOET-674
        type: tool
        data:
          toolName: mcp__event-horizon__get_ticket
          parameters:
            ticketId: WOKEPOET-674
      - timestamp: '2026-12-21T16:18:57.130Z'
        message: Reading WOKEPOET-661
        type: tool
        data:
          toolName: mcp__event-horizon__get_ticket
          parameters:
            ticketId: WOKEPOET-661
      - timestamp: '2026-12-21T16:18:58.633Z'
        message: Looking through the board
        type: tool
        data:
          toolName: mcp__event-horizon__list_tickets
          parameters:
            search: WOKEPOET-6
            includeAll: true
            tag: poe2
      - timestamp: '2026-12-21T16:19:00.281Z'
        message: Reading WOKEPOET-681
        type: tool
        data:
          toolName: mcp__event-horizon__get_ticket
          parameters:
            ticketId: WOKEPOET-681
      - timestamp: '2026-12-21T16:19:04.609Z'
        message: >-
          WOKEPOET-674 is a **folder ticket, with no work of its own**. It's
          step 13 of the PoE 2 support plan (WOKEPOET-661), and it groups the
          tools that couldn't simply be copied over from PoE 1 and had to be
          **rewritten for PoE 2**. Each tool has its own subtask.


          | Tool | Ticket | Status |

          |---|---|---|

          | Loot filter | 677 | Released |

          | Campaign | 678 | Released |

          | PoB builds (PoB 2) | 679 | Released |

          | Waystones / map check | 680 | Released |

          | **Atlas** | **681** | **Todo** |

          | Boss runs | 682 | Released |

          | Gem versions | 683 | Released |


          So **only the atlas rewrite is left** according to the board; I
          haven't checked the code. WOKEPOET-681 has an empty description, so
          what a PoE 2 atlas tool should do isn't written down yet.


          I'd keep 674 open until 681 is done or you decide to drop it. If you
          want, I can look at what the PoE 1 atlas tool does and draft a
          description for 681.
    user: Claude Code
    date: '2026-12-21T16:18:50.943Z'
    enginePid: 1317486
    outcome: Claude Code paused — waiting for user input.
    originalProgressCount: 5
    finalMessage: >-
      WOKEPOET-674 is a **folder ticket, with no work of its own**. It's step 13
      of the PoE 2 support plan (WOKEPOET-661), and it groups the tools that
      couldn't simply be copied over from PoE 1 and had to be **rewritten for
      PoE 2**. Each tool has its own subtask.


      | Tool | Ticket | Status |

      |---|---|---|

      | Loot filter | 677 | Released |

      | Campaign | 678 | Released |

      | PoB builds (PoB 2) | 679 | Released |

      | Waystones / map check | 680 | Released |

      | **Atlas** | **681** | **Todo** |

      | Boss runs | 682 | Released |

      | Gem versions | 683 | Released |


      So **only the atlas rewrite is left** according to the board; I haven't
      checked the code. WOKEPOET-681 has an empty description, so what a PoE 2
      atlas tool should do isn't written down yet.


      I'd keep 674 open until 681 is done or you decide to drop it. If you want,
      I can look at what the PoE 1 atlas tool does and draft a description for
      681.
    endedAt: '2026-12-21T16:19:04.025Z'
  - type: status_change
    from: Todo
    to: Done
    user: You
    date: '2026-12-21T16:20:17.423Z'
subtasks:
  - WOKEPOET-677
  - WOKEPOET-678
  - WOKEPOET-679
  - WOKEPOET-680
  - WOKEPOET-681
  - WOKEPOET-682
  - WOKEPOET-683
baselineCommit: b572759cb8e423ed9b0a357faaa8e07c97e7903d
tokenMetadata:
  inputTokens: 251628
  outputTokens: 878
  costUSD: 0.28699
  costIsEstimated: false
  cacheReadTokens: 186740
  cacheCreationTokens: 64880
needsAction: null
---
Tools that need a PoE2 rewrite, one subtask each: loot filter, campaign, PoB builds (PoB 2), waystones / map check, atlas, boss runs, gem versions.
