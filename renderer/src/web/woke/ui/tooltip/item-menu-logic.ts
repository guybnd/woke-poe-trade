// What the right-click item menu does with an item, apart from the overlay:
// what the price check reads and what the trade site searches.
import { ITEM_BY_REF, isPoe2Data } from '@/assets/data'
import { StatBetter } from '@/assets/data/interfaces'
import type { BaseType } from '@/assets/data/interfaces'
import { createVirtualItem, ItemRarity } from '@/parser/ParsedItem'
import type { ParsedItem } from '@/parser/ParsedItem'
import { ItemCategory } from '@/parser/meta'
import { parseClipboard } from '@/parser/Parser'
import { unlink } from './tip-content'
import type { TipKind, TipUnique } from './tip-content'
import type { Poe2UniqueInfo } from '@/assets/data/poe2/wiki'
import { VARIABLE_ITEMS, uniqueBaseOf } from '../../shared/unid-prices'
import { dataUniqueName, isFoulborn } from '../../shared/item-identity'

// `hint`: what the screen knows of the item. A name that is both a unique and
// a gem (PoE 2's Briarpatch) is the gem only when a gem row type says so and
// no unique rarity does; else the unique, whatever order the data has.
export function kindOfName (name: string, hint?: { rarity?: string, type?: string }): TipKind {
  const unique = isFoulborn(name) || !!ITEM_BY_REF('UNIQUE', name)?.length
  const gem = !!ITEM_BY_REF('GEM', name)?.length
  if (unique && gem) return hint?.rarity !== 'unique' && hint?.type != null && /Gem/.test(hint.type) && !/^Unique/.test(hint.type) ? 'gem' : 'unique'
  if (unique) return 'unique'
  if (gem) return 'gem'
  if (ITEM_BY_REF('DIVINATION_CARD', name)?.length) return 'card'
  return 'item'
}

export interface ItemMenuRef {
  // As the game names it: a unique's name, a gem, a card, a currency or a base.
  name: string
  // poe.ninja row type, when the screen has it.
  type?: string
  variant?: string
  // A rare or magic item's base, for the trade search and the wiki.
  base?: string
  // The item's full game text (a build's gear, a trade listing): the price
  // check reads it, and Copy item text copies it.
  text?: string
  rarity?: 'normal' | 'magic' | 'rare' | 'unique'
  // No price in the header (it isn't one item's price, or isn't the point).
  noPrice?: boolean
}

export const NS: Record<TipKind, BaseType['namespace']> = { unique: 'UNIQUE', gem: 'GEM', card: 'DIVINATION_CARD', item: 'ITEM' }

export function kindOf (ref: ItemMenuRef): TipKind {
  if (ref.rarity === 'unique') return 'unique'
  if (ref.rarity) return 'item'
  if (ref.type) {
    if (/^Unique/.test(ref.type)) return 'unique'
    if (/Gem/.test(ref.type)) return 'gem'
    if (ref.type === 'DivinationCard') return 'card'
    return 'item'
  }
  return kindOfName(ref.name)
}

// An item named with its data namespace (PoE 2's Ctrl+Space cards): its kind
// comes from that, not from the name, which a gem and a unique can share
// (PoE 2's Briarpatch).
export function refForNamespace (name: string, namespace: string): ItemMenuRef {
  if (namespace === 'UNIQUE') return { name, rarity: 'unique' }
  if (namespace === 'GEM') return { name, type: 'SkillGem' }
  return { name, rarity: 'normal' }
}

// poe.ninja's Foulborn uniques share their unique's data.
export const plainName = dataUniqueName

export function infoOf (ref: ItemMenuRef, kind: TipKind): BaseType | undefined {
  if (ref.base) return ITEM_BY_REF('ITEM', ref.base)?.[0]
  if (ref.type === 'Beast') return ITEM_BY_REF('CAPTURED_BEAST', ref.name)?.[0]
  return ITEM_BY_REF(NS[kind], plainName(ref.name))?.[0]
}

const NAME_CLASS: Record<string, string> = {
  unique: 'w-rarity-unique',
  gem: 'w-rarity-gem',
  card: 'w-rarity-divination',
  rare: 'w-rarity-rare',
  magic: 'w-rarity-magic',
  normal: 'w-rarity-normal'
}

export function nameClass (ref: ItemMenuRef, kind: TipKind, info: BaseType | undefined): string {
  if (ref.rarity) return NAME_CLASS[ref.rarity]
  if (kind !== 'item') return NAME_CLASS[kind]
  return info?.tradeTag ? 'w-rarity-currency' : 'w-rarity-normal'
}

// ---- what the price check reads ----

// Game text for a stackable item, as Ctrl+C in game gives it (the parser only
// needs the class line, the rarity and the name).
export function stackText (name: string, rarity: 'Currency' | 'Divination Card', itemClass: string): string {
  return `Item Class: ${itemClass}\nRarity: ${rarity}\n${name}\n--------\nStack Size: 1/1\n`
}

// Whether game text is one stackText made, not a real copy: its Item Class is
// then a guess ("Stackable Currency" for a fragment that trades in bulk).
const STACK_TEXT = /^Item Class: [^\n]+\nRarity: (?:Currency|Divination Card)\n[^\n]+\n--------\nStack Size: 1\/1\n$/
export function isStackText (text: string): boolean {
  return STACK_TEXT.test(text)
}

export type PriceCheckInput = { clipboard: string, item?: ParsedItem }

// Uniques that only ever drop corrupted (checked on the trade site): priced
// without game text, they search corrupted copies, or the search finds none.
const ALWAYS_CORRUPTED = new Set(['Cortex', 'Replica Cortex'])

// A unique as the price check gets it from game text: with its base and the
// base's category. Without the base the trade search sends the unique's name
// as the base type, and the trade site answers "Unknown item base type".
//
// With the tooltip data's mods (`mods`, English only), the unique also gets
// them as stat rows, at the bottom of each roll range: the price check can
// then filter by them though no rolls were copied. Every row starts unticked
// (`rollsFromData`), as a low roll could look like a best one.
//
// `identified`: a rolled unique as an identified copy (its Unidentified chip
// unticked, rolled-unique-swap.ts): its fixed mods as rows, the rolled ones
// for its picker or Add a mod.
export function virtualUnique (info: BaseType, mods?: UniqueModLines | null, identified = false): ParsedItem {
  const item = virtualUniqueItem(info, mods, identified)
  if (ALWAYS_CORRUPTED.has(info.refName)) item.isCorrupted = true
  if (identified && VARIABLE_ITEMS.has(info.refName)) item.unidUnticked = true
  return item
}

function virtualUniqueItem (info: BaseType, mods: UniqueModLines | null | undefined, identified: boolean): ParsedItem {
  const uniqueBase = info.unique ? ITEM_BY_REF('ITEM', info.unique.base)?.[0] : undefined
  // A rolled unique (Watcher's Eye, Forbidden Flame, Mageblood...) is priced as
  // it drops: unidentified, with no mods. Unticking the price check's
  // Unidentified chip swaps in the identified one (rolled-unique-swap.ts).
  if (VARIABLE_ITEMS.has(info.refName) && !identified) {
    return createVirtualItem({ rarity: ItemRarity.Unique, info, uniqueBase, category: uniqueBase?.craftable?.category, isUnidentified: true })
  }
  // The data has one base's mods for a unique on several (Grand Spectrum).
  if (mods && uniqueBase && mods.base === uniqueBase.refName) {
    const item = parseUniqueMods(info, uniqueBase, mods)
    if (item) return item
  }
  return createVirtualItem({ rarity: ItemRarity.Unique, info, uniqueBase, category: uniqueBase?.craftable?.category })
}

function parseUniqueMods (info: BaseType, uniqueBase: BaseType, mods: UniqueModLines): ParsedItem | null {
  const read = (lines: UniqueModLines) => {
    const parsed = parseClipboard(uniqueItemText(info.refName, uniqueBase.refName, uniqueBase.craftable?.category, lines))
    return (parsed.isOk() && parsed.value.info.refName === info.refName) ? parsed.value : null
  }
  const lines = {
    ...mods,
    implicits: mods.implicits.filter(plainRange),
    explicits: mods.explicits.filter(plainRange)
  }
  // One mod per line, in order, as the text was written.
  const readsWhole = (r: ParsedItem | null, l: UniqueModLines): r is ParsedItem =>
    r != null && r.newMods.length === l.implicits.length + l.explicits.length
  let first = read(lines)
  if (!readsWhole(first, lines)) {
    // A line the parser can't read (the data's wording, a hidden or random
    // line) stays out; the others still become rows.
    const alone = (implicit: boolean) => (line: string) => {
      const one = { ...lines, implicits: implicit ? [line] : [], explicits: implicit ? [] : [line] }
      return readsWhole(read(one), one)
    }
    const readable = { ...lines, implicits: lines.implicits.filter(alone(true)), explicits: lines.explicits.filter(alone(false)) }
    if (!readable.implicits.length && !readable.explicits.length) return null
    first = read(readable)
    if (!readsWhole(first, readable)) return null
    Object.assign(lines, readable)
  }
  // A stat on more than one line is a choice the data lists in full (1 or 2
  // abyssal sockets, increased or reduced): the item has one of them, so the
  // sum would be wrong. A stat that isn't a roll (a jewel's seed) has no
  // meaningful lowest value. Both stay out.
  // Counted per section: an implicit and an explicit of one stat (Headhunter's
  // life) are both on the item.
  const keyOf = (i: number, ref: string) => `${i < lines.implicits.length ? 'i' : 'e'}:${ref}`
  const lineCount = new Map<string, number>()
  first.newMods.forEach((mod, i) => {
    for (const ref of new Set(mod.stats.map(s => s.stat.ref))) lineCount.set(keyOf(i, ref), (lineCount.get(keyOf(i, ref)) ?? 0) + 1)
  })
  const keep = first.newMods.map((mod, i) => mod.stats.every(s =>
    lineCount.get(keyOf(i, s.stat.ref)) === 1 && s.stat.better !== StatBetter.NotComparable))
  const kept = keep.every(Boolean)
    ? first
    : read({
        ...lines,
        implicits: lines.implicits.filter((_, i) => keep[i]),
        explicits: lines.explicits.filter((_, i) => keep[lines.implicits.length + i])
      })
  if (!kept) return null
  // A line the parser can't read stays out: on a real copy it would be the
  // game's wording, here it is only the data's.
  return { ...kept, unknownModifiers: [], rollsFromData: true }
}

// A negative range ("-(30-20)%", "+(-13-13)%") has no lowest roll the parser
// reads the same way, so the line stays out.
function plainRange (line: string) {
  return !/-\(|\(-/.test(line)
}

// `base`: the base whose mods these are.
export interface UniqueModLines { base: string, implicits: string[], explicits: string[] }
const MOST_IMPLICITS = 4
const MOST_EXPLICITS = 12

// A unique's mods from the tooltip data. Without a known variant, only the
// mods every variant has, so none is claimed that the item may not have.
export function uniqueModLines (tip: TipUnique | undefined, variant?: string): UniqueModLines | null {
  if (!tip?.v.length) return null
  const rows = (variant && tip.v.find(r => r.n === variant)) ? [tip.v.find(r => r.n === variant)!] : tip.v
  const common = (pick: (r: TipUnique['v'][number]) => string[] | undefined) =>
    (pick(rows[0]) ?? []).filter(line => rows.every(r => pick(r)?.includes(line)))
  // Past these the data lists a pool to pick from (jewels, Watcher's Eye), not
  // what one item has (as tip-content.ts's tooltip cut).
  const implicits = common(r => r.i).length > MOST_IMPLICITS ? [] : common(r => r.i)
  const explicits = common(r => r.e).length > MOST_EXPLICITS ? [] : common(r => r.e)
  return implicits.length || explicits.length ? { base: tip.b, implicits, explicits } : null
}

// A PoE 2 unique's mods from data/poe2/uniques.json, for the item data's base
// `base` (Grand Spectrum's Ruby, Emerald and Sapphire each have their own).
// A random line ("<Random Mage's Legacy modifier>") and a hidden one are not
// on the item's copy: they stay out.
export function poe2UniqueModLines (u: Poe2UniqueInfo | undefined, base: string | undefined): UniqueModLines | null {
  if (!u) return null
  const versions = [u, ...(u.variants ?? [])]
  // The wiki can name a base the item data has since renamed: one version only.
  const onBase = versions.length === 1 && base ? [{ ...u, base }] : versions.filter(v => v.base === base)
  if (!onBase.length || !base) return null
  // Versions on one base (Guiding Palm's Cold, Fire and Lightning): only the
  // lines every one has, so none is claimed that the item may not have.
  const keep = (pick: (v: typeof onBase[number]) => string[] | undefined) =>
    (pick(onBase[0]) ?? []).filter(l => !/[<>]|\(Hidden\)/.test(l) && onBase.every(v => pick(v)?.includes(l)))
  const implicits = keep(v => v.implicit)
  const explicits = keep(v => v.explicit)
  return implicits.length || explicits.length ? { base, implicits, explicits } : null
}

// A range "(75-100)" as the game's advanced copy writes a roll: "75(75-100)".
function lowestRoll (line: string) {
  return line.replace(/\((-?\d+(?:\.\d+)?)-(-?\d+(?:\.\d+)?)\)/g, (range, low: string) => `${low}${range}`)
}

// Game text as Ctrl+Alt+C gives it, which the item parser reads.
export function uniqueItemText (name: string, base: string, category: string | undefined, mods: UniqueModLines): string {
  const section = (header: string, lines: string[]) =>
    lines.length ? ['--------', ...lines.flatMap(l => [header, ...unlink(lowestRoll(l)).split('\n')])] : []
  return [
    `Item Class: ${category ?? 'Unique'}`,
    'Rarity: Unique',
    name,
    base,
    ...section('{ Implicit Modifier }', mods.implicits),
    ...section('{ Unique Modifier }', mods.explicits)
  ].join('\n')
}

// `english`: the game text below is English, which the parser reads only with
// the English item data.
export function priceCheckInput (ref: ItemMenuRef, kind: TipKind, info: BaseType | undefined, english = true, mods?: UniqueModLines | null): PriceCheckInput | null {
  if (ref.text) return { clipboard: ref.text }
  if (!info) return null
  // The item data has no Foulborn uniques: it would price the plain one.
  if (isFoulborn(ref.name)) return null
  if (kind === 'unique') {
    const item = virtualUnique(info, english ? mods : null)
    return { clipboard: item.rawText, item }
  }
  // A captured beast: searched by its name, as the game's copy of one is.
  if (info.namespace === 'CAPTURED_BEAST') {
    const item = createVirtualItem({ category: ItemCategory.CapturedBeast, info })
    return { clipboard: item.rawText, item }
  }
  // An invitation (Incandescent: the Searing Exarch's) has no bulk tag: the
  // price check searches it as the game's copy of one, a normal map item.
  if (info.craftable?.category === ItemCategory.Invitation) {
    const item = createVirtualItem({ category: ItemCategory.Invitation, rarity: ItemRarity.Normal, info })
    return { clipboard: item.rawText, item }
  }
  if (kind === 'gem') {
    // Vaal gems are always corrupted; searching uncorrupted ones finds none.
    const item = createVirtualItem({ category: ItemCategory.Gem, info, gemLevel: 1, isCorrupted: !!info.gem?.vaal })
    return { clipboard: item.rawText, item }
  }
  // A base (gear, flasks, jewels, heist gear, idols): priced as a white copy.
  // Not a rare or magic item named with its base: a white copy isn't its price.
  const base = !ref.base && (!ref.rarity || ref.rarity === 'normal') ? basePriceItem(info) : null
  if (base) return { clipboard: base.rawText, item: base }
  if (!english) return null
  if (kind === 'card') return { clipboard: stackText(info.refName, 'Divination Card', 'Divination Cards') }
  // Currency, scarabs, essences, fragments, tattoos: what trades in bulk.
  // Facetor's Lens trades one by one (no bulk tag): searched by name.
  if (info.tradeTag || info.refName === "Facetor's Lens") return { clipboard: stackText(info.refName, 'Currency', 'Stackable Currency') }
  // A PoE 1 Wombgift of a known level: as the game's copy of that one.
  if (ref.variant && !isPoe2Data() && info.refName.endsWith(' Wombgift')) {
    return { clipboard: `Item Class: Wombgifts\nRarity: Currency\n${info.refName}\n--------\nItem Level: ${ref.variant}\n` }
  }
  // The rest with no category (ducats, coins, resonators, corpses, vials,
  // reliquary keys, wombgifts): searched by name, as the game's copy of one is.
  if (!info.craftable && info.namespace === 'ITEM' && !NOT_BY_NAME.has(info.refName)) {
    return { clipboard: stackText(info.refName, 'Currency', 'Stackable Currency') }
  }
  return null
}

// Priced by what the copy says, which a name can't stand for: a Scrying Orb's
// map, a warrant's mercenary, a Viscera's slot, an Ultimatum's or a bottle's reward.
const NOT_BY_NAME = new Set(['Scrying Orb', 'Mercenary Warrant', 'Viscera', 'Inscribed Ultimatum', 'Message in a Bottle'])

// Bases priced as a white copy, by base type, as a real copy of one is: at
// item level 86 (cluster jewels: the 84+ bracket), its chip ticked; one click
// drops it.
const BASE_ILVL = 86
// Not priceable as a base: a chart and a blighted map need their area, a
// Viscera its slot, a blueprint its wings, and a unique-only base (Timeless
// Jewel, the plain Map, unique pieces) has no white copies.
const NO_BASE_CATEGORY = new Set<string>([ItemCategory.Chart, ItemCategory.Viscera, ItemCategory.MercenaryWarrant, ItemCategory.HeistBlueprint, 'Unique Fragment'])
const NO_BASE = new Set(['Timeless Jewel', 'Map', 'Blighted Map', 'Blight-ravaged Map'])
// Priced by area level: asked at 83, which the price check lets you change.
const AREA_LEVEL: Record<string, number> = { 'Chronicle of Atzoatl': 83, 'Mirrored Tablet': 83, 'Forbidden Tome': 83, 'Expedition Logbook': 83 }

export function basePriceItem (info: BaseType): ParsedItem | null {
  if (info.namespace !== 'ITEM') return null
  // PoE 2 0.5's Logbook is stackable currency with no area: priced in bulk.
  const areaLevel = info.tradeTag && isPoe2Data() ? undefined : AREA_LEVEL[info.refName]
  if (areaLevel) {
    const category = info.refName === 'Expedition Logbook' ? ItemCategory.ExpeditionLogbook : ItemCategory.Currency
    // A logbook is priced by area: one with no area mods.
    if (category === ItemCategory.ExpeditionLogbook) return createVirtualItem({ category, rarity: ItemRarity.Normal, info, areaLevel, logbookAreaMods: [[]] })
    return createVirtualItem({ category, info, areaLevel })
  }
  const category = info.craftable?.category
  if (!category || info.tradeTag || NO_BASE_CATEGORY.has(category) || NO_BASE.has(info.refName)) return null
  const itemLevel = category === ItemCategory.ClusterJewel ? 84 : BASE_ILVL
  return createVirtualItem({ category, rarity: ItemRarity.Normal, info, itemLevel })
}

// ---- trade site ----

export type TradeType = string | { option: string, discriminator: string }

export { uniqueBaseOf }

// The trade link's search: tradeQuery plus, for a unique, its Foulborn copies
// only or none of them, as the price check searches a plain unique without
// its Foulborn copies.
export function tradeSearch (ref: ItemMenuRef, kind: TipKind, info: BaseType | undefined, english = true, foulborn = isFoulborn(ref.name)): { name?: TradeType, type?: TradeType, filters?: object } {
  const q = tradeQuery(ref, kind, info, english)
  return kind === 'unique' ? { ...q, filters: foulbornFilters(foulborn) } : q
}
export function foulbornFilters (foulborn: boolean) {
  return { misc_filters: { filters: { foulborn_item: { option: String(foulborn) } } } }
}

export function tradeQuery (ref: ItemMenuRef, kind: TipKind, info: BaseType | undefined, english = true): { name?: TradeType, type?: TradeType } {
  if (kind === 'unique') {
    const name = info?.name ?? plainName(ref.name)
    // A unique map (Cortex, Mao Kun) is on the plain Map base, which the
    // trade site only takes with its "map" discriminator, as the price check sends it.
    const refName = info?.namespace === 'UNIQUE' ? info.refName : plainName(ref.name)
    if ((info?.unique?.base ?? uniqueBaseOf(refName)) === 'Map') {
      const map = ITEM_BY_REF('ITEM', 'Map')?.[0]?.name ?? 'Map'
      return { name: { option: name, discriminator: 'map' }, type: { option: map, discriminator: 'map' } }
    }
    // Other languages' trade sites take the name alone.
    const base = english ? uniqueBaseOf(refName) : undefined
    return base ? { name, type: base } : { name }
  }
  if (ref.base) return { type: info?.name ?? ref.base }
  // The plain Map base also needs its discriminator, as in the price check.
  if (info?.refName === 'Map') return { type: { option: info.name, discriminator: 'map' } }
  // The trade site lists a transfigured gem as its plain gem plus which one.
  const plain = info?.gem?.transfigured && info.gem.normalVariant && info.tradeDisc
    ? ITEM_BY_REF('GEM', info.gem.normalVariant)?.[0]
    : undefined
  if (plain && info?.tradeDisc) return { type: { option: plain.name, discriminator: info.tradeDisc } }
  return { type: info?.name ?? ref.name }
}
