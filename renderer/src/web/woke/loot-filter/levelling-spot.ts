// Where Go to rule lands for a levelling gear rule (price check chip, Alt+F):
// the Loot › Levelling page opens at its top, while the reason an item hides
// ("white and blue gear for other builds") is down in Your build. Guy, 13 Dec:
// a hidden magic sceptre's Go to rule "brings me to generic filter window".
// So the jump scrolls to and flashes the tile for the item's class: its
// weapon, its off-hand kind or the armour defences. Any other class (levelling
// currency, jewellery) keeps the page's top, as before.
import { offHandKinds } from './levelling-gear'
import { flashAt } from '../tab-bar/goto-flash'

const ARMOUR = new Set(['Helmets', 'Gloves', 'Boots', 'Body Armours'])
const PAGE = '[data-loot-levelling]'

// Selectors to try, best first.
export function levellingSpots (itemClass: string): string[] {
  const q = (s: string) => JSON.stringify(s)
  const out = [`${PAGE} [data-levelling-weapon=${q(itemClass)}]`]
  const off = offHandKinds().find(k => k.classes.includes(itemClass))
  if (off) out.push(`${PAGE} [data-offhand=${q(off.key)}]`)
  if (ARMOUR.has(itemClass)) out.push(`${PAGE} [data-levelling-defences]`)
  return out
}

// Waits for the page to draw (the tab and page switch first), then flashes
// the first spot it has.
export function flashLevellingSpot (itemClass: string, tries = 20): void {
  if (typeof document === 'undefined') return
  if (!document.querySelector(`${PAGE} [data-build-section]`)) {
    if (tries > 0) setTimeout(() => { flashLevellingSpot(itemClass, tries - 1) }, 100)
    return
  }
  const at = levellingSpots(itemClass).find(s => document.querySelector(s))
  if (at) flashAt(at, `Go to rule: levelling ${itemClass}`)
}
