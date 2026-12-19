// PoE 2 Map mods: its saved settings (on the Map mods window, beside PoE 1's
// profiles, which it never touches) and the mod list it loads.
import { shallowRef } from 'vue'
import { dataFileUrl, onSharedDataChange } from '../../app/live-data'
import type { ModRating } from '../rules'
import { REMNANT_RENAMED_VERSION, RENAMED_REMNANT_KEYS, defaultRemnantRatings } from './expedition'
import { RENAMED_KEYS, RENAMED_VERSION, defaultWaystoneRatings, moveRenamedRatings } from './waystone-rules'
import type { WaystoneData } from './waystone-rules'
import type { WaystoneMin } from './waystone-regex'
import type { TrialRating } from '../../search/poe2/trials-guide'
import type { Poe2PlannerState } from './planner'

// The two kinds of map item, each with its own mods, ratings and search.
export type Poe2ModKind = 'waystone' | 'tablet'
// The window's tabs: one per kind, the Planner, Juice (tablet and waystone
// mods by goal), Trials (your own danger ratings for trial modifiers) and
// Expedition (remnant mod ratings, no stash search).
export type Poe2Tab = Poe2ModKind | 'planner' | 'juice' | 'trials' | 'expedition'
const TABS: readonly Poe2Tab[] = ['waystone', 'tablet', 'planner', 'juice', 'trials', 'expedition']

export interface Poe2TabState {
  ratings: Record<string, ModRating>
  highlight: 'good' | 'bad'
  autoTrim: boolean
}

export interface Poe2MapModsState {
  waystone: Poe2TabState & { mins: Partial<Record<WaystoneMin, number>> }
  tablet: Poe2TabState & { type: string | null }
  juice: { goal: string }
  // The player's trial ratings over the computed ones, by chaosKey /
  // sekhemasKey (search/poe2/trials-guide.ts); Ctrl+Space's trial cards read them.
  trials: { ratings: Record<string, TrialRating> }
  // Remnant mod ratings (expedition.ts). Older configs lack it.
  expedition: { ratings: Record<string, ModRating> }
  tab: Poe2Tab
  // The last Waystones/Tablets tab: Juice and Trials keep its search for the paste hotkey.
  kind: Poe2ModKind
  // The Planner tab's goal, ticks and counts (planner.ts).
  planner?: Partial<Poe2PlannerState>
  regexText: { waystone: string, tablet: string }
  // Set once ratings saved under renamed mod lines were moved (RENAMED_KEYS),
  // so a rating the player clears later is never copied back.
  renamedV?: number
  // The same for remnant mods (RENAMED_REMNANT_KEYS).
  remnantRenamedV?: number
}

export function defaultPoe2State (): Poe2MapModsState {
  return {
    waystone: { ratings: defaultWaystoneRatings(), highlight: 'good', autoTrim: true, mins: {} },
    tablet: { ratings: {}, highlight: 'good', autoTrim: true, type: null },
    juice: { goal: 'rarity' },
    trials: { ratings: {} },
    expedition: { ratings: defaultRemnantRatings() },
    tab: 'waystone',
    kind: 'waystone',
    regexText: { waystone: '', tablet: '' },
    renamedV: RENAMED_VERSION,
    remnantRenamedV: REMNANT_RENAMED_VERSION
  }
}

// Fills in what an older or hand-edited config lacks.
export function poe2State (owner: { poe2?: Poe2MapModsState }): Poe2MapModsState {
  const d = defaultPoe2State()
  const s = owner.poe2
  if (!s || typeof s !== 'object') { owner.poe2 = d; return d }
  if (!s.waystone || typeof s.waystone.ratings !== 'object') s.waystone = d.waystone
  if (!s.waystone.mins || typeof s.waystone.mins !== 'object') s.waystone.mins = {}
  if (!s.tablet || typeof s.tablet.ratings !== 'object') s.tablet = d.tablet
  if (!s.juice || typeof s.juice.goal !== 'string') s.juice = d.juice
  if (!s.trials || !s.trials.ratings || typeof s.trials.ratings !== 'object') s.trials = d.trials
  if (!s.expedition || !s.expedition.ratings || typeof s.expedition.ratings !== 'object') s.expedition = d.expedition
  if (!TABS.includes(s.tab)) s.tab = 'waystone'
  // Older configs: the saved tab when it's a mod tab, else waystones.
  if (s.kind !== 'waystone' && s.kind !== 'tablet') s.kind = s.tab === 'tablet' ? 'tablet' : 'waystone'
  if (!s.regexText || typeof s.regexText !== 'object') s.regexText = d.regexText
  // Ratings saved under a mod line the data words differently now, moved once.
  if (s.renamedV !== RENAMED_VERSION) {
    moveRenamedRatings(s.waystone.ratings, RENAMED_KEYS.waystone)
    moveRenamedRatings(s.tablet.ratings, RENAMED_KEYS.tablet)
    s.renamedV = RENAMED_VERSION
  }
  if (s.remnantRenamedV !== REMNANT_RENAMED_VERSION) {
    moveRenamedRatings(s.expedition.ratings, RENAMED_REMNANT_KEYS)
    s.remnantRenamedV = REMNANT_RENAMED_VERSION
  }
  return s
}

export const waystoneData = shallowRef<WaystoneData | null>(null)
// The last read of the file failed (cleared when a read works).
export const waystoneFailed = shallowRef(false)
let job: Promise<WaystoneData | null> | null = null
// A read in flight when the data changes is dropped: read again, or the tab
// would wait for it forever.
onSharedDataChange(() => { const was = job; job = null; if (was) loadWaystoneData().catch(() => {}) })

export function loadWaystoneData (): Promise<WaystoneData | null> {
  if (!job) {
    const mine = fetch(dataFileUrl('poe2/waystone-mods.json'))
      .then(r => { if (!r.ok) throw new Error(String(r.status)); return r.json() as Promise<WaystoneData> })
      .then(d => { if (job === mine) { waystoneData.value = d; waystoneFailed.value = false } return d })
      // A failed read is tried again on the next ask; the tabs show it failed
      // and offer Try again (map mods polish, pick A).
      .catch(() => { if (job === mine) { job = null; waystoneFailed.value = true } return null })
    job = mine
  }
  return job
}
