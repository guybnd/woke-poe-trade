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

// PoE 2: three prefixes and one suffix, so its Suffixes heading offers "2 empty".
// PoE 2: a rare body armour with three sockets and a rune (item chips).
const RUNE_ARMOUR_POE2 = `Item Class: Body Armours
Rarity: Rare
Hate Pelt
Soldier Cuirass
--------
Quality: +20% (augmented)
Armour: 3075 (augmented)
--------
Requires: Level 65, 121 (unmet) Str
--------
Sockets: S S S
--------
Item Level: 80
--------
54% increased Armour, Evasion and Energy Shield (rune)
--------
{ Prefix Modifier "Impenetrable" (Tier: 1) — Defences }
103(101-110)% increased Armour
{ Prefix Modifier "Hardened" (Tier: 1) — Defences }
+70(70-86) to Armour
41(39-42)% increased Armour
{ Prefix Modifier "Unmoving" (Tier: 2) — Defences }
+256(226-256) to Armour (desecrated)
{ Suffix Modifier "of the Titan" (Tier: 1) — Attribute }
+32(31-33) to Strength
{ Suffix Modifier "of Allaying" (Tier: 3) — Physical, Ailment }
48(50-46)% reduced Duration of Bleeding on You
{ Suffix Modifier "of the Essence" (Tier: 1) }
Hits against you have 44(40-50)% reduced Critical Damage Bonus`

const RARE_BOW_POE2 = `Item Class: Bows
Rarity: Rare
Oblivion Strike
Rider Bow
--------
Item Level: 80
--------
{ Prefix Modifier "Shocking" (Tier: 4) — Damage, Elemental, Lightning, Attack }
Adds 5(1-5) to 82(62-89) Lightning Damage
{ Prefix Modifier "Scorching" (Tier: 5) — Damage, Elemental, Fire, Attack }
Adds 27(20-30) to 36(31-46) Fire Damage
{ Prefix Modifier "Icy" (Tier: 8) — Damage, Elemental, Cold, Attack }
Adds 9(6-9) to 13(10-15) Cold Damage
{ Suffix Modifier "of Radiance" (Tier: 1) — Attack }
+57(41-60) to Accuracy Rating
15% increased Light Radius`

// A clean 20/20 Cyclone as the game copies it: the Soul Core chip.
// PoE 2: a unique whose Eternal Screams is at its cap, so its Grants skill section opens ticked.
const SCREAMCATCHER = `Item Class: Staves
Rarity: Unique
Screamcatcher
Roaring Staff
--------
Item Level: 82
--------
Grants Skill: Level 18 Unleash
Grants Skill: Level 18 Eternal Screams (Max Level 18)
--------
88(83-97)% more Spell Damage
`

const CYCLONE_GEM = `Item Class: Skill Gems
Rarity: Gem
Cyclone
--------
Attack, AoE, Movement, Melee, Channelling, Physical
Level: 20 (Max)
Cost: 7 Mana
Attack Speed: 400% of base
Attack Damage: 77% of base
Quality: +20% (augmented)
--------
Requirements:
Level: 70
Str: 98
Dex: 155
--------
Channel this skill to move towards a targeted location while spinning, building up stages while attacking enemies in an area around you.
--------
Experience: 1/1
--------
Place into an item socket of the right colour to gain this skill. Right click to remove from a socket.`

// A corpse as the game copies it.
export const CORPSE_ITEM = `Item Class: Corpses
Rarity: Currency
Perfect Hydra
--------
Item Level: 84
`

// A captured beast with the Blood Altar keep mod, as the game copies it.
export const HELLION_BEAST = `Item Class: Stackable Currency
Rarity: Rare
Grimscalp
Wild Hellion Alpha
--------
Genus: Hellions
Group: Felines
Family: The Wilds
--------
Item Level: 83
--------
Farric Presence
Extra Life
20% chance not to be consumed when sacrificed at the Blood Altar
--------
Right-click to add this to your bestiary.
`

// PoE 1 Inscribed Ultimatum and Chronicle of Atzoatl copies (testing/fixtures/items).
const ULTIMATUM_ITEM = `Item Class: Misc Map Items
Rarity: Currency
Inscribed Ultimatum
--------
Challenge: Protect the Altar
Area Level: 83
Requires Sacrifice: Eclipse Solaris
Reward: Jorrhast's Blacksteel
--------
Ruin III
Hindering Flasks
`
const CHRONICLE_ITEM = `Item Class: Misc Map Items
Rarity: Normal
Chronicle of Atzoatl
--------
Area Level: 83
--------
Item Level: 83
--------
Open Rooms:
Locus of Corruption (Tier 3)
Apex of Atzoatl
Doryani's Institute (Tier 3)
Obstructed Rooms:
Tombs
`

// An exceptional support at its top level, as the game copies it: its corruption target, level 4.
export const ENLIGHTEN_GEM = `Item Class: Support Gems
Rarity: Gem
Enlighten Support
--------
Support, Exceptional
Level: 3 (Max)
Cost & Reservation Multiplier: 100%
--------
Requirements:
Level: 60
--------
Supports any skill gem. Once this gem reaches level 2 or above, will apply a mana multiplier to supported gems. Cannot support triggered skills.
--------
Experience: 1/1
--------
This is a Support Gem. It does not grant a bonus to your character, but to skills in sockets connected to it. Place into an item socket connected to a socket containing the Skill Gem you wish to augment. Right click to remove from a socket.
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

// A rare Heavy Belt: the uniques it can become (Mageblood first).
const HEAVY_BELT = `Item Class: Belts
Rarity: Rare
Kraken Lock
Heavy Belt
--------
Item Level: 84
--------
+30(25-35) to Strength (implicit)
--------
+80(70-79) to maximum Life
+21(18-23)% to Fire Resistance`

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
// The 422 div belt listed on 21 Dec 2026 (Topaz x2, Bismuth x2).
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
  'price-check-magic-base': { check: { name: 'Two-Stone Ring', rarity: 'magic', base: 'Two-Stone Ring', text: MAGIC_RING }, spot: 'magic-base' },
  'price-check-magic-base-poe2': { check: { name: 'Topaz Ring', rarity: 'magic', base: 'Topaz Ring', text: MAGIC_RING_POE2 }, spot: 'magic-base' },
  // The level requirement chip, on the same rings.
  'price-check-req-level': { check: { name: 'Two-Stone Ring', rarity: 'magic', base: 'Two-Stone Ring', text: MAGIC_RING }, spot: 'req-level' },
  'price-check-req-level-poe2': { check: { name: 'Topaz Ring', rarity: 'magic', base: 'Topaz Ring', text: MAGIC_RING_POE2 }, spot: 'req-level' },
  // PoE 2: a Mageblood with Topaz and Bismuth twice each: the Mageblood lookup.
  'price-check-mageblood-lookup-poe2': { check: { name: 'Mageblood', text: MAGEBLOOD_POE2 }, spot: 'mageblood-lookup' },
  // A Thread of Hope, and PoE 2's Prism of Belief: the item picker in place of their rows.
  'price-check-item-pickers': { check: { name: 'Thread of Hope', text: THREAD_OF_HOPE }, spot: 'item-picker' },
  'price-check-item-pickers-poe2': { check: { name: 'Prism of Belief', text: PRISM_POE2 }, spot: 'item-picker' },
  // A gear base: the uniques it can become, priced, in the side list.
  'price-check-base-uniques': { check: { name: 'Heavy Belt', text: HEAVY_BELT }, spot: 'related' },
  'price-check-base-uniques-poe2': { check: { name: 'Fierce Greathelm', text: FIERCE_GREATHELM }, spot: 'related' },
  // A white base: the rarity chip opens on Normal.
  'price-check-white-base': { check: { name: 'Glorious Plate', text: WHITE_PLATE }, spot: 'rarity-chip' },
  'price-check-white-base-poe2': { check: { name: 'Fierce Greathelm', text: FIERCE_GREATHELM }, spot: 'rarity-chip' },
  // A unique with many sellers: the listings' Listed column.
  'price-check-seller-hover': { check: { name: 'Tabula Rasa', rarity: 'unique' }, spot: 'seller-hover' },
  'price-check-seller-marks': { check: { name: 'Tabula Rasa', rarity: 'unique' }, spot: 'seller-hover' },
  // The same: poe.ninja's mark on the name line, which opens the chart.
  'price-check-one-row-chart': { check: { name: 'Tabula Rasa', rarity: 'unique' }, spot: 'price-chart' },
  // A divination card: its full set's reward on the quick price card.
  'price-check-card-set': { check: { name: 'The Doctor', text: DOCTOR_CARD }, spot: 'card-set' },
  // A gem: its price and corruption targets on the quick price card.
  'price-check-gem-targets': { check: { name: 'Enlighten Support', text: ENLIGHTEN_GEM }, spot: 'gem-targets' },
  // A clean skill gem: which Soul Core pays on it, on the quick price card.
  'price-check-imbue': { check: { name: 'Cyclone', text: CYCLONE_GEM }, spot: 'imbue' },
  // A PoE 2 unique's granted skills, by level, in their own section.
  'price-check-skill-level-poe2': { check: { name: 'Screamcatcher', text: SCREAMCATCHER }, spot: 'skill-fold' },
  // A corpse: the quick price card (the window when poe.ninja has no row).
  // A beast with the keep mod: its chance on the Blood Altar panel.
  'price-check-beast-keep': { check: { name: 'Wild Hellion Alpha', text: HELLION_BEAST }, spot: 'beast-keep' },
  // PoE 1: an Inscribed Ultimatum's deal, and a Chronicle's rooms.
  'price-check-ultimatum-deal': { check: { name: 'Inscribed Ultimatum', text: ULTIMATUM_ITEM }, spot: 'ultimatum-deal' },
  'price-check-temple-rooms': { check: { name: 'Chronicle of Atzoatl', text: CHRONICLE_ITEM }, spot: 'temple-rooms' },
  // PoE 2: every uncut gem by level, priced.
  'search-gemling-quality-poe2': { search: 'Incendiary Shot' },
  'search-gem-uncut-chip-poe2': { search: 'Magnified Area I' },
  // A tooltip with keywords to pin (Alt) and hover: a PoE 1 unique with
  // Onslaught, a PoE 2 gem with tabs.
  'tooltip-inspect': { search: "Kongor's Undying Rage" },
  'tooltip-inspect-poe2': { search: 'Earthshatter' },
  'tooltip-drag-keep': { search: 'Mageblood' },
  'tooltip-compare': { search: 'Mageblood' },
  'tooltip-over-game': { search: 'Mageblood' },
  // Coloured words and an essence's gear groups as tags (Guy's tooltip colour picks).
  'tooltip-word-colours': { search: 'Deafening Essence of Greed' },
  'tooltip-word-colours-poe2': { search: 'Perfect Essence of Flames' },
  // A Breach unique and its blessed upgrade.
  'price-check-related-upgrades': { check: { name: "Xoph's Inception", rarity: 'unique' }, spot: 'related' },
  // A unique with two Foulborn kinds and a Vestigial mod.
  // A unique: its drop tier (and its loot filter tier, with a filter loaded) heads the side list.
  // A unique poe.ninja prices by links and Foulborn: what each version is worth against a plain one.
  'price-check-unique-premiums': { check: { name: 'Carcass Jack', rarity: 'unique' }, spot: 'unique-premiums' },
  'price-check-unique-recipe': { check: { name: 'The Will of Uul-Netol', rarity: 'unique' }, spot: 'related' },
  'div-card-map-chance': { search: 'Strand Map' },
  // The uniques an unidentified Gold Ring can be.
  // PoE 2: the Currency Exchange flips worth a look.
  // A rolled jewel, unidentified: the unid price card (nothing searched until a click).
  'search-keys-list': { search: 'keys' },
  // PoE 2: this league's atlas progress from the map log.
  // Uniques with a mod: priced rows, Goldwyrm's Vestigial line among them.
  'search-unique-mods': { search: 'item rarity' },
  // PoE 2: every Trial of Chaos modifier with its danger.
  // Quest items, both games (quest-items.ts): "quest" lists them.
  'search-quest-items': { search: 'quest book' },
  // PoE 2: a base whose tooltip shows its evasion, drop level, best tiers and Elevore.
  'search-base-tips-poe2': { search: 'hunter hood' },
  // A kind word filters: the heading says Vestigial.
  // Ctrl+Space's new lists (news/search-ideas.ts).
  'search-unique-lists': { search: 'unique crossbow' },
  'search-chase-budget': { search: 'chase weapons' },
  'search-bases-mods': { search: 'ring mods' },
  'search-skill-lists': { search: 'bow skills' },
  'search-stat-sources': { search: 'movement speed' },
  'search-keywords': { search: 'onslaught' },
  'search-trade-words': { search: 'trade ring 70 life 30 fire res' },
  'search-passive-lists': { search: 'keystones' },
  'search-charms-poe2': { search: 'charms' },
  'search-quality': { search: 'quality ring' },
  'search-regex-words': { search: 'regex movement speed 25' },
  // Ctrl+Space's quick answers, round 2 (news/search-ideas-b.ts).
  'search-weapon-dps': { search: 'dps 45-87 1.5' },
  'search-xp-penalty': { search: 'xp 92 t16' },
  'search-price-history': { search: 'divine orb history' },
  'search-compare': { search: 'mageblood vs headhunter' },
  // The amulet notables with life, cheapest oils first.
  'search-anoint-oil-cost': { search: 'anoint life' },
  // PoE 2: the amulet notables with life, cheapest emotions first ("instill" alone finds a unique first).
  // PoE 2: what each socketable gives in boots, priced.
  // PoE 2: every omen by the craft it changes (no item answers for this one).
  'search-gem-levels-poe2': { search: 'fireball' },
  'search-gem-tip-poe2': { search: 'viper strike' },
  'search-affix-tiers-poe2': { search: 'viper cap' },
  'search-map-cards-poe2': { search: 'burial bog' },
  'search-essences-poe2': { search: 'life boots' },
  'search-vaal-outcomes-poe2': { search: 'vaal boots' },
  'search-waystone-dangers-poe2': { search: 'dangerous waystone mods' },
  'search-poe2-league-day': { search: 'league' },
  // Boss runs' new PoE 2 bosses, as Ctrl+Space's boss card shows them.
  'boss-runs-poe2-more-bosses': { search: 'atziri' },
  'search-things-to-try-poe2': { search: '?' },
  // Entangle's level table: named columns, the fissure limit lit where it steps.
  'search-gem-level-names-poe2': { search: 'entangle' },
  'search-gem-attributes-poe2': { search: 'entangle' },
  // A base with no saved price: its Price check button leads.
  // A rare: the roll strip's Base step prices it as its base.
  // A rare with room on both sides: the "1 empty" chip in its Prefixes heading.
  'price-check-affix-sides': { check: { name: 'Twilight Regalia', rarity: 'rare', base: 'Twilight Regalia', text: MOD_TIERS_ITEM }, spot: 'empty-chip' },
  // PoE 2: a bow with its prefixes full and two suffixes open.
  'price-check-affix-sides-poe2': { check: { name: 'Rider Bow', rarity: 'rare', base: 'Rider Bow', text: RARE_BOW_POE2 }, spot: 'empty-chip' },
  // PoE 2: its sockets and rune as chips beside the armour number.
  // An item with no sockets: the Sockets box (PoE 2), and a 3-link chest's Links box (PoE 1).
  'price-check-socket-box-poe2': { check: { name: 'The Eternal Spark', rarity: 'unique', base: 'Crystal Focus', text: NO_SOCKETS_POE2 }, spot: 'socket-box' },
  'price-check-links-box': { check: { name: 'Foulborn Carcass Jack', rarity: 'unique', base: 'Varnished Coat', text: THREE_LINK_CHEST }, spot: 'links-box' },
  'price-check-item-chips-poe2': { check: { name: 'Soldier Cuirass', rarity: 'rare', base: 'Soldier Cuirass', text: RUNE_ARMOUR_POE2 }, spot: 'item-chips' },
  // The same armour: its Greater Iron Rune chip, which right-click Exclude it leaves out.
  'price-check-augment-lines': { check: { name: 'Soldier Cuirass', rarity: 'rare', base: 'Soldier Cuirass', text: RUNE_ARMOUR_POE2 }, spot: 'item-chips' },
  // A rare: the Added line under its mods, with "+ group" for Count, Not, Weighted sum.
  'price-check-added-groups': { check: { name: 'Twilight Regalia', rarity: 'rare', base: 'Twilight Regalia', text: MOD_TIERS_ITEM }, spot: 'add-mod' },
  // Worth knowing lines (worth-knowing.ts).
  'wk-mod-ctrl-click': { check: { name: 'Twilight Regalia', rarity: 'rare', base: 'Twilight Regalia', text: MOD_TIERS_ITEM }, spot: 'mod-tiers' },
  // PoE 2: tablet and waystone mods for more rarity.
  'wk-search-sums': { search: '2 div + 30c' },
  'wk-search-drops': { search: 'awakened enlighten' },
  'wk-search-map-cards': { search: 'dunes map' },
  'wk-search-keys': { search: 'keys' }
}

// Tools with no window of their own to open: a line about one needs a demo,
// or it gets no Show me at all (Guy: show it, or don't offer to).
const WINDOWLESS = new Set(['price-check'])
// Lines about something that only shows once you've used it (your own past
// searches): opening the tool shows nothing new, so no Show me.
// Type-to-search and the item strip's More start from your own keys and items.
// A line about one part of a window without a spot to flash: opening the
// window doesn't point at it (and does nothing when it's already open).
// Alt+F's card needs an item under the mouse; a NeverSink update needs a new release.
const NOTHING_TO_SHOW = new Set(['scrying-ninja-orbs', 'search-recent-queries', 'search-recent-save', 'search-type-to-open', 'item-menu-more', 'pob-filter-poe2', 'loot-filter-poe2-altf-why', 'loot-filter-poe2-altf-rank', 'loot-filter-poe2-altf-keys', 'loot-filter-poe2-ns-auto', 'loot-filter-altf-try-unid', 'craft-simulate', 'craft-runes-bones', 'craft-slam', 'craft-divine', 'craft-edit-mods', 'craft-uniques', 'craft-special-corruption', 'craft-from-price-check', 'craft-from-search', 'craft-forgemarks', 'craft-essence-groups', 'craft-stacked-lists', 'craft-rune-pools', 'craft-item-setup', 'craft-roll-bars', 'craft-quality', 'craft-essence-grid', 'craft-log', 'craft-row-remove-mod', 'craft-jewels', 'craft-liquid-emotions', 'craft-anoint', 'craft-alloys', 'craft-genesis', 'craft-tip-focus', 'craft-bench-locks'])
// Lines about a whole new tool: opening its window is the show. Any other
// line needs a tab, a spot, a sample or a Settings page (news.test.ts).
export const WHOLE_TOOL = new Set(['watchers-eye-finder', 'soul-cores-tool', 'craft-tool', 'runeshape-scan-tool'])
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
// page the feature lives on, or the tool's own window. `byName`: the client
// can price check by name (English), which a sample check needs. `reader`: the
// stash reader is on; without it Net worth has nothing to show. The sample
// checks are PoE 1 items (Tabula Rasa, The Doctor), so the dock passes
// byName false in PoE 2 (this file stays free of app imports: e2e reads it).
// `has`: whether the player has what a SHOW_ME_NEEDS line needs.
export function hasShowMe (n: { id: string, wmType: string, goto?: string, settingsPage?: string }, byName = true, reader = true, has: (need: ShowMeNeed) => boolean = () => true): boolean {
  if (n.wmType === 'woke-net-worth' && !reader) return false
  const need = SHOW_ME_NEEDS[n.id]
  if (need && !has(need)) return false
  if (NOTHING_TO_SHOW.has(n.id)) return false
  const demo = NEWS_DEMOS[n.id]
  if (demo) return !('check' in demo) || byName
  if (n.goto || n.settingsPage) return true
  return !WINDOWLESS.has(n.wmType)
}
