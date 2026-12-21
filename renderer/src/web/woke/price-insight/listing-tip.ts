// A trade listing's item, in the shape the shared game tooltip draws. The trade
// site already sends all of this with each listing, so showing it costs no
// extra requests. Pure functions.

import type { PobItem, PobRarity } from '../pob-builds/widget'

// The trade API sends explicitMods as objects that name their own kind: a
// fractured mod is in explicitMods with domain "fractured". Other lists can
// still hold plain text.
export type ListingMod = string | {
  description?: string
  domain?: string
  // The trade stat, "stat.implicit.stat_1880071428".
  hash?: string
  flags?: { fractured?: boolean, crafted?: boolean, vestigial?: boolean }
  // The mods behind this line: usually one, two when they share a stat. Uniques
  // and implicits have no name or tier. Tier is P1, S3, or R2 for a crafted mod.
  mods?: Array<{
    name?: string
    tier?: string
    magnitudes?: Array<{ min?: string | number, max?: string | number }>
  }>
}

export interface ListingItem {
  name?: string
  typeLine?: string
  baseType?: string
  frameType?: number
  // "Normal", "Magic", "Rare", "Unique": also sent for frame types that are
  // not rarities, such as 3.30 Viscera (frame type 15, "Normal").
  rarity?: string
  ilvl?: number
  // PoE 2: [{ name: "Grants Skill", values: [["Level 17 [Unleash|Unleash]", 0]] }].
  grantedSkills?: Array<string | { name?: string, values?: Array<[string, number]> }>
  corrupted?: boolean
  doubleCorrupted?: boolean
  mirrored?: boolean
  influences?: Record<string, boolean>
  implicitMods?: ListingMod[]
  enchantMods?: ListingMod[]
  // PoE 2: what its runes and soul cores add ("18% increased Physical Damage"),
  // drawn above the implicits in the game's pale blue, as an enchant is.
  runeMods?: ListingMod[]
  utilityMods?: ListingMod[]
  fracturedMods?: ListingMod[]
  explicitMods?: ListingMod[]
  craftedMods?: ListingMod[]
  // Only when the search has pseudo filters: "+205% More Currency".
  pseudoMods?: ListingMod[]
  // PoE 1: coloured, linked by group. PoE 2: augment sockets, type "rune"
  // (runes and soul cores), no colour; what sits in them is socketedItems.
  sockets?: Array<{ group: number, sColour: string, type?: string }>
  socketedItems?: Array<{ typeLine?: string, baseType?: string, socket?: number, icon?: string }>
  fractured?: boolean
  synthesised?: boolean
  // A Vestigial unique (base "Vestigial Great Crown"); its inherited implicit has flags.vestigial.
  vestigial?: boolean
  // Eldritch implicits: from the Searing Exarch's altar, the Eater of Worlds', or both.
  searing?: boolean
  tangled?: boolean
  scourgeMods?: ListingMod[]
  // Unrevealed: description "Prefix02", one mod named "Veiled" with tier P… or S….
  veiledMods?: ListingMod[]
  // In a value, the number says how the game colours it: 1 boosted, 4 fire,
  // 5 cold, 6 lightning, 7 chaos.
  properties?: Array<{ name?: string, type?: number, displayMode?: number, values: Array<[string, number]> }>
  requirements?: Array<{ name?: string, displayMode?: number, values: Array<[string, number]> }>
  // Defences and dps at 20% quality, the numbers the trade filters search on.
  extended?: {
    ar?: number
    ev?: number
    es?: number
    ward?: number
    dps?: number
    pdps?: number
    edps?: number
    base_defence_percentile?: number
  }
}

const RARITY: Record<number, PobRarity> = { 0: 'NORMAL', 1: 'MAGIC', 2: 'RARE', 3: 'UNIQUE', 9: 'RELIC' }
const RARITY_NAME: Record<string, PobRarity> = { Normal: 'NORMAL', Magic: 'MAGIC', Rare: 'RARE', Unique: 'UNIQUE' }
// Frame types that draw no item tooltip: gems, currency, cards, quest items
// and the like keep returning null even though the site sends a rarity.
const NO_TIP_FRAMES = new Set([4, 5, 6, 7, 8])
// What only armour and weapons list: a white one with none of these is no gear.
const WHITE_GEAR_PROPS = new Set(['Armour', 'Evasion Rating', 'Energy Shield', 'Ward', 'Physical Damage', 'Attacks per Second', 'Chance to Block', 'Block chance'])

// Quality goes by type: its name varies, as in "Quality (Attack Modifiers)".
const QUALITY_TYPE = 6

// The trade site keeps the game's link markup: "[Intangibility|Intangibility]"
// shows as its second half, and "[Armour]" as its word.
export function stripLinks (text: string): string {
  return text.replace(/\[([^\]|]*)\|([^\]]*)\]/g, '$2').replace(/\[([^\]|]+)\]/g, '$1')
}

export function modText (mod: ListingMod): string {
  return stripLinks(typeof mod === 'string' ? mod : mod.description ?? '')
}

export function modDomain (mod: ListingMod): string {
  if (typeof mod === 'string') return ''
  if (mod.flags?.fractured) return 'fractured'
  if (mod.flags?.crafted) return 'crafted'
  return mod.domain ?? ''
}

/** A listing's sockets as traders say them, for the listings' Sockets column:
 *  6L (gold), 6S (blue: six sockets, not all linked), 5L, else the socket count. */
export function socketSummary (sockets: ListingItem['sockets']): { text: string, tone: 'l6' | 's6' | '' } {
  const groups = new Map<number, number>()
  for (const s of sockets ?? []) groups.set(s.group, (groups.get(s.group) ?? 0) + 1)
  const total = sockets?.length ?? 0
  const link = Math.max(0, ...groups.values())
  if (link >= 6) return { text: '6L', tone: 'l6' }
  if (total >= 6) return { text: '6S', tone: 's6' }
  if (link === 5) return { text: '5L', tone: '' }
  return { text: total ? `${total}S` : '', tone: '' }
}

/** A listing's sockets as coloured dots, in order; `link` says it joins the one before. */
export function socketDots (sockets: ListingItem['sockets']): Array<{ colour: string, link: boolean }> {
  return (sockets ?? []).map((s, i, all) => ({
    colour: s.sColour.toLowerCase(),
    link: i > 0 && all[i - 1].group === s.group
  }))
}

/** Your item's sockets as dots, from the copy text's "R-R-G B". */
export function ownSocketDots (layout: string | undefined): Array<{ colour: string, link: boolean }> {
  return (layout ?? '').split(' ').filter(Boolean).flatMap(group =>
    group.split('-').map((colour, i) => ({ colour: colour.toLowerCase(), link: i > 0 })))
}

/** A PoE 2 listing's augment sockets in order, each with the rune or soul core in it. */
export function runeSlots (item: ListingItem | undefined): Array<{ name?: string, icon?: string }> {
  const out: Array<{ name?: string, icon?: string }> = []
  // socketedItems[].socket counts every socket, so keep the full list's index.
  ;(item?.sockets ?? []).forEach((s, i) => {
    if (s.type !== 'rune') return
    const inIt = item!.socketedItems?.find(x => x.socket === i)
    out.push(inIt ? { name: inIt.baseType ?? inIt.typeLine, icon: inIt.icon } : {})
  })
  return out
}

function socketsText (sockets: ListingItem['sockets']): string {
  // PoE 2: "S S", as its copy text says them.
  if (sockets?.length && sockets.every(s => !s.sColour)) return sockets.map(s => s.type === 'gem' ? 'G' : 'S').join(' ')
  const groups = new Map<number, string[]>()
  for (const s of sockets ?? []) {
    groups.set(s.group, [...(groups.get(s.group) ?? []), s.sColour])
  }
  return Array.from(groups.values(), g => g.join('-')).join(' ')
}

function propNumber (item: ListingItem, match: (p: { name?: string, type?: number }) => boolean): number | undefined {
  const raw = item.properties?.find(p => match({ name: p.name && stripLinks(p.name), type: p.type }))?.values[0]?.[0]
  if (raw == null) return undefined
  const n = Number(raw.replace(/[^\d.]/g, ''))
  return Number.isFinite(n) && n > 0 ? n : undefined
}

/** A PoE 2 listing's granted skills as the game writes them: "Level 17 Unleash". */
export function grantedSkillLines (item: ListingItem): string[] {
  return (item.grantedSkills ?? []).flatMap(g => typeof g === 'string'
    ? [g]
    : (g.values ?? []).map(v => v[0])).map(stripLinks).map(t => t.trim()).filter(Boolean)
}

function capitalize (s: string): string {
  return s.charAt(0).toUpperCase() + s.slice(1)
}

/** Null for what has no mods to show: gems, currency and the like (white gear still gets one). */
export function listingTipItem (item: ListingItem): PobItem | null {
  const frame = item.frameType ?? -1
  const rarity = RARITY[frame] ?? (NO_TIP_FRAMES.has(frame) ? undefined : RARITY_NAME[item.rarity ?? ''])
  if (!rarity) return null

  const listed = item.explicitMods ?? []
  const ofDomain = (domain: string) => listed.filter(m => modDomain(m) === domain)
  const implicits = [
    ...(item.enchantMods ?? []), ...ofDomain('enchant'),
    ...(item.implicitMods ?? []), ...ofDomain('implicit')
  ]
  const fractured = [...(item.fracturedMods ?? []), ...ofDomain('fractured')]
  const crafted = [...(item.craftedMods ?? []), ...ofDomain('crafted')]
  const others = listed.filter(m => !['enchant', 'implicit', 'fractured', 'crafted'].includes(modDomain(m)))
  const plain = [...(item.utilityMods ?? []), ...others]

  const texts = (mods: ListingMod[]) => mods.map(modText).filter(Boolean)
  const fracturedText = texts(fractured)
  const plainText = texts(plain)
  const craftedText = texts(crafted)
  const implicitText = texts(implicits)
  const mods = [...fracturedText, ...plainText, ...craftedText]
  // White armour and weapons have no mods but still get their tooltip: base, item
  // level, defences or damage (Guy, 21 Dec: a Normal search's rows had none). Maps,
  // waystones, flasks and contracts keep their name lookup (map art, poe.ninja price).
  const whiteGear = rarity === 'NORMAL' && !!item.ilvl && item.properties?.some(p => p.name && WHITE_GEAR_PROPS.has(stripLinks(p.name)))
  if (!mods.length && !implicitText.length && !whiteGear) return null

  return {
    rarity,
    name: item.name ?? '',
    base: item.typeLine ?? item.baseType ?? '',
    sockets: socketsText(item.sockets),
    implicits: implicitText,
    mods,
    modKinds: [
      ...fracturedText.map(() => 'fractured' as const),
      ...plainText.map(() => '' as const),
      ...craftedText.map(() => 'crafted' as const)
    ],
    quality: propNumber(item, p => p.type === QUALITY_TYPE),
    armour: propNumber(item, p => p.name === 'Armour'),
    evasion: propNumber(item, p => p.name === 'Evasion Rating'),
    energyShield: propNumber(item, p => p.name === 'Energy Shield'),
    ward: propNumber(item, p => p.name === 'Ward'),
    itemLevel: item.ilvl,
    ...(item.grantedSkills?.length ? { grantedSkills: grantedSkillLines(item) } : {}),
    corrupted: item.corrupted,
    ...(item.doubleCorrupted ? { twiceCorrupted: true } : {}),
    mirrored: item.mirrored,
    influences: Object.keys(item.influences ?? {}).map(capitalize),
    ...(item.vestigial ? { vestigial: true } : {})
  }
}
