// Instilling in PoE 2's Ctrl+Space: which amulet notables three Distilled
// Emotions give, cheapest first, priced from poe.ninja, as PoE 1's ring
// anoints (lookups/rings.ts) list Blight oils. A notable's own card (tree.ts)
// already shows its three emotions; this is the list across notables.
//
//   "instill", "anoint": the cheapest anoints, and every emotion's price.
//   "anoint life", "instill fire": the notables that do it, cheapest first.
import { shallowRef } from 'vue'
import { loadPoe2PassiveTreeFile } from '@/assets/data/poe2/passive-tree'
import { poe2Passives } from '../lookups/tree'
import type { Passive } from '../lookups/tree'
import { modQueryWords, normText, startsWords, wordsOf } from '../mod-words'
import type { Lookup, LookupCard, LookupContext, LookupTableRow } from '../lookups/types'
import type { Poe2SearchProvider } from './registry'

export interface Anoint {
  name: string
  stats: string[]
  // The three emotions, as the game names them.
  emotions: string[]
  anointOnly?: true
}

// Every notable an amulet can be instilled with, once each.
export function readAnoints (passives: readonly Passive[]): Anoint[] {
  const out = new Map<string, Anoint>()
  for (const p of passives) {
    // Two notables can share a name ("Puppet Master chance"): by name and recipe.
    const key = `${p.name}|${p.oils?.join('|')}`
    if (p.kind !== 'Notable' || !p.oils || p.oils.length !== 3 || out.has(key)) continue
    out.set(key, { name: p.name, stats: p.stats, emotions: [...p.oils], ...(p.anointOnly ? { anointOnly: true } : {}) })
  }
  return [...out.values()]
}

// "Concentrated Liquid Isolation" -> "Isolation (Concentrated)".
export function shortEmotion (name: string): string {
  const m = /^(Ancient )?(?:(Diluted|Concentrated|Potent) )?Liquid (\w+)$/.exec(name)
  if (!m) return name
  const grade = [m[1]?.trim(), m[2]].filter(Boolean).join(' ')
  return grade ? `${m[3]} (${grade})` : m[3]
}

export function anointCost (a: Anoint, price: (name: string) => number | null): number | null {
  let total = 0
  for (const e of a.emotions) {
    const c = price(e)
    if (c == null) return null
    total += c
  }
  return total
}

const ASK = /^(?:instil(?:l|ls|led|ling)?|anoints?|anointed|anointing|emotions?|distilled)$/
// Most rows a card lists.
export const ANOINT_LIMIT = 20
export const ANOINT_GROUP = 'Instilling'

function table (list: ReadonlyArray<{ a: Anoint, cost: number | null, line?: string }>) {
  return {
    head: ['Notable', 'Emotions', 'Cost'],
    priceAt: 2,
    rows: list.map(({ a, cost, line }): LookupTableRow => ({
      cells: [{ text: a.name, sub: line ?? a.stats[0] }, a.emotions.map(shortEmotion).join(', ')],
      chaos: cost
    }))
  }
}

const byCost = (a: { cost: number | null, a: Anoint }, b: { cost: number | null, a: Anoint }) =>
  (a.cost ?? Infinity) - (b.cost ?? Infinity) || a.a.name.localeCompare(b.a.name)

function overview (anoints: readonly Anoint[], ctx: LookupContext): LookupCard {
  const priced = anoints.map(a => ({ a, cost: anointCost(a, ctx.price) })).sort(byCost)
  const emotions = [...new Set(anoints.flatMap(a => a.emotions))]
    .sort((x, y) => (ctx.price(x) ?? Infinity) - (ctx.price(y) ?? Infinity) || x.localeCompare(y))
  const anyPrice = priced.some(p => p.cost != null)
  return {
    id: 'poe2:instill',
    group: ANOINT_GROUP,
    name: 'Instilling: cheapest anoints',
    sub: `${anoints.length} notables · three Distilled Emotions each`,
    icon: 'fas fa-droplet',
    sections: [
      { text: ['Add a word for what you want ("anoint life", "instill fire") to list the notables that do it.', ...anyPrice ? [] : ['poe.ninja has no emotion prices for this league yet.']] },
      { label: 'Cheapest', table: table(priced.slice(0, ANOINT_LIMIT)) },
      { label: 'Distilled Emotions', rows: emotions.map(e => ({ label: e, item: { name: e }, chaos: ctx.price(e), bulk: true })) }
    ],
    actions: [{ label: 'Find emotions in stash', stash: 'Liquid' }]
  }
}

function matches (anoints: readonly Anoint[], parts: string[], ctx: LookupContext): LookupCard | null {
  const hits: Array<{ a: Anoint, cost: number | null, line?: string }> = []
  for (const a of anoints) {
    const nameHit = startsWords(wordsOf(normText(a.name)), parts)
    const line = nameHit ? undefined : a.stats.find(s => startsWords(wordsOf(normText(s)), parts))
    if (nameHit || line) hits.push({ a, cost: anointCost(a, ctx.price), line })
  }
  if (!hits.length) return null
  hits.sort(byCost)
  const words = parts.join(' ')
  return {
    id: `poe2:instill:${words}`,
    group: ANOINT_GROUP,
    name: `Anoints: ${words}`,
    sub: `${hits.length} ${hits.length === 1 ? 'notable' : 'notables'} · cheapest first`,
    icon: 'fas fa-droplet',
    sections: [
      { table: table(hits.slice(0, ANOINT_LIMIT)) },
      ...hits.length > ANOINT_LIMIT ? [{ text: [`And ${hits.length - ANOINT_LIMIT} more: add a word to narrow.`] }] : []
    ],
    actions: [{ label: 'Find emotions in stash', stash: 'Liquid' }]
  }
}

export function instillLookup (anoints: readonly Anoint[]): Lookup {
  return (query, ctx) => {
    const words = query.trim().toLowerCase().split(/\s+/).filter(Boolean)
    // Only when asked: "life" alone is everyone's.
    if (!words.length || !ASK.test(words[0]) || words[0].length < 5) return []
    const rest = words.slice(1).filter(w => !ASK.test(w) && w !== 'amulet' && w !== 'amulets')
    if (!rest.length) return [overview(anoints, ctx)]
    // "es" is how players write it.
    const parts = modQueryWords(rest.map(w => w === 'es' ? 'energy shield' : w).join(' '))
    if (!parts.length) return []
    const card = matches(anoints, parts, ctx)
    return card ? [card] : []
  }
}

const anoints = shallowRef<Anoint[] | null>(null)
let askedAt = 0
function load () {
  if (anoints.value || Date.now() - askedAt < 60_000) return
  askedAt = Date.now()
  loadPoe2PassiveTreeFile()
    .then(file => { anoints.value = readAnoints(poe2Passives(file)) })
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
