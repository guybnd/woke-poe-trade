// Instilling in PoE 2's Ctrl+Space: which amulet notables three Distilled
// Emotions give, cheapest first, priced from poe.ninja, as PoE 1's amulet
// anoints list oils (both from lookups/anoint-list.ts). A notable's own card
// (tree.ts) already shows its three emotions; this is the list across notables.
//
//   "instill", "anoint": the cheapest anoints, and every emotion's price.
//   "anoint life", "instill fire": the notables that do it, cheapest first.
import { onSharedDataChange } from '@/web/woke/app/live-data'
import { shallowRef } from 'vue'
import { loadPoe2PassiveTreeFile } from '@/assets/data/poe2/passive-tree'
import { poe2Passives } from '../lookups/tree'
import type { Passive } from '../lookups/tree'
import { anointListLookup, anointRecipes, recipeCost } from '../lookups/anoint-list'
import type { AnointGame } from '../lookups/anoint-list'
import type { Lookup } from '../lookups/types'
import type { Poe2SearchProvider } from './registry'

export { ANOINT_LIMIT } from '../lookups/anoint-list'

export interface Anoint {
  name: string
  stats: string[]
  // The three emotions, as the game names them.
  emotions: string[]
  anointOnly?: true
}

// Every notable an amulet can be instilled with, once each.
export function readAnoints (passives: readonly Passive[]): Anoint[] {
  return anointRecipes(passives).map(({ oils, ...r }) => ({ ...r, emotions: oils }))
}

// "Concentrated Liquid Isolation" -> "Isolation (Concentrated)".
export function shortEmotion (name: string): string {
  const m = /^(Ancient )?(?:(Diluted|Concentrated|Potent) )?Liquid (\w+)$/.exec(name)
  if (!m) return name
  const grade = [m[1]?.trim(), m[2]].filter(Boolean).join(' ')
  return grade ? `${m[3]} (${grade})` : m[3]
}

export function anointCost (a: Anoint, price: (name: string) => number | null): number | null {
  return recipeCost(a.emotions, price)
}

export const ANOINT_GROUP = 'Instilling'

export const POE2_ANOINTS: AnointGame = {
  id: 'poe2:instill',
  group: ANOINT_GROUP,
  ask: /^(?:instil(?:l|ls|led|ling)?|anoints?|anointed|anointing|emotions?|distilled)$/,
  filler: /^amulets?$/,
  short: shortEmotion,
  overviewName: 'Instilling: cheapest anoints',
  overviewSub: n => `${n} notables · three Distilled Emotions each`,
  oilsLabel: 'Distilled Emotions',
  hint: 'Add a word for what you want ("anoint life", "instill fire") to list the notables that do it.',
  noPrices: 'poe.ninja has no emotion prices for this league yet.',
  stash: 'Liquid'
}

export function instillLookup (anoints: readonly Anoint[]): Lookup {
  return anointListLookup(anoints.map(({ emotions, ...a }) => ({ ...a, oils: emotions })), POE2_ANOINTS)
}

const anoints = shallowRef<Anoint[] | null>(null)
let askedAt = 0
onSharedDataChange(() => { anoints.value = null; askedAt = 0 })
function load () {
  if (anoints.value || Date.now() - askedAt < 60_000) return
  const mine = askedAt = Date.now()
  loadPoe2PassiveTreeFile()
    .then(file => { if (askedAt === mine) anoints.value = readAnoints(poe2Passives(file)) })
    .catch(e => { console.warn('[search] PoE 2 instilling', e) })
}

let cached: { list: Anoint[], lookup: Lookup } | null = null
export const provider: Poe2SearchProvider = {
  id: 'instill',
  order: 65,
  lookup: () => {
    const list = anoints.value
    if (!list) {
      load()
      // Asked again as you type, so a failed load is tried again (a minute on).
      return () => { load(); return [] }
    }
    if (cached?.list !== list) cached = { list, lookup: instillLookup(list) }
    return cached.lookup
  }
}
