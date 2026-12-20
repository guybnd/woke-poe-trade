// The heading over each mod under a total ("Show mods"): the mod's side as the
// game's advanced copy says it ("Prefix "Rotund" (Tier: 3)", "Crafted Suffix"),
// so the toggle's "prefix or suffix" is true. A mod with no side (an implicit,
// a PoB mod) keeps its kind ("Implicit").
import type { ModifierInfo } from '@/parser/advanced-mod-desc'
import { ModifierType } from '@/parser/modifiers'

type T = (key: string, args?: unknown[]) => string

export function sourceModText (info: ModifierInfo, t: T): string {
  // A kind with no word of its own (veiled) reads as its name, never as the key.
  const kind = (k: string) => { const w = t(`item.mod_${k}`); return w === `item.mod_${k}` ? k[0].toUpperCase() + k.slice(1) : w }
  const side = info.generation === 'prefix' ? t('item.mod_prefix') : info.generation === 'suffix' ? t('item.mod_suffix') : ''
  let text = !side
    ? kind(info.type)
    : info.type === ModifierType.Explicit ? side : `${kind(info.type)} ${side}`
  if (info.name != null) text += ` "${info.name}"`
  if (info.tier != null) text += ` (${t('item.mod_tier', [info.tier])})`
  if (info.rank != null) text += ` (${t('item.mod_rank', [info.rank])})`
  return text
}
