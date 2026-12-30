// The prices goldens are taken with. Both sides read them from the same files.
import fs from 'fs'
import path from 'path'
import { loadOwnTables, ownTables } from '@/web/woke/loot-filter/own-lists'
import { cardFacts } from '@/web/woke/loot-filter/card-facts'
import { cardCategoryOf } from '@/web/woke/loot-filter/card-classes'
import { ownTables2 } from '@/web/woke/loot-filter/own-lists2'
import * as ownRules from '@/web/woke/loot-filter/own-rules'
import * as economy from '@/web/woke/loot-filter/economy'
import * as drops from '@/web/woke/loot-filter/random-drops'
import * as Data from '@/assets/data'
import { gemLinesOf } from '@/web/woke/loot-filter/gem-classes'
import { readClusterLines } from '@/web/woke/loot-filter/cluster-prices'
import { lookups2 } from '@/web/woke/loot-filter/prices2'
import { withDay1 } from '@/web/woke/loot-filter/day1-prices'
import { uniquesOnBase } from '@/web/woke/shared/uniques-on-base'
import { RENDERER, readJson, type Game } from './setup'

export type PriceSet = 'none' | 'day1' | 'live'
const corpus = JSON.parse(fs.readFileSync(path.resolve(RENDERER, '../testing/fixtures/drops/poe1-prices.json'), 'utf8'))

// As loadCardFacts does; the tooltip module it reads through needs a window, and
// without one it leaves the store with no card facts at all.
export function loadCards () {
  cardFacts.value = new Map(Object.entries<any>(readJson('public/data/tips/items.json')).filter(([, t]) => t?.n && t.d).map(([n, t]) => [n, { stack: t.n, cat: cardCategoryOf(t.d.split('\n')) }]))
}

export async function loadLists (game: Game) {
  if (game === 'poe1') {
    await loadOwnTables()
    loadCards()
    return { own: ownTables.value!, cards: cardFacts.value }
  }
  const day1 = readJson('public/data/poe2/day1-prices.json')
  const gems = readJson('public/data/poe2/item-text.json').gems
  return { own: ownTables2([...Data.ITEMS_ITERATOR('"namespace":"')] as any, day1.items, ownRules, day1.divineChaos, n => gems[n])!, cards: null }
}

// `shake`: what each price is multiplied by, over and over, in the list's order.
export function items1 (set: PriceSet, shake: number[] = [1]): any[] {
  const live = corpus.items.map(([type, name, variant, chaos, gaps]: any, i: number) => ({ type, name, variant, chaos: chaos * shake[i % shake.length], gaps }))
  if (set === 'live') return live
  // A league's first hours: a few live prices, last league's for the rest.
  if (set === 'day1') return withDay1(live.filter((x: any, i: number) => x.type === 'Currency' && i % 3 === 0), readJson('src/web/woke/loot-filter/day1-prices.json'))
  return []
}
export const clusters1 = (set: PriceSet) => set === 'live' ? readClusterLines(corpus.clusters) : null

export function lookups (game: Game, set: PriceSet, own: any, notAvg: string[], bossIn: string[], shake: number[] = [1]) {
  if (game === 'poe1') {
    if (set === 'none') return { lookup: null, loot: null, gems: null, clusters: null }
    const items = items1(set, shake)
    const d = readJson('public/data/tips/drops.json')
    const onBase = drops.randomDropsOnBase(d)
    return {
      lookup: economy.priceLookup(items, onBase, 'max' as any),
      loot: economy.dropLookup(items, onBase, readJson('public/data/tips/unique-drop-tiers.json'), new Set(notAvg), uniquesOnBase, drops.bossDrop(d), new Set(bossIn)),
      gems: gemLinesOf(items.filter(i => !i.day1)),
      clusters: clusters1(set)
    }
  }
  if (set === 'none') return { lookup: null, loot: null, gems: null, clusters: null }
  const day1 = readJson('public/data/poe2/day1-prices.json')
  const uniques = readJson('public/data/poe2/uniques.json').uniques
  const div = new Map(day1.items.filter((r: any) => !r[2]).map((r: any, i: number) => [r[1], r[3] * shake[i % shake.length]]))
  const chaos = (n: string) => div.has(n) ? div.get(n) as number * day1.divineChaos : null
  const l = lookups2({ exalt: 1, item: chaos, unique: chaos, uniquesOn: b => own.bases().get(b) ?? [], known: n => n in uniques, restricted: n => Boolean(uniques[n]?.restricted), notAvg: new Set(notAvg), bossIn: new Set(bossIn) })
  return { lookup: l.lookup, loot: l.loot, gems: null, clusters: null }
}
