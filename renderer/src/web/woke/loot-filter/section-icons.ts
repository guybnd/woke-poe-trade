// The icon on each Loot section row (Guy's picks, 2026-11-30, WOKEPOET-771).
// A section's `art` is also its sample label's text (a base for uniques, a
// card for cards), so the icon is kept apart from it: the item named here,
// whatever kind it is (base, unique, gem, card), or art shipped in /images
// where the game data has none. Sections not listed use their `art`.
import { artByName } from '../ui/game-icons'

export interface SectionIcon { item?: string, src?: string, fa?: string }

export const SECTION_ICONS: Readonly<Record<string, SectionIcon>> = {
  // Gold has no item in the data: the game's own coin pile.
  gold: { src: '/images/gold.png' },
  // Cards: what the set turns into.
  cardcur: { item: 'Mirror of Kalandra' },
  carduniq: { item: 'Headhunter' },
  cardgem: { item: 'Empower Support' },
  cardgear: { item: 'Holy Chainmail' },
  cardmap: { item: 'Nightmare Map' },
  cardother: { item: 'Scroll of Wisdom' },
  // Viscera have no art in the data yet: the Wickerman tool's bone.
  lgviscera: { fa: 'fas fa-bone' },
  // Uniques: a unique, not a plain base.
  uniqchase: { item: 'Headhunter' },
  uniqplain: { item: "Kaom's Heart" },
  uniqvar: { item: 'Megalomaniac' },
  uniqearly: { item: 'Goldrim' },
  uniqboss: { item: 'Voidforge' },
  uniqbossmix: { item: 'Yoke of Suffering' },
  uniqfoul: { item: 'Foulborn Regal Orb' },
  uniqspec: { item: 'Impossible Escape' },
  uniqrep: { item: "Replica Farrul's Fur" },
  uniqlinks: { item: 'Tabula Rasa' },
  // Gems. The data gives Vaal gems their plain gem's art, so Vaal Grace ships.
  gemskill: { item: 'Fireball' },
  gemvaal: { src: '/images/vaal-grace.png' },
  // Maps: one each instead of three plain Maps.
  maporig: { item: "Originator's Exalted Orb" },
  mapmods: { item: 'Abyss Scarab' },
  mapcorr: { item: 'Vaal Orb' },
  mapuniq: { item: "The Coward's Trial" },
  // Special gear (Gear tab).
  sgveil: { item: 'Veiled Chaos Orb' },
  sgvar: { item: 'Fracturing Orb' },
  sginfl: { item: "Awakener's Orb" },
  sgshroud: { item: 'Karui Enshrouding Crystal' }
}

// The Levelling page's headings.
export const LEVELLING_ICONS = {
  currency: 'Scroll of Wisdom',
  below: 'Quicksilver Flask',
  build: 'Orb of Regret'
} as const

// The row's art, and the glyph when there is none.
export function sectionIcon (cat: { id: string, art: string }): { src: string | null, fa: string } {
  const i = SECTION_ICONS[cat.id]
  return { src: i?.src ?? (i?.fa ? null : artByName(i?.item ?? cat.art)), fa: i?.fa ?? 'fas fa-box' }
}
