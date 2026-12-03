// The drop corpus (WOKEPOET-859): real PoE 1 items, each with the step our
// own filter should put it on at a fresh profile's defaults and fixed
// prices. See testing/fixtures/drops/README.md.
import fs from 'fs'
import path from 'path'
import type { ItemFacts } from '@/web/woke/loot-filter/item-facts'
import { itemFacts } from '@/web/woke/loot-filter/item-facts'
import { BASE_FACTS } from '@/web/woke/loot-filter/base-facts'
import { clusterNodeOf, clusterSizeOfBase } from '@/web/woke/loot-filter/cluster-node-text'
import { CSTEP_NAMES } from '@/web/woke/loot-filter/currency-settings'
import type { PriceItem } from '@/web/woke/market/types'
import type { NinjaClusterLine } from '@/web/woke/loot-filter/cluster-prices'
import { parseClipboard } from '@/parser'
import { facts } from './filter-guard'
import { baseClasses } from './proof-items'
import { FIXTURES, fixture } from './game-data'

export const DROPS_DIR = path.join(FIXTURES, 'drops')
export { CSTEP_NAMES as STEP_NAMES }
export type StepName = typeof CSTEP_NAMES[number]

// One item as the stash or trade API gave it, trimmed to what a filter sees.
export interface SourceItem {
  src: string
  name: string
  typeLine: string
  baseType: string
  // The API's frameType: 0 normal, 1 magic, 2 rare, 3 unique, 4 gem,
  // 5 currency, 6 card, 10 relic (foil unique), 15 viscera.
  frame: number
  stack?: number
  ilvl?: number
  links?: number
  corrupted?: boolean
  unidentified?: boolean
  gemLevel?: number
  quality?: number
  foulborn?: boolean
  influences?: string[]
  fractured?: boolean
  synthesised?: boolean
  sockets?: Array<{ group: number, sColour?: string, attr?: string }>
  enchants?: string[]
  mods?: string[]
  size?: [number, number]
  // The drop tier of unidentified gear (the strictness corpus's campaign gear).
  unidTier?: number
  // What it sold for on trade, for the reader (prices come from the snapshot).
  sold?: { amount: number, currency: string }
}

export interface Drop {
  // A source item, or a Ctrl+C fixture under testing/fixtures/items.
  item?: SourceItem
  text?: string
  // How it lies on the ground, when not as stored (a stack of 1, unidentified).
  stack?: number
  // The step it should land on.
  expect: StepName
  // Why, when that isn't plain from the price (a judgement call, a known gap).
  why?: string
}

export interface FixedPrices {
  league: string
  ts: number
  divine: number
  items: Array<[string, string, string, number, number]>
  clusters: NinjaClusterLine[]
}

export function fixedPrices (): { league: string, divine: number, items: PriceItem[], clusters: NinjaClusterLine[] } {
  const p = JSON.parse(fs.readFileSync(path.join(DROPS_DIR, 'poe1-prices.json'), 'utf8')) as FixedPrices
  return { league: p.league, divine: p.divine, items: p.items.map(([type, name, variant, chaos, gaps]) => ({ type, name, variant, chaos, gaps })), clusters: p.clusters }
}

export function loadDrops (): Drop[] {
  return JSON.parse(fs.readFileSync(path.join(DROPS_DIR, 'poe1-drops.json'), 'utf8')) as Drop[]
}

const GEM_CLASS = (base: string) => / Support$/.test(base) ? 'Support Gems' : 'Skill Gems'

// Transfigured gems: the filter names them by their base gem.
let gems: Map<string, { transfigured?: boolean, normalVariant?: string }> | null = null
function gemInfo (name: string) {
  if (!gems) {
    gems = new Map()
    const lines = fs.readFileSync(path.join(__dirname, '../../public/data/en/items.ndjson'), 'utf8').trim().split('\n')
    for (const l of lines) {
      const i = JSON.parse(l) as { refName: string, namespace: string, gem?: { transfigured?: boolean, normalVariant?: string } }
      if (i.namespace === 'GEM' && i.gem) gems.set(i.refName, i.gem)
    }
  }
  return gems.get(name)
}

// What a filter sees of a source item, lying on the ground of a T16 map.
export function dropFacts (d: Drop, areaLevel = 83): ItemFacts {
  if (d.text) {
    const text = fixture(`items/${d.text}`)
    const res = parseClipboard(text)
    return { ...itemFacts(text, res.isOk() ? res.value : null), areaLevel, ...(d.stack != null ? { stackSize: d.stack } : {}) }
  }
  const i = d.item!
  // A Viscera's tier (Lesser, Greater) is in its name, not its filter base (NeverSink 8.21.2 lists plain names only; the parser reads it so too).
  const base = i.frame === 15 ? i.baseType.replace(/^(Lesser|Greater) /, '') : i.baseType
  const tier = /\(Tier (\d+)\)/.exec(base)
  const isMap = !!tier || /Map$/.test(base)
  const rarity = i.frame === 1 ? 'Magic' : i.frame === 2 ? 'Rare' : i.frame === 3 || i.frame === 10 ? 'Unique' : 'Normal'
  const itemClass = i.frame === 4 ? GEM_CLASS(base) : i.frame === 6 ? 'Divination Cards' : i.frame === 15 ? 'Viscera' : isMap ? 'Maps' : base === 'Gold' ? 'Gold' : baseClasses().get(base)
  const known = BASE_FACTS[base]
  const mods = i.mods ?? []
  const enchants = i.enchants ?? []
  const groups = new Map<number, string>()
  for (const s of i.sockets ?? []) groups.set(s.group, (groups.get(s.group) ?? '') + (s.sColour ?? 'W'))
  const passives = Number(/^Adds (\d+) Passive Skills/.exec(enchants[0] ?? '')?.[1]) || undefined
  return facts({
    name: [i.name, i.typeLine].filter(Boolean).join(' '),
    itemClass,
    baseType: base,
    rarity,
    itemLevel: i.ilvl ?? areaLevel + 1,
    dropLevel: known?.[0],
    width: i.size?.[0] ?? known?.[1],
    height: i.size?.[1] ?? known?.[2],
    quality: i.quality ?? 0,
    stackSize: d.stack ?? i.stack ?? 1,
    mapTier: tier ? Number(tier[1]) : undefined,
    gemLevel: i.gemLevel,
    ...(i.frame === 4 ? { transfigured: gemInfo(base)?.transfigured === true, filterBase: gemInfo(base)?.transfigured ? gemInfo(base)?.normalVariant : undefined, width: 1, height: 1 } : {}),
    socketGroups: groups.size || i.sockets ? [...groups.values()] : i.links && i.links >= 5 ? ['RGBRGB'.slice(0, i.links)] : undefined,
    ...(i.unidTier != null ? { unidentifiedItemTier: i.unidTier } : {}),
    // Gear and jewels drop unidentified; maps, gems and stackables have nothing to hide.
    identified: !(i.unidentified || ((rarity === 'Rare' || rarity === 'Magic' || rarity === 'Unique') && !isMap && i.frame !== 4)),
    corrupted: !!i.corrupted,
    foulborn: !!i.foulborn,
    ...(i.fractured != null ? { fractured: i.fractured } : {}),
    ...(i.synthesised != null ? { synthesised: i.synthesised } : {}),
    // No corpus item is a Fated unique (the stash API would name it).
    fated: false,
    influences: i.influences?.map(x => x[0].toUpperCase() + x.slice(1)) ?? [],
    zanaMemory: isMap && mods.some(m => /Originator's Memories/.test(m)),
    enchantmentPassiveNum: passives,
    anyEnchantment: enchants.length > 0,
    enchantments: enchants,
    enchantPassiveNodes: [...new Set(enchants.map(e => /^Added Small Passive Skills grant: (.*)$/.exec(e)?.[1]).filter((x): x is string => !!x).map(g => clusterNodeOf(g, clusterSizeOfBase(i.baseType)) ?? g))],
    areaLevel
  })
}

export function dropLabel (d: Drop): string {
  if (d.text) return `fixture ${d.text}`
  const i = d.item!
  const n = d.stack ?? i.stack ?? 1
  const what = [i.name, i.typeLine].filter(Boolean).join(' ')
  const extra = [i.ilvl ? `ilvl ${i.ilvl}` : '', i.links ? `${i.links}L` : '', i.gemLevel ? `${i.gemLevel}/${i.quality ?? 0}` : '', i.corrupted ? 'corrupted' : ''].filter(Boolean).join(', ')
  return `${n > 1 ? `${n}x ` : ''}${what}${extra ? ` (${extra})` : ''} [${i.src}]`
}
