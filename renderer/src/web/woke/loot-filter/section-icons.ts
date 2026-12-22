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
  uniqcraft2: { item: 'Blackbraid', fa: 'fas fa-hammer' },
  uniqtablet2: { item: 'Irradiated Tablet', fa: 'fas fa-tablet-alt' },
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
  sgshroud: { item: 'Karui Enshrouding Crystal' },
  // PoE 2's sections (own-lists2.ts): PoE 2 art, a glyph where PoE 1's data has none.
  orbs2: { item: 'Divine Orb', fa: 'fas fa-coins' },
  essences2: { item: 'Greater Essence of Haste', fa: 'fas fa-flask' },
  omens2: { item: 'Omen of Light', fa: 'fas fa-eye' },
  runes2: { item: 'Greater Rune of Leadership', fa: 'fas fa-gem' },
  cores2: { item: 'Soul Core of Tacati', fa: 'fas fa-gem' },
  idols2: { item: 'Bear Idol', fa: 'fas fa-gem' },
  augments2: { item: 'Ire of Aldur', fa: 'fas fa-gem' },
  legacy2: { item: 'Legacy of Ashrend', fa: 'fas fa-gem' },
  exped2: { item: 'Exotic Coinage', fa: 'fas fa-anchor' },
  verisium2: { item: 'Verisium', fa: 'fas fa-gem' },
  forge2: { item: 'Sanguar Thread', fa: 'fas fa-hammer' },
  alloys2: { item: 'Runic Alloy', fa: 'fas fa-hammer' },
  gemskill2: { item: 'Uncut Skill Gem', fa: 'fas fa-gem' },
  gemspirit2: { item: 'Uncut Spirit Gem', fa: 'fas fa-gem' },
  gemsup2: { item: 'Uncut Support Gem', fa: 'fas fa-gem' },
  gemlineage2: { item: "Uul-Netol's Embrace", fa: 'fas fa-gem' },
  jewels2: { item: 'Sapphire', fa: 'fas fa-circle' },
  relics2: { item: 'Urn Relic', fa: 'fas fa-book' },
  catalysts2: { item: 'Flesh Catalyst', fa: 'fas fa-vial' },
  emotions2: { item: 'Diluted Liquid Ire', fa: 'fas fa-tint' },
  splinters2: { item: 'Breach Splinter', fa: 'fas fa-puzzle-piece' },
  abyss2: { item: 'Ancient Collarbone', fa: 'fas fa-bone' },
  wombgifts2: { item: 'Lavish Wombgift', fa: 'fas fa-egg' },
  currother2: { item: 'Albino Rhoa Feather', fa: 'fas fa-feather' },
  frag2: { item: 'Breachstone', fa: 'fas fa-puzzle-piece' },
  tablets2: { item: 'Irradiated Tablet', fa: 'fas fa-tablet-alt' },
  keys2: { item: 'Twilight Reliquary Key', fa: 'fas fa-key' },
  logbook2: { item: 'Expedition Logbook', fa: 'fas fa-book' }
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
  // A glyph alone, or art with a glyph when the art isn't there.
  return { src: i?.src ?? (i?.fa && !i.item ? null : artByName(i?.item ?? cat.art)), fa: i?.fa ?? 'fas fa-box' }
}
