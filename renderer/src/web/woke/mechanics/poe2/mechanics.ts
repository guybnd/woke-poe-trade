// League mechanics in PoE 2: its own mechanics, their reward items, the zones
// and NPCs PoE 2's Client.txt logs for them, and the settings guide. Loads as
// its own chunk, only in PoE 2.
//
// Groups match items by their game names only, never by poe.ninja category:
// poe.ninja files rewards wherever it likes (every omen, the Abyss ones and
// Aldur's Saga too, under Ritual; Verisium and the Crests under their own
// Verisium; the keys under Fragments), so a category filter hid them. Every
// name was checked against the 1.0.0.2 game files (BaseItemTypes), and the
// tips against their tables (CurrencyItems' FullStack, DropLevel); the zones
// and speakers against a real PoE 2 Client.txt.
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
  // none of them at launch, so the groups name no category and fill from
  // whichever one poe.ninja files them under.
  {
    id: 'conquerors',
    label: 'Conquerors',
    short: 'CNQ',
    icon: 'fas fa-chess-rook',
    art: 'Sanguine Iron',
    groups: [
      { label: 'Forgemark metals, hides and gold', match: /^(Crimson|Sanguine|Sovereign) Iron$|^Sanguar (Resin|Thread|Oil)$|^(Scarlet|Incurable|Undying) Hide$|^(Vermilion|Auric|Eternal) Gold$|^Raw Bloodstone$/, limit: 16 },
      { label: 'Bloodvials', match: /^Bloodvial of / },
      { label: 'Castles', match: /^Mark of Silas$/ }
    ],
    tips: [
      'Low and high level Forgemarks work differently, so read each one first.',
      'Sometimes you can use several Forgemarks, but only if you apply them all at the same time.',
      'Enemy armies often scale with the army you had in your last battle. Keep yours lean to keep them reasonable.',
      "A bigger army is said to bring bigger hauls from the enemy army's vault."
    ],
    zone: /^Conquerors_/,
    notDefault: true
  },
  {
    id: 'breach',
    label: 'Breach',
    short: 'BRC',
    icon: 'fas fa-hand-paper',
    art: 'Breach Splinter',
    groups: [
      { label: 'Catalysts', match: /^(Refined )?(Adaptive|Carapace|Chayula's|Esh's|Flesh|Necrotic|Neural|Reaver|Sibilant|Skittering|Tul's|Uul-Netol's|Xoph's) Catalyst$/, limit: 16 },
      { label: 'Wombgifts', match: /^(Banded|Lavish|Ornate|Revelatory|Signet) Wombgift$/ },
      { label: 'Splinters, Breachstones and keys', match: /^Breach Splinter$|^((Xoph|Tul|Esh|Uul-Netol|Chayula)'s )?((Charged|Enriched|Pure|Flawless) )?Breachstone$|^Breachlord Sac$|^Xesht's Reliquary Key$/ }
    ],
    tips: [
      "Don't hoard Wombgifts until your tree is well upgraded. Use them to get more upgrades as you go."
    ],
    zone: /Breach/i
  },
  {
    id: 'delirium',
    label: 'Delirium',
    short: 'DLR',
    icon: 'fas fa-cloud',
    art: 'Simulacrum Splinter',
    groups: [
      { label: 'Liquid emotions', match: /^(Ancient )?((Diluted|Concentrated|Potent) )?Liquid (Ire|Guilt|Greed|Paranoia|Envy|Disgust|Despair|Fear|Suffering|Isolation|Contempt|Ferocity|Melancholy)$/, limit: 16 },
      { label: 'Simulacrum and keys', match: /^Simulacrum( Splinter)?$|^Raven's Reflection$|^Tangmazu's Reliquary Key$/ }
    ],
    tips: [
      'Delirium scales up both difficulty and rewards, to as much as 200%.',
      'Diluted and plain emotions drop anywhere. Potent ones need area level 65; Concentrated Fear needs 69, Suffering 73 and Isolation 77.',
      '300 Simulacrum Splinters make a Simulacrum.'
    ],
    zone: /Delirium/i
  },
  {
    id: 'ritual',
    label: 'Ritual',
    short: 'RTL',
    icon: 'fas fa-skull',
    art: 'Petition Splinter',
    groups: [
      { label: 'Omens', match: /^Omen of /, limit: 16 },
      { label: 'The King in the Mists', match: /^An Audience with the King$|^Head of the King$|^Call of the Shadows$|^Petition Splinter$|^Ritualistic Reliquary Key$/ }
    ],
    tips: [
      "Keep enough tribute back when you reroll. You don't want to be the one who can't afford to defer a Mageblood.",
      "Deferred items come back in later maps, and can return several times. If you can't afford to defer one again in the same map, don't worry: it only goes for good after you miss it many times."
    ],
    zone: /Ritual/i
  },
  {
    id: 'expedition',
    label: 'Expedition',
    short: 'EXP',
    icon: 'fas fa-compass',
    art: 'Exotic Coinage',
    groups: [
      { label: 'Logbooks and sagas', match: /^Expedition Logbook$|^(Aldur|Medved|Olroth|Uhtred|Vorana)'s Saga$/ },
      { label: 'Verisium and crests', match: /^((Exceptional|Corrupted|Founders|Mutated|Liquid) )?Verisium$|^(Medved|Vorana|Uhtred|Olroth)'s Crest of the (Circle|Scythe|Chalice|Sun)$/, limit: 12 },
      { label: 'Flux', match: /^(Blazing|Chilling|Crackling|Void|Perfect) Flux$|^Thaumaturgic Flux \(Level \d+\)$/, limit: 12 },
      { label: 'Artifacts', match: /^Exotic Coinage$|^(Black Scythe|Broken Circle|Order|Sun) Artifact$/ },
      { label: 'Boss keys', match: /^Olroth's Reliquary Key$|^The Triskelion Reforged$|^Shattered Triskelion$/ }
    ],
    tips: [
      "A Saga adds a boss encounter to your next logbook. Medved's, Vorana's, Uhtred's and Olroth's each guarantee that one shows up. Aldur's adds special modifiers to its Grand Expedition areas.",
      "To juice a Grand Expedition, collect as many different powerful (purple or gold) runes as you can, then finish on the biggest remnant. If there's one with 8 to 10 runes, save it for last."
    ],
    zone: /Expedition/i
  },
  {
    id: 'abyss',
    label: 'Abyss',
    short: 'ABY',
    icon: 'fas fa-dungeon',
    art: 'Gnawed Jawbone',
    groups: [
      // The game's own Abyss omens (OmenOnAbyss* and OmenOnAnnulRemoveAbyssMod
      // in BaseItemTypes, patch 1.0.0.2); poe.ninja files them under Ritual.
      { label: 'Omens', match: ABYSS_OMENS, limit: 12 },
      { label: 'Bones', match: /^(Gnawed|Preserved|Ancient) (Jawbone|Rib|Collarbone)$|^Preserved (Cranium|Vertebrae)$|^Altered Collarbone$/, limit: 12 },
      { label: 'Gazes', match: /^(Amanamu|Kurgal|Tecrod|Ulaman)'s Gaze$/ },
      { label: 'Kulemak', match: /^Kulemak's Invitation$/ }
    ],
    // The atlas card shows every group (omens, bones, gazes, the key), not
    // only the first.
    glanceAll: true,
    tips: [
      'Abyssal omens mostly drop from the last encounter in the Abyssal Depths. Go to the top left corner and open the chests.',
      'The Abyssal Depths are almost always worth running.'
    ],
    zone: /Abyss/i
  },
  {
    id: 'ultimatum',
    label: 'Trials',
    short: 'TRL',
    icon: 'fas fa-dungeon',
    art: 'Inscribed Ultimatum',
    groups: [
      { label: 'Trial of Chaos', match: /^(Cowardly|Deadly|Victorious) Fate$|^Inscribed Ultimatum$|^The Trialmaster's Reliquary Key$/ },
      // Azmeri and Twilight keys aren't trial rewards (the Azmeri spirits; a
      // drop anywhere): Zarokh's are. Crisis and Calamity fragments open the
      // Burning Monolith: they're on the Citadels card.
      { label: 'Trial of the Sekhemas', match: /^(Djinn|Test of (Cunning|Strength|Time|Will)) Barya$|^Zarokh's Reliquary Key/ }
    ],
    tips: [],
    zone: /^Sanctum_|Ultimatum|Trial ?of ?Chaos/i
  },
  {
    // The Atlas citadels (Copper, Iron, Stone): their bosses drop the Origin
    // pieces for the Tower of Origins (MapUberBoss_Divinity), Guy 12 Dec.
    // The Crisis and Calamity fragments ("Can be placed in a door in The
    // Burning Monolith", MapUberBoss_Monolith) are citadel drops too, Guy 17 Dec.
    id: 'citadels',
    label: 'Citadels',
    short: 'CIT',
    icon: 'fas fa-chess-rook',
    art: 'Origin Core',
    groups: [
      { label: 'Origin fragments', match: /^Origin (Core|Cradle|Spark)$/ },
      { label: 'Burning Monolith', match: /^(Ancient|Faded|Weathered) Crisis Fragment$|^(Primary|Secondary|Tertiary) Calamity Fragment$/ },
      { label: 'Arbiter key', match: /^The Arbiter's Reliquary Key$/ }
    ],
    tips: [
      'Citadel fragments drop more often the higher the waystone drop chance on your waystone. Use the highest you can find.'
    ],
    zone: /^MapUberBoss_(Copper|Iron|Stone)Citadel|^MapUberBoss_(Divinity|Monolith)$/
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
    gets: 'Catalysts and Wombgifts ranked by price, plus Breach Splinters, Breachstones, the Breachlord Sac and the Xesht key.',
    when: ['You enter a Breach area (the Twisted Domain)']
  },
  delirium: {
    kind: 'zone',
    gets: 'Every liquid emotion ranked by price, plus Simulacrum, its splinters, Raven\'s Reflection and the Tangmazu key.',
    when: ['You enter a Delirium area (the Simulacrum)', 'The Strange Voice speaks in a map']
  },
  ritual: {
    kind: 'boss',
    gets: 'Every omen ranked by price, to pick at the altars, plus the King in the Mists fragments and keys.',
    when: ['You enter the Ritual boss area'],
    gap: 'Ritual altars in maps log nothing, so the icon comes up only in the boss area. Open it from All tools for altars.'
  },
  expedition: {
    kind: 'zone',
    gets: 'Logbooks and sagas, Verisium and the Crests, Flux, the vendor artifacts and the boss keys, by price.',
    when: ['You enter a logbook area', 'Dannig, Tujen, Rog or Gwennen speaks in a map']
  },
  abyss: {
    kind: 'zone',
    gets: 'Abyssal bones and gazes ranked by price, plus Kulemak\'s Invitation.',
    when: ['You enter an Abyss area (the Well of Souls, the Abyssal Depths)']
  },
  ultimatum: {
    kind: 'zone',
    gets: 'Trial of Chaos fates and Inscribed Ultimatums, Trial of the Sekhemas Baryas and keys, by price.',
    when: ['You enter the Trial of the Sekhemas', 'The Trialmaster speaks']
  },
  citadels: {
    kind: 'zone',
    gets: 'The Origin Core, Cradle and Spark from the citadel bosses, the Crisis and Calamity fragments for the Burning Monolith, and the Arbiter key, by price.',
    when: ['You enter the Copper, Iron or Stone Citadel, the Tower of Origins or the Burning Monolith']
  }
}
