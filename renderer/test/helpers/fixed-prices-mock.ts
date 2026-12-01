// The app's prices from the drop corpus's frozen snapshot instead of
// poe.ninja, for tests that run the real filter store: the same lookups
// useFilterPrices makes, without day-1 fill-ins (the snapshot has every
// line), so expected steps never move with a new day-1 table. Use as
// vi.mock('@/web/woke/loot-filter/prices', () => import('../helpers/fixed-prices-mock')).
import fs from 'fs'
import path from 'path'
import { computed, shallowRef } from 'vue'
import * as economy from '@/web/woke/loot-filter/economy'
import type { UniqueRule } from '@/web/woke/loot-filter/economy'
import * as random from '@/web/woke/loot-filter/random-drops'
import { uniquesOnBase } from '@/web/woke/shared/uniques-on-base'
import { fixedPrices } from './drop-corpus'

const tips = (f: string) => JSON.parse(fs.readFileSync(path.join(__dirname, `../../public/data/tips/${f}.json`), 'utf8'))
const p = fixedPrices()
const drops = tips('drops')
const tiers = tips('unique-drop-tiers')
const onBase = random.randomDropsOnBase(drops)
const boss = random.bossDrop(drops)

export const useFilterPrices = (rule: () => UniqueRule, notAvg: () => string[] = () => [], bossIn: () => string[] = () => []) => ({
  lookup: computed(() => economy.priceLookup(p.items, onBase, rule())),
  lootLookup: computed(() => economy.dropLookup(p.items, onBase, tiers, new Set(notAvg()), uniquesOnBase, boss, new Set(bossIn()))),
  safety: computed(() => economy.safetyLookup(p.items, onBase)),
  pricedTypes: computed(() => new Set(p.items.map(i => i.type))),
  breakdown: computed(() => economy.priceBreakdown(p.items, uniquesOnBase)),
  items: computed(() => p.items),
  currentLeague: shallowRef(p.league),
  // Fresh, as a new install's are: the store's "prices too old" never kicks in.
  updatedAt: shallowRef(Date.now()),
  league: shallowRef(p.league),
  divine: shallowRef(p.divine),
  wantPrices () {}
})
