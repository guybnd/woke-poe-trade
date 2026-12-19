// Game art for a map number (Atlas drops, rarity, pack size, more-X), as
// WIcon props: the mod list's column heads and the Rewards table use the same
// art (Guy's picks, map mods polish 2026-12-19).
import { MAP_NUMBER_ICONS } from '../ui/game-icons'
import type { BonusKey } from './bonuses'
import type { MinStat } from './regex'

const BONUS_ICON: Record<BonusKey, string> = { d: 'drops', r: 'rarity', p: 'pack', currency: 'currency', maps: 'maps', threads: 'threads', divCards: 'divCards', scarabs: 'scarabs' }
const MIN_ICON: Record<MinStat, string | null> = { quantity: 'drops', rarity: 'rarity', packSize: 'pack', currency: 'currency', scarabs: 'threads', maps: 'maps', divCards: 'divCards', quality: null }

export interface StatIcon { src?: string, item?: string, fallback: string, title: string }

function iconOf (key: string, title: string): StatIcon {
  const i = MAP_NUMBER_ICONS[key]
  return { src: i?.src, item: i?.item, fallback: i?.fa ?? 'fas fa-percent', title }
}

export function bonusIcon (key: BonusKey, title: string): StatIcon {
  return iconOf(BONUS_ICON[key], title)
}

// Quality has no art: null, and the row shows a letter.
export function minIcon (key: MinStat, title: string): StatIcon | null {
  const k = MIN_ICON[key]
  return k ? iconOf(k, title) : null
}
