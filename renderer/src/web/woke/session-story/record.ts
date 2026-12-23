// Reads play sessions and maps from Client.txt as they happen and saves them
// (store.ts). Called once, from the Sessions window's setup.
import { onUnmounted, watch } from 'vue'
import { lineTime } from '../campaign/log-tail'
import { followGameLog } from '../shared/game-log'
import { isSkippedArea, knownAreaName, setSkipAreas } from '../shared/skip-areas'
import { setAreaSkip } from '../shared/map-areas'
import { MapLog } from './map-log'
import { useNights } from './store'
import { NIGHT_GAP_MS, NightTracker } from './story'

// `skipAreas`: the vaults and other areas not counted as maps (Settings).
export function recordPlay (skipAreas: () => string[] | undefined): void {
  const store = useNights()
  // Net worth and the deaths use the same list.
  setAreaSkip((areaId) => isSkippedArea(knownAreaName(areaId)))
  watch(skipAreas, (list, old) => {
    setSkipAreas(list)
    // Tonight's card and Ctrl+Space follow a changed list right away.
    if (old !== undefined || list !== undefined) store.setLive(store.keptDraft())
  }, { immediate: true, deep: true })

  const mapLog = new MapLog((rec) => { store.addMap(rec).catch(() => {}) })
  const tracker = new NightTracker((draft) => {
    mapLog.finish(draft.lastAt)
    store.finish(draft).catch(() => {})
  })
  // Back after the module was off: carry on with the night it was reading.
  tracker.draft = store.keptDraft()

  function syncLive () {
    store.setLive(tracker.draft)
  }

  // Ends a night once the log has been quiet: one timer, pushed back with each
  // line, so nothing wakes up while you play.
  let quietTimer: ReturnType<typeof setTimeout> | undefined
  function armQuiet () {
    clearTimeout(quietTimer)
    if (!tracker.draft) return
    quietTimer = setTimeout(() => {
      tracker.tick(Date.now())
      syncLive()
    }, NIGHT_GAP_MS + 1000)
  }

  let tailLines = new Set<string>()
  let stopLog: (() => void) | null = null
  let stopped = false
  onUnmounted(() => {
    // The map being read is saved as it stands.
    if (mapLog.current) mapLog.finish(Date.now())
    stopped = true
    stopLog?.()
    clearTimeout(quietTimer)
  })

  // Saved nights first, so the tail only replays what came after the last one.
  Promise.all([store.load(), store.loadMaps()]).then(async () => {
    // After an app restart: the night as saved, then the tail adds what came after.
    const saved = await store.readDraft()
    if (!tracker.draft) tracker.draft = saved
    if (stopped) return
    // The character the last saved map was run on, until the log names one.
    const lastMap = store.maps.value[0]
    if (lastMap?.char && lastMap.className && lastMap.charLevel != null) {
      mapLog.char = { name: lastMap.char, className: lastMap.className, level: lastMap.charLevel + lastMap.levelsGained }
    }
    stopLog = followGameLog({
      since: () => null,
      onTail: (tail) => {
        tailLines = new Set(tail.lines)
        // Read again when the game opens a new log: only lines not seen yet.
        const lastEnd = Math.max(store.nights.value[0]?.endedAt ?? 0, tracker.draft?.lastAt ?? 0)
        // The last map left, not the first in the list: one gone back into is
        // listed by its first visit. From that second on, since leaving a map can
        // be the next one's area line (keepMap drops what's saved already).
        const mapsEnd = Math.max(0, ...store.maps.value.map(m => m.leftAt))
        const mapsRead = mapLog.lastAt
        for (const line of tail.lines) {
          const at = lineTime(line)
          if (at != null && at > lastEnd) tracker.feed(line, at)
          if (at != null && at >= mapsEnd && at > mapsRead) mapLog.feed(line, at)
        }
        // A night that went quiet while the app was closed ends now.
        tracker.tick(Date.now())
        syncLive()
        armQuiet()
      },
      onLines: (lines) => {
        for (const { line, at } of lines) {
          if (tailLines.delete(line)) continue
          tracker.feed(line, at)
          mapLog.feed(line, at)
        }
        syncLive()
        armQuiet()
      }
    })
  })
}
