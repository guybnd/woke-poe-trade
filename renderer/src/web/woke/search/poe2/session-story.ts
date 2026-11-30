// Session story in PoE 2's Ctrl+Space: "this session" (tonight's numbers, or
// the last session's) and "last maps", the same answers as PoE 1's palette
// (lookups/session-story.ts), from PoE 2's own nights and maps.
import { AppConfig } from '@/web/Config'
import { isWidgetTypeOn } from '../../modules'
import { useNights } from '../../session-story/store'
import { SESSION_STORY_TYPE } from '../../session-story/widget'
import { mapsLookup, sessionStoryLookup } from '../lookups/session-story'
import { rateTime } from '../../shared/rate-time-now'
import type { Lookup } from '../lookups/types'
import type { Poe2SearchProvider } from './registry'

let asked = false

export const provider: Poe2SearchProvider = {
  id: 'session-story',
  order: 25,
  lookup (): Lookup {
    const nights = useNights()
    const on = isWidgetTypeOn(AppConfig(), SESSION_STORY_TYPE)
    // Read once per palette load (the store keeps them; the window reads them
    // too). Not per key: a locked file would be asked for on every key.
    if (on && !asked) {
      asked = true
      nights.load().catch(() => {})
      nights.loadMaps().catch(() => {})
    }
    const night = sessionStoryLookup(on ? nights.live.value : null, on ? nights.nights.value[0] ?? null : null, rateTime())
    const maps = mapsLookup(on ? nights.maps.value : [])
    return (query, ctx) => [...night(query, ctx), ...maps(query, ctx)]
  }
}
