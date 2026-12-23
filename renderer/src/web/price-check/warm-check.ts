// The first price check after a launch took about twice as long as the next
// ones: its code still had to load and run for the first time. Once the
// overlay is idle, the hidden window draws this sample item, so the first real
// check is as quick as any other. It never searches and asks no website
// (warm-state.ts, CheckedItem's `warm`), and nothing treats it as a check of yours.
import { parseClipboard } from '@/parser'
import type { ParsedItem } from '@/parser'
import { markWarmItem } from './warm-state'

const POE1 = `Item Class: Body Armours
Rarity: Rare
Doom Shell
Twilight Regalia
--------
Quality: +20% (augmented)
Energy Shield: 1210 (augmented)
--------
Requirements:
Level: 86
Int: 293
--------
Sockets: B-B-B-B-B-B
--------
Item Level: 86
--------
{ Prefix Modifier "Unassailable" (Tier: 1) — Defences, Energy Shield }
120(110-120)% increased Energy Shield
{ Prefix Modifier "Fecund" (Tier: 1) — Life }
+120(110-129) to maximum Life
{ Suffix Modifier "of the Magma" (Tier: 1) — Elemental, Fire, Resistance }
+34(31-35)% to Fire Resistance
--------
Crusader Item
--------
Corrupted
`

const POE2 = `Item Class: Body Armours
Rarity: Rare
Hate Pelt
Soldier Cuirass
--------
Quality: +20% (augmented)
Armour: 3075 (augmented)
--------
Requires: Level 65, 121 Str
--------
Sockets: S S S
--------
Item Level: 80
--------
54% increased Armour, Evasion and Energy Shield (rune)
--------
{ Prefix Modifier "Impenetrable" (Tier: 1) — Defences }
103(101-110)% increased Armour
{ Prefix Modifier "Unmoving" (Tier: 2) — Defences }
+256(226-256) to Armour
{ Suffix Modifier "of the Titan" (Tier: 1) — Attribute }
+32(31-33) to Strength
`

export function warmItem (game: 'poe1' | 'poe2'): ParsedItem | null {
  const parsed = parseClipboard(game === 'poe2' ? POE2 : POE1)
  if (!parsed.isOk()) return null
  markWarmItem(parsed.value)
  return parsed.value
}
