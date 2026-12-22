// A rolled unique priced by name (Ctrl+Space, a list, a menu: Watcher's Eye,
// Megalomaniac, Mageblood...) opens unidentified, as it drops. Unticking its
// Unidentified chip swaps in an identified copy: its fixed mods as rows and,
// where the price check has one, its picker (Megalomaniac's notables,
// Mageblood's legacies). Ticking the chip again goes back. Guy, 22 Dec 2026:
// "jewels should start as unidentified but if we untick it we should be able
// to select the mods". Both games.
import { AppConfig } from '@/web/Config'
import type { ParsedItem } from '@/parser/ParsedItem'
import { VARIABLE_ITEMS } from '../shared/unid-prices'
import { virtualUnique } from '../ui/tooltip/item-menu-logic'

// Which way the chip swaps this item, if it does: only a copy made from data
// (a real game copy keeps its own lines, sockets and corruption).
export function rolledSwap (item: ParsedItem): 'identify' | 'unidentify' | null {
  if (item.rarity !== 'Unique' || !VARIABLE_ITEMS.has(item.info.refName)) return null
  if (item.unidUnticked) return 'unidentify'
  if (item.isUnidentified && item.rawText === 'VIRTUAL_ITEM') return 'identify'
  return null
}

// The other copy: identified with its mods from data, or back to unidentified.
export async function swapRolledUnique (item: ParsedItem): Promise<ParsedItem | null> {
  const way = rolledSwap(item)
  if (!way) return null
  if (way === 'unidentify') return virtualUnique(item.info)
  // Mods are English data: another language gets the identified copy without rows.
  let mods = null
  if (AppConfig().language === 'en') {
    const { loadUniqueModLines } = await import('../ui/tooltip/item-price-check')
    mods = await loadUniqueModLines(item.info).catch(() => null)
  }
  return virtualUnique(item.info, mods, true)
}
