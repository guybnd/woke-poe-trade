// PoE 2 Expedition for Map mods and the price check (0.5). Pure logic, no Vue.
//
// In 0.5 an Expedition Logbook is plain stackable currency: "Reveals an Ocean
// Biome on the Atlas", used at a Logbook Expedition node. It has no mods to
// read, and a Saga picks the boss of the next reveal. The danger is in the
// remnants you meet in the run, so Map mods rates remnant mods (Expedition tab)
// and the price check of a Logbook or Saga lists the ones you marked.
//
// Data: public/data/poe2/expedition-mods.json (scripts/build-poe2-expedition-mods.mjs).
import { shallowRef } from 'vue'
import { dataFileUrl, onSharedDataChange } from '../../app/live-data'
import type { ModRating } from '../rules'

export interface RemnantMod {
  lines: string[]
  // P = the remnant's downside (monsters get stronger), S = its upside.
  kind: 'P' | 'S'
  id?: string
}

export interface IslandMod {
  lines: string[]
  // The boss lines never roll: the biome or a Saga picks the boss.
  boss?: string
  level?: number
}

export interface ExpeditionData {
  v: number
  built: string
  remnant: RemnantMod[]
  island: IslandMod[]
}

export const SAGA_BOSS: Record<string, string> = {
  "Medved's Saga": 'Medved, Feller of Heroes',
  "Vorana's Saga": 'Vorana, Last to Fall',
  "Uhtred's Saga": 'Uhtred, Covetous Traitor',
  "Olroth's Saga": 'Olroth, Origin of the Fall'
}
export const ALDURS_SAGA = "Aldur's Saga"
export const LOGBOOK = 'Expedition Logbook'

export type ExpeditionItemKind = 'logbook' | 'saga'

// price-check/CheckedItem.vue and map-mods/WidgetMapCheck.vue test the same
// names with their own regex, before this chunk loads: keep them in step.

// By the item's name: 0.5's item class for these isn't pinned down, and the
// name is the same in every copy.
export function expeditionItemKind (refName: string): ExpeditionItemKind | null {
  if (refName === LOGBOOK) return 'logbook'
  if (refName === ALDURS_SAGA || SAGA_BOSS[refName]) return 'saga'
  return null
}

// What a Saga does, in short.
export function sagaLine (refName: string): string | null {
  if (refName === ALDURS_SAGA) return 'Adds special mods to the Grand Expeditions your next Logbook reveals'
  const boss = SAGA_BOSS[refName]
  return boss ? `Your next Logbook's biome has ${boss.split(',')[0]} in it` : null
}

// A remnant mod's key, what its rating is saved under: all its lines, since
// two mods can share a first line ("50% increased number of Rare Monsters").
export const remnantKey = (m: { lines: string[] }) => m.lines.join('\n')

// Remnant mods the data words differently now (by remnantKey), since it was
// built from the game's own tables: the game says "a random Curse" where
// poe2db said "1 random Curse". Map mods moves a saved rating once
// (poe2State, remnantRenamedV); raise REMNANT_RENAMED_VERSION with new entries.
export const REMNANT_RENAMED_VERSION = 1
export const RENAMED_REMNANT_KEYS: Record<string, string[]> = {
  'Runic Monsters apply 1 random Curse on Hit': ['Runic Monsters apply a random Curse on Hit']
}

// A fresh profile rates no remnant mods (Guy's pick B, 2026-12-01): which
// ones hurt depends on the build, so the player marks them.
export function defaultRemnantRatings (): Record<string, ModRating> {
  return {}
}

export interface RatedRemnant { mod: RemnantMod, rating: ModRating }

// Your rated remnant mods, Bad first, then Care, then Want.
export function ratedRemnants (data: ExpeditionData, ratings: Record<string, ModRating>): RatedRemnant[] {
  const order: Record<ModRating, number> = { deadly: 0, warn: 1, good: 2, ok: 3 }
  return data.remnant
    .map(mod => ({ mod, rating: ratings[remnantKey(mod)] ?? 'ok' }))
    .filter(r => r.rating !== 'ok')
    .sort((a, b) => order[a.rating] - order[b.rating])
}

// "Medved", "Olroth" bosses with the area level they need.
export function islandBosses (data: ExpeditionData): IslandMod[] {
  return data.island.filter(m => m.boss)
}

export const expeditionData = shallowRef<ExpeditionData | null>(null)
// The last read of the file failed (cleared when a read works).
export const expeditionFailed = shallowRef(false)
let job: Promise<ExpeditionData | null> | null = null
// A read in flight when the data changes is dropped: read again, or the tab
// would wait for it forever.
onSharedDataChange(() => { const was = job; job = null; if (was) loadExpeditionData().catch(() => {}) })

export function loadExpeditionData (): Promise<ExpeditionData | null> {
  if (!job) {
    const mine = fetch(dataFileUrl('poe2/expedition-mods.json'))
      .then(r => { if (!r.ok) throw new Error(String(r.status)); return r.json() as Promise<ExpeditionData> })
      .then(d => { if (job === mine) { expeditionData.value = d; expeditionFailed.value = false } return d })
      // A failed read is tried again on the next ask; the tabs show it failed
      // and offer Try again (map mods polish, pick A).
      .catch(() => { if (job === mine) { job = null; expeditionFailed.value = true } return null })
    job = mine
  }
  return job
}
