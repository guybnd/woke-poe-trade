// "this session" and "last maps" in either game's Ctrl+Space, from Sessions'
// store (shared with its window and the dock), while that tool is on.
import { AppConfig } from '@/web/Config'
import { isWidgetTypeOn } from '../modules'
import { useNights } from '../session-story/store'
import { ANALYTICS_TYPE } from '../analytics/types'
import { rateTime } from '../shared/rate-time-now'
import { mapsLookup, sessionStoryLookup } from './lookups/session-story'
import type { Lookup } from './lookups/types'
import { joined } from './provider'

export const sessionOn = () => isWidgetTypeOn(AppConfig(), ANALYTICS_TYPE)

export function loadSession () {
  if (!sessionOn()) return
  const nights = useNights()
  nights.load().catch(() => {})
  nights.loadMaps().catch(() => {})
}

export function sessionLookup (): Lookup {
  const nights = useNights()
  const on = sessionOn()
  return joined(
    sessionStoryLookup(on ? nights.live.value : null, on ? nights.nights.value[0] ?? null : null, rateTime()),
    mapsLookup(on ? nights.maps.value : [])
  )
}
