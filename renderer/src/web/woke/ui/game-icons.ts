// Game art for anything that exists in PoE (P18). Item, gem and currency art
// comes from APT's bundled item data (web.poecdn.com URLs, kept by Chromium's
// HTTP cache across restarts); a few icons ship in /images. Generic Font
// Awesome icons are only for UI actions the game has no art for.
import { ITEM_BY_REF, isPoe2Data } from '@/assets/data'
import type { BaseType } from '@/assets/data/interfaces'
import { MODULES } from '../modules'
import { dataUniqueName, isFoulborn } from '../shared/item-identity'
import { coinSrc } from './coins'

type Ns = BaseType['namespace']

const cache = new Map<string, string | null>()
// Uniques drawn with their base's art for now (assets/data withArt).
const fromBase = new Set<string>()
// Names the data has no row for at all: not looked up again on this data.
const noRow = new Map<string, unknown>()

// Art for an item by its English name, or null if the data has none.
export function gameIcon (name: string, ns: Ns = 'ITEM'): string | null {
  const key = `${ns}:${name}`
  let icon = cache.get(key)
  // PoE 2: an item with no art of its own yet is looked up again (ui/poe2/listed-art.ts may have learned it).
  if (icon === undefined || ((icon === null || fromBase.has(key)) && noRow.get(key) !== ITEM_BY_REF && isPoe2Data())) {
    const found = ITEM_BY_REF(ns, name)?.[0]
    // Kept only until newer item data (live data) swaps ITEM_BY_REF in.
    if (!found) noRow.set(key, ITEM_BY_REF)
    // The data marks missing art '%NOT_FOUND%': that's no art, not a url.
    icon = found?.icon && found.icon !== '%NOT_FOUND%' ? found.icon : null
    cache.set(key, icon)
    if (found?.artFromBase) fromBase.add(key)
    else fromBase.delete(key)
  }
  return icon
}

// Currency shipped with the app, so prices draw instantly and offline.
// Chaos, divine and exalt follow the loaded game (PoE 2 has its own art).
export const CURRENCY_ICONS: Record<string, string> = {
  get chaos () { return coinSrc('chaos') },
  get divine () { return coinSrc('div') },
  get exalted () { return coinSrc('ex') },
  wisdom: '/images/wisdom.png',
  dust: '/images/dust.png'
}

// League mechanics: a bundled image where we have one, otherwise the item that
// players associate with the mechanic. `fa` is the fallback if neither loads.
export const MECHANIC_ICONS: Record<string, { src?: string, item?: string, fa: string }> = {
  essence: { src: '/images/essence.png', fa: 'fas fa-gem' },
  // PoE 2 Runes of Aldur: a gilded Power rune.
  runeshape: { src: '/images/runeshape/power.png', fa: 'fas fa-gem' },
  delve: { src: '/images/delve.png', fa: 'fas fa-mountain' },
  incursion: { src: '/images/incursion.png', fa: 'fas fa-dungeon' },
  betrayal: { src: '/images/veiled.png', fa: 'fas fa-user-secret' },
  maven: { src: '/images/maven-witness.png', fa: 'fas fa-eye' },
  ritual: { item: 'Ritual Splinter', fa: 'fas fa-circle-notch' },
  allflame: { item: 'Allflame Ember of Flesh', fa: 'fas fa-fire' },
  // 3.30: a trophy's art once the launch-day data has the items.
  covens: { fa: 'fas fa-skull' },
  expedition: { item: 'Exotic Coinage', fa: 'fas fa-compass' },
  delirium: { item: 'Simulacrum Splinter', fa: 'fas fa-cloud' },
  blight: { item: 'Clear Oil', fa: 'fas fa-tint' },
  harvest: { item: 'Wild Crystallised Lifeforce', fa: 'fas fa-seedling' },
  legion: { item: 'Timeless Karui Splinter', fa: 'fas fa-shield-alt' },
  breach: { item: 'Breach Ring', fa: 'fas fa-hand-paper' },
  heist: { item: "Rogue's Marker", fa: 'fas fa-mask' },
  lab: { item: 'Offering to the Goddess', fa: 'fas fa-dungeon' },
  sanctum: { item: 'Forbidden Tome', fa: 'fas fa-book' },
  ultimatum: { item: 'Ultimatum Scarab', fa: 'fas fa-dungeon' },
  bestiary: { item: 'Bestiary Scarab', fa: 'fas fa-paw' },
  // Mirage (Faridun's wishes) and Settlers (a fallen star's Starfall Crater).
  mirage: { item: 'Coin of Restoration', fa: 'fas fa-sun' },
  settlers: { item: 'Kalguuran Scarab', fa: 'fas fa-star' },
  map: { src: '/images/maps/normal.png', fa: 'fas fa-map' },
  stash: { src: '/images/stash.png', fa: 'fas fa-box' }
}

export function mechanicIcon (id: string): { src: string | null, fa: string } {
  const m = MECHANIC_ICONS[id]
  if (!m) return { src: null, fa: 'fas fa-circle' }
  return { src: m.src ?? (m.item ? gameIcon(m.item) : null), fa: m.fa }
}

// The mechanic behind a name the map log gives a map (session-story/map-log.ts:
// the NPC who spoke, Mirage, Starfall Crater), for its chip's icon.
const LOG_MECHANIC: Record<string, string> = {
  'Einhar': 'bestiary',
  'Alva': 'incursion',
  'Niko': 'delve',
  'Jun': 'betrayal',
  'Envoy': 'maven',
  'Delirium': 'delirium',
  'Blight': 'blight',
  'Zana': 'map',
  'Harvest': 'harvest',
  'Expedition': 'expedition',
  'Mirage': 'mirage',
  'Starfall Crater': 'settlers'
}
export function logMechanic (label: string): string | undefined {
  return LOG_MECHANIC[label]
}

// The map numbers (price check tiles, Map planner goals, farming goals) and
// the art each is drawn with.
export const MAP_NUMBER_ICONS: Record<string, { src?: string, item?: string, fa: string }> = {
  drops: { src: '/images/increased.png', fa: 'fas fa-arrow-up' },
  rarity: { item: 'Orb of Alchemy', fa: 'fas fa-gem' },
  pack: { item: 'Bestiary Scarab of the Herd', fa: 'fas fa-users' },
  currency: { get src () { return coinSrc('chaos') }, fa: 'fas fa-coins' },
  threads: { item: 'Ambush Scarab', fa: 'fas fa-bug' },
  maps: { src: '/images/maps/normal.png', fa: 'fas fa-map' },
  divCards: { item: 'Stacked Deck', fa: 'fas fa-clone' },
  scarabs: { item: 'Ambush Scarab of Containment', fa: 'fas fa-bug' }
}

// Art for a poe.ninja row ("UniqueArmour", "SkillGem", "DivinationCard",
// "Currency", "Scarab"…) by name.
export function ninjaIcon (type: string, name: string): string | null {
  if (name === 'Chaos Orb') return CURRENCY_ICONS.chaos
  if (name === 'Divine Orb') return CURRENCY_ICONS.divine
  const ns: Ns = /^Unique/.test(type) ? 'UNIQUE' : /Gem/.test(type) ? 'GEM' : type === 'DivinationCard' ? 'DIVINATION_CARD' : type === 'Beast' ? 'CAPTURED_BEAST' : 'ITEM'
  // The item data has no Foulborn uniques: they look like the original.
  return gameIcon(name, ns) ?? (ns === 'UNIQUE' && isFoulborn(name) ? gameIcon(dataUniqueName(name), ns) : null)
}

// An item's art by name whatever kind it is: a base or currency, a unique
// (Watcher's Eye), a gem (Enlighten Support) or a divination card.
export function artByName (name: string): string | null {
  return gameIcon(name) ?? gameIcon(name, 'UNIQUE') ?? gameIcon(name, 'GEM') ?? gameIcon(name, 'DIVINATION_CARD')
}

// A module's icon: its game art (null when it has none or the art isn't
// loaded) and the Font Awesome fallback. Same everywhere it's drawn.
export function moduleIcon (moduleId: string): { art: string | null, fa: string } {
  const m = MODULES.find(_ => _.id === moduleId)
  if (!m) return { art: null, fa: 'fas fa-window-maximize' }
  const i = m.icon
  const art = i.src ? i.src
    : i.mechanic ? mechanicIcon(i.mechanic).src
      : i.currency ? CURRENCY_ICONS[i.currency] ?? null
        : i.item ? artByName(i.item)
          : null
  return { art, fa: i.fa }
}

// Art for the dock's own icons, which belong to no tool.
export const DOCK_ART_ITEMS = {
  whatsNew: "Valdo's Puzzle Box",
  suggestions: 'Scrying Orb'
} as const

export function moduleIconForWidget (wmType: string): { art: string | null, fa: string } | null {
  const m = MODULES.find(_ => _.widgetTypes.includes(wmType))
  return m ? moduleIcon(m.id) : null
}

// An item's art from what a list knows of it: its poe.ninja row type when it
// has one, else its name in the item data (an item, unique, gem, then a
// card). The one lookup item rows use.
const ART_NAMESPACES: Ns[] = ['ITEM', 'UNIQUE', 'GEM', 'DIVINATION_CARD']
export function itemArt (ref: { name: string, type?: string }): string | null {
  if (ref.type) return ninjaIcon(ref.type, ref.name)
  for (const ns of ART_NAMESPACES) {
    const src = gameIcon(ns === 'UNIQUE' ? dataUniqueName(ref.name) : ref.name, ns)
    if (src) return src
  }
  return null
}
