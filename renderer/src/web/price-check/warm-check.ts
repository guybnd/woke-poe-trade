// The first price check after a launch took about twice as long as the next
// ones: its code still had to load and run for the first time. Once the
// overlay is idle, the hidden window draws these sample items, so the first real
// check is as quick as any other. It never searches or looks up a price
// (warm-state.ts, CheckedItem's `warm`), and nothing treats it as a check of yours.
import type { ShallowRef } from 'vue'
import { parseClipboard } from '@/parser'
import type { ParsedItem } from '@/parser'
import { partsLoading } from './lazy-part'
import { picturesRead } from './one-piece'
import { markWarmItem } from './warm-state'

const POE1_RARE = `Item Class: Body Armours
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

const POE2_RARE = `Item Class: Body Armours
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

const POE1_UNIQUE = `Item Class: Jewels
Rarity: Unique
Watcher's Eye
Prismatic Jewel
--------
Limited to: 1
--------
Item Level: 86
--------
{ Unique Modifier — Defences, Energy Shield }
5(4-6)% increased maximum Energy Shield
{ Unique Modifier — Life }
5(4-6)% increased maximum Life
{ Unique Modifier — Mana }
5(4-6)% increased maximum Mana
{ Unique Modifier — Aura }
Gain 15(10-15)% of Physical Damage as Extra Lightning Damage while affected by Wrath
`

const POE1_MAP = `Item Class: Maps
Rarity: Rare
Hate Liturgy
Map (Tier 16)
--------
Item Rarity: +44% (augmented)
Monster Pack Size: +23% (augmented)
--------
Item Level: 85
--------
Monster Level: 83
--------
{ Prefix Modifier "Magnifying" (Tier: 1) }
Monsters have 100% increased Area of Effect
Monsters fire 2 additional Projectiles
{ Prefix Modifier "Fecund" (Tier: 1) }
98(90-100)% more Monster Life
`

const POE2_UNIQUE = `Item Class: Belts
Rarity: Unique
Mageblood
Utility Belt
--------
Requires: Level 55
--------
Item Level: 82
--------
{ Implicit Modifier }
20% of Flask Recovery applied Instantly
--------
{ Unique Modifier }
Legacy of Gold(Amethyst-Topaz) — Unscalable Value
{ Unique Modifier }
Legacy of Bismuth(Amethyst-Topaz) — Unscalable Value
{ Unique Modifier }
Legacy of Granite(Amethyst-Topaz) — Unscalable Value
{ Unique Modifier }
Legacy of Quicksilver(Amethyst-Topaz) — Unscalable Value
`

const POE2_MAP = `Item Class: Waystones
Rarity: Rare
Ghost Progression
Waystone (Tier 15)
--------
Item Rarity: +56% (augmented)
Pack Size: +15% (augmented)
Waystone Drop Chance: +125% (augmented)
--------
Item Level: 81
--------
{ Prefix Modifier "Tough" (Tier: 1) }
22(20-25)% more Monster Life
{ Suffix Modifier "of the Prism" (Tier: 1) }
+31(30-34)% Monster Elemental Resistances
--------
Corrupted
`

/** The samples, each parsed when its turn comes. */
export function warmItems (game: 'poe1' | 'poe2'): Array<() => ParsedItem> {
  const texts = game === 'poe2' ? [POE2_MAP, POE2_UNIQUE, POE2_RARE] : [POE1_MAP, POE1_UNIQUE, POE1_RARE]
  return texts.map(text => () => {
    const parsed = parseClipboard(text)
    if (!parsed.isOk()) throw new Error('warm-up item not read')
    markWarmItem(parsed.value)
    return parsed.value
  })
}

const LOOK_MS = 100
const GIVE_UP_MS = 1500

/** Parts the samples don't show (no price known yet, no listings): their code is loaded all the same. */
export function warmParts (game: 'poe1' | 'poe2'): void {
  const parts: Array<Promise<unknown>> = [import('@/web/woke/price-insight/local-filter'), import('@/web/woke/loot-filter/loot-place'), import('vue3-apexcharts'),
    import('@/web/woke/price-insight/InstantNinjaCard.vue'), import('@/web/woke/price-insight/NinjaVerdict.vue'), import('./trade/TradeBulk.vue')]
  if (game === 'poe2') parts.push(import('@/web/woke/poe2/TierArt.vue'), import('@/web/woke/poe2/TierMark.vue'), import('@/web/woke/search/poe2/exchange-read'))
  Promise.all(parts).catch(() => {})
}

/** Until the sample has drawn: its code and pictures are in. A pause at least, so the samples don't run back to back. */
export async function warmPause (root: ShallowRef<HTMLElement | null>): Promise<void> {
  const t0 = performance.now()
  do {
    await new Promise(resolve => setTimeout(resolve, LOOK_MS))
  } while (performance.now() - t0 < GIVE_UP_MS && (partsLoading() || (root.value && !picturesRead(root.value))))
}
