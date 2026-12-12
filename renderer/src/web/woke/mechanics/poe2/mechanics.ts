// League mechanics in PoE 2: its own mechanics, priced from poe.ninja's PoE 2
// categories (background/poe2/ninja.ts: Breach, Delirium, Ritual, Expedition,
// Abyss, Fragments), the zones and NPCs PoE 2's Client.txt logs for them, and
// the settings guide. poe.ninja's "Fragments" reads back as PoE 1's Fragment
// type (market/types.ts typeForSlug), so the groups ask for Fragment. Loads as its own chunk, only in PoE 2. Every area id,
// speaker and item name here was checked against a real PoE 2 Client.txt and
// poe.ninja's PoE 2 lists (2026-12-01, Forbidden Rites).
import type { Mechanic } from '../data'
import type { MechanicGuide } from '../guide'

// The Abyss omens, by their game names.
export const ABYSS_OMENS = /^Omen of (Light|Abyssal Echoes|Sinistral Necromancy|Dextral Necromancy|Putrefaction|the Sovereign|the Liege|the Blackblooded)$/

export const POE2_MECHANICS: Mechanic[] = [
  // 1.0's league, Conquerors of Wraeclast: castles, strongholds and points of
  // interest, every one a Conquerors_* area id (data/poe2/areas.json; the same
  // test as poe2/area-rules.ts isLeagueRun, which counts them as runs). First
  // in the list: two of its areas have "Ritual" in their id. Its items are
  // named from the game's own item text (item-text.json); poe.ninja listed
  // none of them at launch (12 Dec 2026), so the groups name no category and
  // fill from whichever one poe.ninja files them under.
  {
    id: 'conquerors',
    label: 'Conquerors',
    short: 'CNQ',
    icon: 'fas fa-chess-rook',
    groups: [
      { label: 'Forgemark metals, hides and gold', match: /^(Crimson|Sanguine|Sovereign) Iron$|^Crimson (Copper|Leather|Silver)$|^(Scarlet|Incurable|Undying) Hide$|^(Vermilion|Auric|Eternal) Gold$|^Raw Bloodstone$/, limit: 16 },
      { label: 'Bloodvials', match: /^Bloodvial of / },
      { label: 'Castles', match: /^Mark of Silas$/ }
    ],
    tips: [
      'Forgemarks swap a modifier you pick; Crimson Copper, Leather and Silver mark one whose tier the Reforging Bench can then raise.',
      'A Mark of Silas puts a Bloodmoon on a castle, draining its garrison power over time.'
    ],
    zone: /^Conquerors_/,
    notDefault: true
  },
  {
    id: 'breach',
    label: 'Breach',
    short: 'BRC',
    icon: 'fas fa-hand-paper',
    groups: [
      { label: 'Catalysts', types: ['Breach'], match: /Catalyst$/, limit: 12 },
      { label: 'Splinters and Breachstones', types: ['Breach', 'Fragment'], match: /^Breach Splinter$|^Breachstone$|^Breachlord Sac$|^Xesht's Reliquary Key$/ }
    ],
    tips: [
      'Refined catalysts are worth many times the plain ones: pick those up first.',
      '300 Breach Splinters make a Breachstone for the Twisted Domain and Xesht.'
    ],
    zone: /Breach/i
  },
  {
    id: 'delirium',
    label: 'Delirium',
    short: 'DLR',
    icon: 'fas fa-cloud',
    groups: [
      { label: 'Liquid emotions', types: ['Delirium'], limit: 12 },
      { label: 'Simulacrum', types: ['Fragment'], match: /^Simulacrum( Splinter)?$/ }
    ],
    tips: [
      'Ancient and Potent emotions are where the value is: the Diluted ones are nearly worthless.',
      '300 Simulacrum Splinters make a Simulacrum.'
    ],
    zone: /Delirium/i
  },
  {
    id: 'ritual',
    label: 'Ritual',
    short: 'RTL',
    icon: 'fas fa-skull',
    groups: [
      { label: 'Omens', types: ['Ritual'], match: /^Omen of /, limit: 12 },
      { label: 'The King in the Mists', types: ['Ritual', 'Fragment'], match: /King$|^Ritualistic Reliquary Key$/ }
    ],
    tips: [
      'Defer cheap rewards so expensive omens show up again on later altars.'
    ],
    zone: /Ritual/i
  },
  {
    id: 'expedition',
    label: 'Expedition',
    short: 'EXP',
    icon: 'fas fa-compass',
    groups: [
      { label: 'Logbooks and sagas', types: ['Expedition'], match: /Logbook|Saga$/ },
      { label: 'Flux', types: ['Expedition'], match: /Flux/, limit: 12 },
      { label: 'Boss key', types: ['Fragment'], match: /^Olroth's Reliquary Key$/ }
    ],
    tips: [
      'Logbooks are worth running or selling: the sagas drop from their bosses.'
    ],
    zone: /Expedition/i
  },
  {
    id: 'abyss',
    label: 'Abyss',
    short: 'ABY',
    icon: 'fas fa-dungeon',
    groups: [
      // poe.ninja files the Abyss omens under Ritual with every other omen:
      // these eight are the game's own Abyss ones (OmenOnAbyss* and
      // OmenOnAnnulRemoveAbyssMod in BaseItemTypes, patch 1.0.0.2).
      { label: 'Omens', types: ['Ritual'], match: ABYSS_OMENS, limit: 12 },
      { label: 'Bones', types: ['Abyss'], match: /Jawbone|Rib|Collarbone|Cranium|Vertebrae/, limit: 12 },
      { label: 'Gazes', types: ['Abyss'], match: /Gaze$/ },
      { label: 'Kulemak', types: ['Fragment'], match: /^Kulemak's Invitation$/ }
    ],
    // The atlas card shows every group (omens, bones, gazes, the key), not
    // only the first.
    glanceAll: true,
    tips: [
      'Omen of Light and the Necromancy omens are the Abyss drops most worth taking.',
      'Preserved and Ancient bones are worth taking; Gnawed ones sell for little.'
    ],
    // Not the Infinite Abyss Hideout (HideoutBlankAbyss), by id or name.
    zone: /^(?!.*Hideout).*Abyss/i
  },
  {
    id: 'ultimatum',
    label: 'Trials',
    short: 'TRL',
    icon: 'fas fa-dungeon',
    groups: [
      { label: 'Trial of Chaos', types: ['Fragment'], match: /Fate$|^The Trialmaster's Reliquary Key$/ },
      { label: 'Trial of the Sekhemas', types: ['Fragment'], match: /Crisis Fragment$|^Azmeri Reliquary Key$|^Twilight Reliquary Key$/ }
    ],
    tips: [
      'Fates open the Trial of Chaos, Crisis fragments the Trial of the Sekhemas: price them before running or selling.'
    ],
    zone: /^Sanctum_|Ultimatum|Trial ?of ?Chaos/i
  }
]

// PoE 2 NPCs that speak in Client.txt when their mechanic is in the area.
export const POE2_NPC_MECHANIC: Record<string, string> = {
  'Strange Voice': 'delirium',
  'The Trialmaster': 'ultimatum',
  'Dannig': 'expedition',
  'Tujen': 'expedition',
  'Rog': 'expedition',
  'Gwennen': 'expedition'
}

// Settings' guide for each PoE 2 mechanic.
export const POE2_GUIDE: Record<string, MechanicGuide> = {
  conquerors: {
    kind: 'zone',
    gets: 'Forgemark metals, hides and gold, Bloodvials and the Mark of Silas, by price.',
    when: ['You enter a Conquerors area: a castle, a stronghold or a point of interest, in the acts or on the Atlas'],
    gap: 'poe.ninja had no prices for the league\'s items at launch: the rows fill in once it lists them.'
  },
  breach: {
    kind: 'zone',
    gets: 'Catalysts ranked by price, plus Breach Splinters, Breachstones and the Xesht key.',
    when: ['You enter a Breach area (the Twisted Domain)']
  },
  delirium: {
    kind: 'zone',
    gets: 'Liquid emotions ranked by price, plus Simulacrum and its splinters.',
    when: ['You enter a Delirium area (the Simulacrum)', 'The Strange Voice speaks in a map']
  },
  ritual: {
    kind: 'boss',
    gets: 'Omens ranked by price, to pick at the altars, plus the King in the Mists fragments.',
    when: ['You enter the Ritual boss area'],
    gap: 'Ritual altars in maps log nothing, so the icon comes up only in the boss area. Open it from the launcher for altars.'
  },
  expedition: {
    kind: 'zone',
    gets: 'Logbooks and sagas, Flux and the Olroth key, by price.',
    when: ['You enter a logbook area', 'Dannig, Tujen, Rog or Gwennen speaks in a map']
  },
  abyss: {
    kind: 'zone',
    gets: 'Abyssal bones and gazes ranked by price, plus Kulemak\'s Invitation.',
    when: ['You enter an Abyss area (the Well of Souls, the Abyssal Depths)']
  },
  ultimatum: {
    kind: 'zone',
    gets: 'Trial of Chaos fates and Trial of the Sekhemas fragments and keys, by price.',
    when: ['You enter the Trial of the Sekhemas', 'The Trialmaster speaks']
  }
}
