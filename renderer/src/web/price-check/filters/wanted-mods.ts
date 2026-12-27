// woke: which mods a rare's price check ticks from the start. Tier alone ticked T1
// accuracy or stun recovery over a T3 life roll, so each kind of gear has a list
// (public/data/wanted-mods.json, tuned on a pick page): wanted mods go first, never
// mods are never ticked, and the rest are ranked by how rare they spawn. The price
// check's right-click Always / Never tick (price-insight/tick-prefs.ts) beats the
// list, and the setting can turn auto-ticking on rares off.
import { ItemCategory, ParsedItem } from '@/parser'
import { isPoe2Data } from '@/assets/data'
import { AppConfig } from '@/web/Config'
import type { PriceCheckWidget } from '@/web/overlay/widgets'
import { tickKey } from '@/web/woke/price-insight/tick-prefs'
import { dataFileUrl, onSharedDataChange } from '@/web/woke/app/live-data'
import { FilterTag, type StatFilter } from './interfaces'
import { useRarePicker } from './tick-settings'

export interface WantedModList {
  wanted: string[]
  never: string[]
  // Spawn weight share in %, by stat text.
  share: Record<string, number>
}
export type WantedModTable = Record<'poe1' | 'poe2', Record<string, WantedModList>>

// This module and its data file load just after startup (tick-prefs.ts),
// out of startup JS, which has a strict budget;
// until it arrives a rare ticks by tier alone, as before.
let table: WantedModTable | null = null
let loading: Promise<void> | undefined
onSharedDataChange(() => { loading = undefined; loadWantedMods().catch(() => {}) })

export function setWantedMods (t: WantedModTable | null) { table = t }

export function loadWantedMods (): Promise<void> {
  loading ??= Promise.resolve()
    .then(() => fetch(dataFileUrl('wanted-mods.json')))
    .then(r => {
      if (!r.ok) throw new Error(`wanted-mods.json: HTTP ${r.status}`)
      return r.json() as Promise<WantedModTable>
    })
    .then(t => { table = t })
    .catch(() => { loading = undefined })
  return loading
}

const ATTACK_WEAPONS = [
  ItemCategory.Claw, ItemCategory.Dagger, ItemCategory.OneHandedAxe, ItemCategory.OneHandedMace,
  ItemCategory.OneHandedSword, ItemCategory.TwoHandedAxe, ItemCategory.TwoHandedMace,
  ItemCategory.TwoHandedSword, ItemCategory.Warstaff, ItemCategory.Bow, ItemCategory.Spear,
  ItemCategory.Flail, ItemCategory.Talisman, ItemCategory.Crossbow, ItemCategory.Trap
]
const CASTER_WEAPONS = [ItemCategory.Wand, ItemCategory.Sceptre, ItemCategory.RuneDagger, ItemCategory.Staff]

const GROUP = new Map<ItemCategory, string>([
  [ItemCategory.Helmet, 'Helmet'],
  [ItemCategory.BodyArmour, 'Body Armour'],
  [ItemCategory.Gloves, 'Gloves'],
  [ItemCategory.Boots, 'Boots'],
  [ItemCategory.Shield, 'Shield'],
  [ItemCategory.Buckler, 'Shield'],
  [ItemCategory.Focus, 'Focus'],
  [ItemCategory.Belt, 'Belt'],
  [ItemCategory.Amulet, 'Amulet'],
  [ItemCategory.Ring, 'Ring'],
  [ItemCategory.Quiver, 'Quiver'],
  ...ATTACK_WEAPONS.map(c => [c, 'Attack weapon'] as const),
  ...CASTER_WEAPONS.map(c => [c, 'Caster weapon'] as const)
])

/** The list for this item's kind of gear in its game; none for jewels, flasks and the like. */
export function wantedListFor (item: ParsedItem): WantedModList | undefined {
  const group = item.category && GROUP.get(item.category)
  return group && table ? table[isPoe2Data() ? 'poe2' : 'poe1']?.[group] : undefined
}

// "+#" anywhere reads as "#": the list and the stat data don't always agree on the sign.
const norm = (s: string) => s.replace(/\+#/g, '#').trim()

type Source = StatFilter['sources'][number]

/** A source's stat as the list names it: its ref, or any of its wordings
 *  ("#% reduced Attribute Requirements" is a wording of "increased"). */
export function sourceTexts (source: Source): string[] {
  const stat = source.stat.stat
  return [stat.ref, ...(stat.matchers ?? []).map(m => m.string)].map(norm)
}

export function onList (list: string[], source: Source): boolean {
  const texts = sourceTexts(source)
  return list.some(x => texts.includes(norm(x)))
}

/** Lowest spawn share of a source's stat; Infinity when not in the pool. */
export function shareOf (list: WantedModList, source: Source): number {
  const texts = sourceTexts(source)
  return Math.min(Infinity, ...Object.entries(list.share).filter(([k]) => texts.includes(norm(k))).map(([, v]) => v))
}

// A wanted mod ticks down to this tier; any other mod only at tier 1 or 2.
export const WANTED_MAX_TIER = 3

const bestTier = (f: StatFilter, ok: (s: Source) => boolean) =>
  Math.min(9, ...f.sources.filter(ok).map(s => s.modifier.info.tier ?? 9))
const byGoodness = (a: StatFilter, b: StatFilter) => (b.roll?.goodness ?? 1) - (a.roll?.goodness ?? 1)

const MAX_TICKED = 4
// A PoE 2 belt with more than one charm slot sells on it.
const CHARM_SLOTS = 'Has # Charm Slot'

function settings () {
  const w = AppConfig<PriceCheckWidget>('price-check')
  return { off: w?.wokeRareAutoTick === 'off', prefs: w?.wokeTickPrefs ?? {} }
}

useRarePicker({
  isNever: (item, source) => {
    const list = wantedListFor(item)
    return list != null && onList(list.never, source)
  },
  tick (filters, groups, item, isTop) {
    const { off, prefs } = settings()
    // Settings › Price check › "Mods ticked on rares": None.
    if (off) {
      for (const f of filters) f.disabled = true
      for (const g of groups) {
        g.meta.disabled = true
        for (const f of g.stats) f.disabled = true
      }
      return true
    }
    const list = wantedListFor(item)
    if (!list) return false

    // Rows the right-click menu's Always / Never tick decides (tick-prefs.ts,
    // applied later) take no slot from the list, or one each.
    const pref = (f: StatFilter) => prefs[tickKey(f)]
    // A ticked Total DPS counts the chaos damage already.
    const total = filters.some(f => !f.disabled && f.tradeId[0] === 'item.total_dps')
    const open = filters.filter(f => !f.hidden && pref(f) == null)
    const pickable = open.filter(f => f.tag !== FilterTag.Property && !(total && f.statRef === 'Adds # to # Chaos Damage'))
    const always = filters.filter(f => !f.hidden && f.tag !== FilterTag.Property && pref(f) === 'on').length

    // A total made only of mods its gear never sells on: a weapon's resistances.
    for (const f of open) {
      if (f.tag === FilterTag.Pseudo && f.sources.length && f.sources.every(s => onList(list.never, s))) f.disabled = true
    }

    // Wanted mods first, best tier first; then other tier 1-2 mods, rarest
    // spawn first (a rare mod is less often filler). isTop leaves never mods out.
    const isWanted = (f: StatFilter) => (s: Source) => onList(list.wanted, s) && isTop(f, s, WANTED_MAX_TIER)
    const wanted = pickable
      .filter(f => f.sources.some(isWanted(f)))
      .sort((a, b) => (bestTier(a, isWanted(a)) - bestTier(b, isWanted(b))) || byGoodness(a, b))
    const top = (f: StatFilter) => (s: Source) => isTop(f, s, 2)
    const share = (f: StatFilter) => Math.min(Infinity, ...f.sources.filter(top(f)).map(s => shareOf(list, s)))
    const rest = pickable
      .filter(f => !wanted.includes(f) && f.sources.some(top(f)))
      .sort((a, b) => (share(a) - share(b)) || (bestTier(a, top(a)) - bestTier(b, top(b))) || byGoodness(a, b))
    const picks = [...wanted, ...rest]
    const charms = open.find(f => f.tag === FilterTag.Implicit && f.statRef === CHARM_SLOTS && (f.roll?.value ?? 0) > 1)
    if (charms && item.category === ItemCategory.Belt && isPoe2Data()) picks.unshift(charms)
    const ticked = picks.slice(0, Math.max(MAX_TICKED - always, 0))
    ticked.forEach(f => { f.disabled = false })

    // Default totals give way to picked mods. Properties like DPS don't count.
    const on = open.filter(f => !f.disabled && f.tag !== FilterTag.Property)
    const extra = on.filter(f => f.tag === FilterTag.Pseudo && !ticked.includes(f))
    extra.slice(0, Math.max(on.length + always - MAX_TICKED, 0)).forEach(f => { f.disabled = true })
    return true
  }
})
