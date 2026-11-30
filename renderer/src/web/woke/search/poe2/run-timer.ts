// The run timer in Ctrl+Space for PoE 2: a Ctrl+Space provider (registry.ts)
// for the card in run-timer-card.ts.
import { AppConfig } from '@/web/Config'
import { RUN_TIMER_TYPE, type RunTimerWidget } from '../../campaign/run-timer'
import type { Lookup } from '../lookups/types'
import type { Poe2SearchProvider } from './registry'
import { matchesRunTimer, runTimerCard } from './run-timer-card'

function lookup (): Lookup {
  // Read here, so the results follow the timer's runs.
  const w = AppConfig().widgets.find(x => x.wmType === RUN_TIMER_TYPE && x.wmWants === 'show') as RunTimerWidget | undefined
  return (query, ctx) => {
    if (!w || !matchesRunTimer(query)) return []
    const card = runTimerCard(w, ctx.now)
    return card ? [card] : []
  }
}

// Beside the campaign zones (80).
export const provider: Poe2SearchProvider = { id: 'run-timer', order: 82, lookup }
