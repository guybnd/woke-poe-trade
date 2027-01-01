// What's new lines with nothing to open on a tab (the price check, Search):
// Show me runs a sample instead, then flashes the feature in it
// (goto-flash.ts). Read only by the dock's card, so not at startup.
import type { ItemMenuRef } from '../ui/tooltip/item-menu-logic'

export type NewsDemo =
  // A price check of this item (one trade search, as a check is), and the
  // spot in it, data-goto-spot on the element.
  | { check: ItemMenuRef, spot: string }
  // Ctrl+Space with this typed.
  | { search: string }

// A white PoE 2 tablet with its 10 uses (fixture poe2/TabletNormal.txt).
const TABLET_POE2 = `Item Class: Tablet
Rarity: Normal
Irradiated Tablet
--------
Item Level: 65
--------
{ Implicit Modifier }
Adds Irradiated to a Map
10 uses remaining
--------
Can be used in a personal Map Device to add modifiers to a Map.`

// Its tiers match public/data/mod-tiers.json (mod-tip.test.ts checks), or the
// rows show no ladder.
export const MOD_TIERS_ITEM = `Item Class: Body Armours
Rarity: Rare
Doom Shell
Twilight Regalia
--------
Energy Shield: 1050 (augmented)
--------
Item Level: 84
--------
{ Prefix Modifier "Unassailable" (Tier: 2) — Defences, Energy Shield }
96(92-100)% increased Energy Shield
{ Prefix Modifier "Rapturous" (Tier: 2) — Life }
+170(160-174) to maximum Life
{ Suffix Modifier "of Tzteosh" (Tier: 1) — Elemental, Fire, Resistance }
+47(46-48)% to Fire Resistance`

// A corpse as the game copies it.
export const CORPSE_ITEM = `Item Class: Corpses
Rarity: Currency
Perfect Hydra
--------
Item Level: 84
`

// A divination card as the game copies it.
export const DOCTOR_CARD = `Item Class: Divination Cards
Rarity: Divination Card
The Doctor
--------
Stack Size: 1/8
--------
Headhunter
Leather Belt
--------
A mind unfettered, a body freed of shackles.
`

// A white item level 84 Glorious Plate: whites open on Normal on the rarity chip.
const WHITE_PLATE = `Item Class: Body Armours
Rarity: Normal
Glorious Plate
--------
Armour: 776
--------
Requirements:
Level: 68
Str: 191
--------
Item Level: 84`

// PoE 2: Guy's normal Fierce Greathelm, which can be Blood Price.
const FIERCE_GREATHELM = `Item Class: Helmets
Rarity: Normal
Fierce Greathelm
--------
Armour: 128
--------
Item Level: 62`

// Magic rings, one per game (magic-base.ts).
const MAGIC_RING = `Item Class: Rings
Rarity: Magic
Rotund Two-Stone Ring of Tzteosh
--------
Requirements:
Level: 56
--------
Item Level: 84
--------
{ Implicit Modifier — Elemental, Fire, Cold, Resistance }
+14(12-16)% to Fire and Cold Resistances
--------
{ Prefix Modifier "Rotund" (Tier: 3) — Life }
+64(60-69) to maximum Life
{ Suffix Modifier "of Tzteosh" (Tier: 1) — Elemental, Lightning, Resistance }
+46(46-48)% to Lightning Resistance`

// Item pickers (price-check/filters/pickers): a jewel whose worth is which ring or skill it rolled.
const THREAD_OF_HOPE = `Item Class: Jewels
Rarity: Unique
Thread of Hope
Crimson Jewel
--------
Limited to: 1
Radius: Variable
--------
Item Level: 84
--------
{ Unique Modifier }
Only affects Passives in Large Ring
{ Unique Modifier }
Passives in Radius can be Allocated without being connected to your tree
{ Unique Modifier — Elemental, Fire, Cold, Lightning, Resistance }
-17(-20--10)% to all Elemental Resistances
--------
Though it was the end of the line, Willa pressed on...
--------
Place into an allocated Jewel Socket on the Passive Skill Tree. Right click to remove from the Socket.`

const PRISM_POE2 = `Item Class: Jewels
Rarity: Unique
Prism of Belief
Diamond
--------
Item Level: 81
--------
{ Unique Modifier }
+3(1-3) to Level of all Shadow Extraction Skills
--------
Place into an allocated Jewel Socket on the Passive Skill Tree. Right click to remove from the Socket.
--------
Corrupted`

// The 422 div belt listed on 21 Dec 2026 (Topaz x2, Bismuth x2).
const MAGEBLOOD_POE2 = `Item Class: Belts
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
{ Implicit Modifier — Charm }
Has 2(1-2) Charm Slots
--------
{ Unique Modifier }
Legacy of Topaz(Amethyst-Topaz) — Unscalable Value
{ Unique Modifier }
Legacy of Topaz(Amethyst-Topaz) — Unscalable Value
{ Unique Modifier }
Legacy of Bismuth(Amethyst-Topaz) — Unscalable Value
{ Unique Modifier }
Legacy of Bismuth(Amethyst-Topaz) — Unscalable Value
{ Unique Modifier }
All Mage's Legacies have 25(25-50)% increased effect per duplicate Mage's Legacy you have
--------
Rivers of power coursed through their veins.
Now, that power is yours, for good or ill.`

// A PoE 2 unique focus with no sockets: its Sockets box at 0 (fixture poe2/UniqueItem.txt).
const NO_SOCKETS_POE2 = `Item Class: Foci
Rarity: Unique
The Eternal Spark
Crystal Focus
--------
Energy Shield: 44 (augmented)
--------
Requires: Level 26, 43 (augmented) Int
--------
Item Level: 81
--------
{ Unique Modifier — Defences }
56(50-70)% increased Energy Shield
{ Unique Modifier — Mana }
40% increased Mana Regeneration Rate while stationary
{ Unique Modifier — Elemental, Lightning, Resistance }
+26(20-30)% to Lightning Resistance
{ Unique Modifier — Elemental, Lightning, Resistance }
+5% to Maximum Lightning Resistance
{ Unique Modifier — Mana }
40% increased Mana Regeneration Rate`

// A PoE 1 3-link body armour: its Links box at 3, off (fixture items/unique-carcass-jack-foulborn.txt).
const THREE_LINK_CHEST = `Item Class: Body Armours
Rarity: Unique
Foulborn Carcass Jack
Varnished Coat
--------
Evasion Rating: 812 (augmented)
Energy Shield: 168 (augmented)
--------
Requirements:
Level: 62
Dex: 96
Int: 96
--------
Sockets: B-G-B
--------
Item Level: 84
--------
{ Unique Modifier — Defences, Evasion, Energy Shield }
140(120-150)% increased Evasion and Energy Shield
{ Unique Modifier — Life }
+62(50-70) to maximum Life
{ Unique Modifier — Elemental, Fire, Cold, Lightning, Resistance }
+11(9-12)% to all Elemental Resistances
{ Foulborn Unique Modifier — Gem }
Socketed Gems are Supported by Level 20 Intensify
{ Unique Modifier — Damage }
45(40-50)% increased Area Damage
{ Unique Modifier }
Extra gore
--------
"...The discomfort shown by the others is amusing, but none
can deny that my work has made quite the splash..."
- Maligaro's Journal`

const MAGIC_RING_POE2 = `Item Class: Rings
Rarity: Magic
Robust Topaz Ring of Expertise
--------
Requires: Level 30
--------
Item Level: 52
--------
{ Implicit Modifier — Elemental, Lightning, Resistance }
+21(20-30)% to Lightning Resistance
--------
{ Prefix Modifier "Robust" (Tier: 3) — Life }
+96(80-99) to maximum Life
{ Suffix Modifier "of Expertise" (Tier: 3) — Caster, Speed }
16(15-16)% increased Cast Speed`

// An imbued gem (PoE 1): poe.ninja's price on the quick price card. Written
// from the trade site's wording (no real copy seen).
const IMBUED_GEM = `Item Class: Skill Gems
Rarity: Gem
Cyclone
--------
Attack, AoE, Movement, Melee, Channelling, Physical
Level: 20 (Max)
Cost & Reservation Multiplier: 30%
Attack Speed: 400% of base
Attack Damage: 87.5% of base
Quality: +20% (augmented)
--------
Requirements:
Level: 70
Str: 98
Dex: 68
--------
Channel this skill to move towards a targeted location while spinning constantly, attacking nearby enemies.
--------
Supported by Level 1 Fortify
--------
Experience: 1/1
--------
Place into an item socket of the right colour to gain this skill. Right click to remove from a socket.
--------
Corrupted`

// A Scrying Orb (PoE 1): poe.ninja's price for its map area on the quick price card.
const SCRYING_ORB = `Item Class: Stackable Currency
Rarity: Currency
Scrying Orb
--------
Stack Size: 1/10
--------
Map Area: Desert Spring
--------
Right click this item then left click a non-unique Map with a bonus objective to change the area it leads to.`

export const NEWS_DEMOS: Record<string, NewsDemo> = {
  // PoE 1: an imbued gem's and a Scrying Orb's poe.ninja price on the quick price card.
  'price-check-imbued-price': { check: { name: 'Cyclone', text: IMBUED_GEM }, spot: 'ninja-price' },
  'price-check-scrying-orb': { check: { name: 'Scrying Orb', text: SCRYING_ORB }, spot: 'ninja-price' },
  // The level requirement chip, on the same rings.
  'price-check-req-level': { check: { name: 'Two-Stone Ring', rarity: 'magic', base: 'Two-Stone Ring', text: MAGIC_RING }, spot: 'req-level' },
  'price-check-req-level-poe2': { check: { name: 'Topaz Ring', rarity: 'magic', base: 'Topaz Ring', text: MAGIC_RING_POE2 }, spot: 'req-level' },
  // PoE 2: a Mageblood with Topaz and Bismuth twice each: the Mageblood lookup.
  'price-check-mageblood-lookup-poe2': { check: { name: 'Mageblood', text: MAGEBLOOD_POE2 }, spot: 'mageblood-lookup' },
  // A Thread of Hope, and PoE 2's Prism of Belief: the item picker in place of their rows.
  'price-check-item-pickers': { check: { name: 'Thread of Hope', text: THREAD_OF_HOPE }, spot: 'item-picker' },
  'price-check-item-pickers-poe2': { check: { name: 'Prism of Belief', text: PRISM_POE2 }, spot: 'item-picker' },
  // A white base: the rarity chip opens on Normal.
  'price-check-white-base': { check: { name: 'Glorious Plate', text: WHITE_PLATE }, spot: 'rarity-chip' },
  'price-check-white-base-poe2': { check: { name: 'Fierce Greathelm', text: FIERCE_GREATHELM }, spot: 'rarity-chip' },
  // A unique with many sellers: the listings' Listed column.
  'price-check-seller-hover': { check: { name: 'Tabula Rasa', rarity: 'unique' }, spot: 'seller-hover' },
  // A divination card: its full set's reward on the quick price card.
  'price-check-card-set': { check: { name: 'The Doctor', text: DOCTOR_CARD }, spot: 'card-set' },
  // Add a mod's list, on the same rings; a tablet's Uses box.
  'price-check-add-mod-build': { check: { name: 'Two-Stone Ring', rarity: 'magic', base: 'Two-Stone Ring', text: MAGIC_RING }, spot: 'add-mod' },
  'price-check-add-mod-build-poe2': { check: { name: 'Topaz Ring', rarity: 'magic', base: 'Topaz Ring', text: MAGIC_RING_POE2 }, spot: 'add-mod' },
  'price-check-tablet-uses-poe2': { check: { name: 'Irradiated Tablet', text: TABLET_POE2 }, spot: 'uses-box' },
  'search-affix-names': { search: 'dictator bow' },
  'search-trade-max-level': { search: 'trade boots 20 ms max level 30' },
  // A tooltip to pin (Alt), compare and use over the game.
  'tooltip-compare': { search: 'Mageblood' },
  'tooltip-over-game': { search: 'Mageblood' },
  // A Breach unique and its blessed upgrade.
  'price-check-related-upgrades': { check: { name: "Xoph's Inception", rarity: 'unique' }, spot: 'related' },
  'price-check-unique-recipe': { check: { name: 'The Will of Uul-Netol', rarity: 'unique' }, spot: 'related' },
  'div-card-map-chance': { search: 'Strand Map' },
  'search-keys-list': { search: 'keys' },
  // An item with no sockets: the Sockets box (PoE 2), and a 3-link chest's Links box (PoE 1).
  'price-check-socket-box-poe2': { check: { name: 'The Eternal Spark', rarity: 'unique', base: 'Crystal Focus', text: NO_SOCKETS_POE2 }, spot: 'socket-box' },
  'price-check-links-box': { check: { name: 'Foulborn Carcass Jack', rarity: 'unique', base: 'Varnished Coat', text: THREE_LINK_CHEST }, spot: 'links-box' },
  'map-search-box': { search: 'Map' },
  'map-search-box-poe2': { search: 'Waystone (Tier 15)' },
  'map-search-numbers': { search: 'Map' },
  'map-search-numbers-poe2': { search: 'Waystone (Tier 15)' },
  'tablet-search-poe2': { search: 'Expedition Tablet' },
  // Worth knowing lines (worth-knowing.ts).
  'wk-mod-ctrl-click': { check: { name: 'Twilight Regalia', rarity: 'rare', base: 'Twilight Regalia', text: MOD_TIERS_ITEM }, spot: 'mod-tiers' },
  'wk-search-sums': { search: '2 div + 30c' },
  'wk-search-drops': { search: 'awakened enlighten' },
  'wk-search-map-cards': { search: 'dunes map' },
  'wk-search-keys': { search: 'keys' },
  'boss-runs-sevira': { search: 'sevira' },
  'boss-drops-poe2': { search: 'lineage gems' }
}

// Tools with no window of their own to open: a line about one needs a demo,
// or it gets no Show me at all (Guy: show it, or don't offer to).
const WINDOWLESS = new Set(['price-check'])
// Lines about something that only shows once you've used it (your own past
// searches): opening the tool shows nothing new, so no Show me.
// A line about one part of a window without a spot to flash: opening the
// window doesn't point at it (and does nothing when it's already open).
// Alt+F's card needs an item under the mouse, and Craft's own controls an item in Craft. Trades' card needs a buyer.
const NOTHING_TO_SHOW = new Set(['craft-marks', 'craft-omen-hover', 'craft-replace', 'craft-ways', 'craft-crafting-bench', 'craft-harvest', 'craft-drag', 'craft-outcomes', 'craft-catalysts', 'craft-omens', 'poe2-essence-alt-q', 'poe2-atlas-options-alt-q', 'poe2-boss-map-alt-q', 'scrying-ninja-orbs', 'search-recent-queries', 'craft-tip-focus', 'craft-by-hand', 'craft-sockets-tab', 'craft-bench-locks', 'campaign-poe2-acts-5-6', 'trades-price-check'])
// Lines about a whole new tool: opening its window is the show. Any other
// line needs a tab, a spot, a sample or a Settings page (news.test.ts).
export const WHOLE_TOOL = new Set<string>()
// Lines whose spot only exists once you have something of your own: a build
// (its Leveling tab, its tree). With none there is nothing to flash, so no
// Show me until there is. The dock says what it has (`has`).
export type ShowMeNeed = 'build'
export const SHOW_ME_NEEDS: Record<string, ShowMeNeed> = {
  'pob-leveling-gem-view': 'build',
  'pob-poe2-uncut-gems': 'build',
  'pob-poe2-weapon-sets': 'build'
}

// Whether Show me has somewhere real to go: a tab, a sample, the Settings
// page the feature lives on, or the tool's own window. `byName`: a
// sample check can run. `reader`: signed in for the stash reader; without it Net worth shows only its sign-in, which
// is what the net-worth-default line is about. The sample
// checks are PoE 1 items (Tabula Rasa, The Doctor), so the dock passes
// byName false in PoE 2 (this file stays free of app imports: e2e reads it).
// `has`: whether the player has what a SHOW_ME_NEEDS line needs.
export function hasShowMe (n: { id: string, wmType: string, goto?: string, settingsPage?: string }, byName = true, reader = true, has: (need: ShowMeNeed) => boolean = () => true): boolean {
  if (n.wmType === 'woke-net-worth' && !reader && n.id !== 'net-worth-default') return false
  const need = SHOW_ME_NEEDS[n.id]
  if (need && !has(need)) return false
  if (NOTHING_TO_SHOW.has(n.id)) return false
  const demo = NEWS_DEMOS[n.id]
  if (demo) return !('check' in demo) || byName
  if (n.goto || n.settingsPage) return true
  return !WINDOWLESS.has(n.wmType)
}
