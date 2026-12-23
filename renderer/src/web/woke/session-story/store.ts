// Finished nights, saved in woke-docs/session-story/nights.json, and the night
// still going. Profit and the best drop come from the stash reader (Net
// worth), when it read during the night.
import { computed, shallowRef } from 'vue'
import { createGlobalState } from '@vueuse/core'
import { useLeagues } from '@/web/background/Leagues'
import { usePoeninja } from '@/web/background/Prices'
import { hostRequest } from '../shared/host'
import { docStore } from '../shared/doc-store'
import { stashGainsBetween } from '../shared/stash-gains'
import { NIGHT_GAP_MS, bestDrop, hasPlay, isNightStory, keepNight, summarize } from './story'
import type { NightDraft, NightStory } from './story'
import { isSkippedArea, skipVersion } from '../shared/skip-areas'
import { RECENT_MAPS_KEY, dayKey, isMapRecord, keepMap, mapsCollection, nightsCollection } from '../shared/map-history'
import type { MapRecord } from '../shared/map-history'
import { ledgerKey, netWorthDocs } from '../shared/net-worth-docs'

export const NIGHTS_KEY = 'nights'
const DRAFT_KEY = 'tonight'
function isNightDraft (v: unknown): v is NightDraft {
  const d = v as NightDraft | null
  return !!d && typeof d.startedAt === 'number' && typeof d.lastAt === 'number' && Array.isArray(d.segs) && Array.isArray(d.deaths)
}
const RECENT = 20
const mapRecords = (saved: unknown): MapRecord[] => Array.isArray(saved) ? saved.filter(isMapRecord) : []

export const useNights = createGlobalState(() => {
  // Nights finished while the file can't be read stay, and go on top of the
  // file's once it reads.
  const { value: nights, error: loadError, load, update: updateNights } = docStore<NightStory[]>({
    collection: nightsCollection, key: NIGHTS_KEY, parse: (saved) => Array.isArray(saved) ? saved.filter(isNightStory) : [], empty: () => []
  })
  const live = shallowRef<NightStory | null>(null)
  // Nights finished since the app started: wakes the dock icon.
  const finished = shallowRef(0)
  // The last RECENT maps, newest first. Kept with the nights, not in
  // map-history: the history tab lists that folder.
  const recent = docStore<MapRecord[]>({
    collection: nightsCollection, key: RECENT_MAPS_KEY, parse: (saved) => mapRecords(saved).sort((a, b) => b.enteredAt - a.enteredAt).slice(0, RECENT), empty: () => []
  })
  const maps = recent.value
  // The newest map saved, vaults included, for Map history while it's open.
  const lastSaved = shallowRef<MapRecord | null>(null)
  // Maps not in their day's file yet (it may be locked for a while).
  const unsaved = new Set<string>()
  const days = docStore<MapRecord[]>({
    collection: mapsCollection,
    parse: mapRecords,
    empty: () => [],
    fresh: true,
    onWrite: (day, _key, saved) => {
      saved.then(ok => {
        // As saved: merged with an earlier visit to the same map. Oldest first.
        for (const m of ok ? [...day].reverse() : []) if (unsaved.delete(m.key)) lastSaved.value = m
      }).catch(() => {})
    }
  })
  const mapsError = computed(() => recent.error.value || days.error.value)
  // Saves run one at a time: each reads its day after the last one wrote.
  let saving: Promise<void> = Promise.resolve()

  const loadMaps = () => recent.load()

  // Try again after a read error (Map history's error rows).
  async function retryMaps (): Promise<void> {
    await Promise.all([recent.load(), days.error.value ? days.load() : null])
  }

  async function saveMap (rec: MapRecord): Promise<void> {
    await loadMaps()
    // A map entered again after a quiet gap or a restart joins its first
    // visit, so it's saved on that visit's day: past midnight, the second half
    // went to the next day alone and the run summary kept only that half.
    const first = maps.value.find(m => m.key === rec.key)
    const key = dayKey(first ? Math.min(first.enteredAt, rec.enteredAt) : rec.enteredAt)
    const league = useLeagues().selectedId.value
    const row = { ...rec, npcs: [...rec.npcs], ...(league ? { league } : {}) }
    // Vaults go to their day only: the recent list feeds the toast's averages.
    if (!isSkippedArea(row.name)) {
      await recent.update(list => keepMap(list, row).slice(0, RECENT))
    }
    await days.load(key)
    unsaved.add(row.key)
    await days.update(list => keepMap(list, row), key)
  }

  function addMap (rec: MapRecord): Promise<void> {
    saving = saving.then(() => saveMap(rec)).catch(() => {})
    return saving
  }

  // Stash numbers for the night, when the reader read inside it (or within
  // the quiet gap after, which is when the last map's loot lands).
  // A night that ended because the game restarted gets no extra time: the
  // next one starts right away. Reads already counted for an earlier night
  // never count again.
  async function withStash (story: NightStory): Promise<NightStory> {
    const league = useLeagues().selectedId.value
    const divine = usePoeninja().xchgRate.value ?? null
    const to = story.endedByOpening ? story.endedAt : story.endedAt + NIGHT_GAP_MS
    if (!league) return { ...story, divine, stashTo: to }
    const before = nights.value.find(n => n.startedAt < story.startedAt)
    const from = Math.max(story.startedAt, (before?.stashTo ?? 0) + 1)
    const [gains, ledger] = await Promise.all([
      stashGainsBetween(league, from, to).catch(() => null),
      (hostRequest('doc-get', { collection: netWorthDocs(), key: ledgerKey(league) }) as Promise<{ diffs?: unknown } | null>).catch(() => null)
    ])
    const diffs = Array.isArray(ledger?.diffs) ? ledger.diffs as Parameters<typeof bestDrop>[0] : []
    return {
      ...story,
      divine,
      stashTo: to,
      profitChaos: gains && gains.reads ? gains.chaos : null,
      best: bestDrop(diffs, from, to)
    }
  }

  async function finish (draft: NightDraft): Promise<NightStory> {
    await load()
    const story = await withStash(summarize(draft))
    const saved = updateNights(list => keepNight(list, story))
    if (live.value?.id === story.id) live.value = null
    finished.value++
    await saved
    return story
  }

  // The night being read, kept here so turning the window's module off and on
  // again carries on with it.
  let draft: NightDraft | null = null
  let liveSig = ''
  // The night being read is also saved as it goes, so an app
  // restart carries on with it: the log's start-up tail only reaches back
  // about 256 KB, a dozen maps or so.
  let savedSig = ''
  // Nothing is written until the saved one has been read (a write first would wipe it).
  let draftRead = false
  function saveDraft (d: NightDraft | null) {
    if (!draftRead) return
    // While the nights file can't be read, a night that finished in that time
    // lives only in the draft: nothing replaces it until the nights are saved.
    if (loadError.value) return
    // On an area change, and at most once a minute otherwise (long hideout stretches).
    const sig = d ? `${d.startedAt}:${d.segs.length}:${Math.floor(d.lastAt / 60_000)}` : ''
    if (sig === savedSig) return
    savedSig = sig
    hostRequest('doc-put', { collection: nightsCollection(), key: DRAFT_KEY, value: d && hasPlay(d) ? d : null }).catch(() => {})
  }
  // The saved night, unless it's one already finished.
  async function readDraft (): Promise<NightDraft | null> {
    // Strict: a draft that can't be read right now isn't "none", and a
    // shorter night rebuilt from the log's tail mustn't be saved over it.
    let saved: unknown
    try {
      saved = await (hostRequest('doc-get-strict', { collection: nightsCollection(), key: DRAFT_KEY }) as Promise<unknown>)
    } catch {
      return null
    }
    draftRead = true
    if (!isNightDraft(saved)) return null
    if (nights.value.some(n => n.startedAt === saved.startedAt || n.endedAt >= saved.lastAt)) return null
    return saved
  }
  function setLive (d: NightDraft | null) {
    draft = d
    saveDraft(d)
    // Once a minute at most while nothing changes, so Ctrl+Space doesn't redo
    // its answers on every log line.
    const sig = d ? `${skipVersion()}:${d.startedAt}:${d.segs.length}:${d.deaths.length}:${d.levels?.length ?? 0}:${d.segs[d.segs.length - 1]?.name}:${Math.floor(d.lastAt / 60_000)}:${d.afkAt ?? ''}` : ''
    if (sig === liveSig) return
    liveSig = sig
    live.value = d && hasPlay(d) ? { ...summarize(d), ...(d.afkAt != null ? { afkSince: d.afkAt } : {}) } : null
  }
  const keptDraft = () => draft

  return { nights, live, loadError, finished, load, finish, setLive, keptDraft, readDraft, maps, lastSaved, mapsError, loadMaps, retryMaps, addMap }
})
