// PoE 2's item pages: poe2wiki.net, poe2db.tw and Craft of Exile's PoE 2
// calculator (the same links Exiled Exchange 2 opens). Loaded only in PoE 2.
import type { LookupTab, UrlItem } from '../lookup'

const POE2DB_LANGS: Record<string, string> = {
  'en': 'us',
  'ru': 'ru',
  'cmn-Hant': 'tw',
  'ko': 'kr',
  'ja': 'jp',
  'de': 'de',
  'es': 'sp',
  'pt': 'pt',
  'fr': 'fr'
}

// "Waystone (Tier 14)" and "Uncut Skill Gem (Level 19)" have one page for
// every tier or level, under the plain name (poe2db.tw/us/Waystone_(Tier_14) is
// a 404, /Waystone the page).
export function pageName (refName: string): string {
  return refName.replace(/ \((Tier|Level) \d+\)$/, '')
}

// What Craft of Exile's PoE 2 calculator takes: gear, jewels, flasks and
// charms, waystones and tablets. PoE 2's item data marks gems, currency, omens
// and fragments craftable too, by these class names.
const COE_CLASSES = new Set([
  'Body Armour', 'Helmet', 'Gloves', 'Boots', 'Shield', 'Buckler', 'Focus', 'Quiver',
  'Ring', 'Amulet', 'Belt', 'Talisman', 'Jewel', 'Flask', 'Charm',
  'One Hand Mace', 'Two Hand Mace', 'One Hand Axe', 'Two Hand Axe', 'One Hand Sword', 'Two Hand Sword',
  'Dagger', 'Flail', 'Spear', 'Sceptre', 'Wand', 'Staff', 'Warstaff', 'Bow', 'Crossbow',
  'Map', 'TowerAugment'
])
export function poe2Craftable (category: string): boolean {
  return COE_CLASSES.has(category)
}

export function poe2LookupUrl (tab: LookupTab, item: UrlItem, language: string): string {
  const refName = pageName(item.info.refName)
  switch (tab) {
    case 'wiki':
      return `https://www.poe2wiki.net/wiki/${encodeURIComponent(refName.replaceAll(' ', '_'))}`
    case 'poedb': {
      const slug = encodeURIComponent(refName.replaceAll("'", '').replaceAll(' ', '_'))
      return `https://poe2db.tw/${POE2DB_LANGS[language] ?? 'us'}/${slug}`
    }
    case 'coe':
      return `https://craftofexile.com/?game=poe2&eimport=${encodeURIComponent(item.rawText)}`
  }
}
