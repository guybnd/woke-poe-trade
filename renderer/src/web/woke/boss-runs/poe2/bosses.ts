// Boss runs in PoE 2 (WOKEPOET-729 brief 20): PoE 2's pinnacle bosses as
// Boss runs entries. Loaded with import() in PoE 2 only, like every poe2/
// folder, so PoE 1's startup JS never carries it.
//
// - Arenas: the area ids Client.txt logs (data/poe2/areas.json, PR 1228).
// - Drops: every unique poe2wiki says drops from the boss
//   (data/poe2/uniques.json `from`, PR 1239), plus its Reliquary Key.
// - Entry: the fragment the fight takes, where it's known. Unknown entries
//   keep profit hidden until you count the entry as free.
// - Chances: none are public. Until you log kills, one unique a kill is
//   spread evenly over the boss's list, marked as an estimate.
import type { Poe2Uniques } from '@/assets/data/poe2/wiki'
import { GAME_PROFILES } from '../../game-profile'
import type { Boss, BossDrop, BossEntry } from '../bosses'

export interface Poe2PinnacleSpec {
  id: string
  // The boss's name as poe2wiki (bosses.json) has it.
  name: string
  // Client.txt area ids of its arena.
  areas: string[]
  // null: the entry isn't known yet.
  entry: BossEntry[] | null
  runSeconds: number
  // Other drops than its uniques (no chance known).
  extra?: string[]
  // false: the wiki doesn't place the boss in this arena (matched by hand).
  wikiArena?: false
  // false: poe2wiki's boss table has no row for it yet (named as poe2db or
  // the wiki's unique drop lists name it).
  wikiBoss?: false
  // The arena is also a campaign or league area below this level: the boss
  // is only there from this area level up.
  minLevel?: number
}

export const POE2_PINNACLES: Poe2PinnacleSpec[] = [
  {
    id: 'poe2-arbiter-of-ash',
    name: 'The Arbiter of Ash',
    areas: ['MapUberBoss_Monolith'],
    entry: [{ name: 'Ancient Crisis Fragment', qty: 1 }, { name: 'Faded Crisis Fragment', qty: 1 }, { name: 'Weathered Crisis Fragment', qty: 1 }],
    runSeconds: 180,
    extra: ["The Arbiter's Reliquary Key"]
  },
  {
    id: 'poe2-xesht',
    name: 'Xesht, We That Are One',
    areas: ['BreachDomain_01'],
    entry: [{ name: 'Breachstone', qty: 1 }],
    runSeconds: 180,
    extra: ["Xesht's Reliquary Key"]
  },
  {
    id: 'poe2-king-in-the-mists',
    name: 'The King in the Mists',
    areas: ['RitualLeagueBoss'],
    entry: [{ name: 'An Audience with the King', qty: 1 }],
    runSeconds: 180
  },
  {
    id: 'poe2-kulemak',
    name: 'Vessel of Kulemak',
    areas: ['Abyss_Pinnacle'],
    entry: [{ name: "Kulemak's Invitation", qty: 1 }],
    runSeconds: 240
  },
  // Entries below are from the game's own item text (data/poe2/item-text.json):
  // "Bring to the apex of the Tower of Origins", "Travel to the Ruins of
  // Kingsmarch ... the Fallen Star where this item can be used", "Attach five
  // of this item to the effigy in Caer Tarth", "Bring this to the Mirror in the
  // Withered Willow".
  { id: 'poe2-arbiter-of-divinity', name: 'The Arbiter of Divinity', areas: ['MapUberBoss_Divinity'], entry: [{ name: 'Origin Core', qty: 1 }], runSeconds: 240 },
  { id: 'poe2-aberration', name: 'The Aberration', areas: ['MapUberBoss_FallenStar'], entry: [{ name: 'The Triskelion Reforged', qty: 1 }], runSeconds: 240 },
  { id: 'poe2-bodach', name: 'The Bodach', areas: ['MapUberBoss_Ritual'], entry: [{ name: 'Call of the Shadows', qty: 5 }], runSeconds: 240 },
  // The Conquerors of Wraeclast pinnacle: "Can be placed in the mouth of the
  // Bloodbound Guardians in the Sanguar Sanctuary". The wiki has no area id for it.
  { id: 'poe2-sevira', name: 'Sevira, Sovereign of Silas', areas: ['Conquerors_Castle_Vampire_Arena'], entry: [{ name: "Sevira's First Signet", qty: 1 }, { name: "Sevira's Second Signet", qty: 1 }, { name: "Sevira's Third Signet", qty: 1 }], runSeconds: 240, wikiArena: false },
  // The Delirium pinnacle, The Withered Willow. The wiki gives the boss no
  // area id ("The Withered Hollow"), so the arena is matched by hand: the
  // Delirium uniques it drops (Split Personality and the rest).
  { id: 'poe2-raven-trickster', name: 'The Raven Trickster', areas: ['MapUberBoss_Delirium'], entry: [{ name: "Raven's Reflection", qty: 1 }], runSeconds: 240, wikiArena: false },
  // Atziri is fought in Atziri's Temple (IncursionTemple), but so is every
  // temple run: Guy's Client.txt has it at levels 44-81 many times. Until
  // something in the log tells her fight apart, no arena: no card by itself.
  // How the fight is entered isn't published.
  { id: 'poe2-atziri', name: 'Atziri, the Red Queen', areas: [], entry: null, runSeconds: 240 },
  // Fought at the end of the Trial of Chaos: a Fate in the door ("Can be placed
  // in the door at the end of the Trial of Chaos to challenge the
  // Trialmaster"). Any of three Fates does it, so no one entry. The Trial of
  // Chaos is Act 3's too (level 38): the card comes up from map level only.
  { id: 'poe2-trialmaster', name: 'The Trialmaster', areas: ['G3_10'], minLevel: 65, entry: null, runSeconds: 600, extra: ["The Trialmaster's Reliquary Key"] },
  // Olroth's Saga: "your next Logbook guarantees an Olroth encounter", on
  // the Obscure Island (Client.txt: ExpeditionSubArea_OlrothBoss, level 79).
  {
    id: 'poe2-olroth',
    name: 'Olroth, Origin of the Fall',
    areas: ['ExpeditionSubArea_OlrothBoss'],
    entry: [{ name: 'Expedition Logbook', qty: 1 }, { name: "Olroth's Saga", qty: 1 }],
    runSeconds: 600,
    extra: ["Olroth's Reliquary Key"]
  },
  // Zarokh, the Eternal: poe2wiki lists his uniques but no arena or entry yet.
  { id: 'poe2-zarokh', name: 'Zarokh, the Eternal', areas: [], entry: null, runSeconds: 600, wikiBoss: false },
  // Citadels: found on the Atlas and run with a waystone (tier 15, the Jade
  // Isles tier 6), which poe.ninja doesn't price. The wiki lists no uniques
  // from them: kills you log fill the list.
  // The *_Quest ids are the same fights on the Atlas quest (Client.txt: level 74).
  { id: 'poe2-geonor', name: 'Count Geonor', areas: ['MapUberBoss_IronCitadel', 'MapUberBoss_IronCitadel_Quest'], entry: null, runSeconds: 300 },
  { id: 'poe2-jamanra', name: 'Jamanra, the Abomination', areas: ['MapUberBoss_CopperCitadel', 'MapUberBoss_CopperCitadel_Quest'], entry: null, runSeconds: 300, wikiBoss: false, wikiArena: false },
  { id: 'poe2-doryani', name: 'Doryani, Royal Thaumaturge', areas: ['MapUberBoss_StoneCitadel', 'MapUberBoss_StoneCitadel_Quest'], entry: null, runSeconds: 300 },
  { id: 'poe2-manoki', name: 'Manoki, the Chosen', areas: ['MapUberBoss_JadeCitadel'], entry: null, runSeconds: 300 },
  // The Abyss bosses, in their own arenas. No entry or uniques published.
  { id: 'poe2-tasgul', name: 'Tasgul, Swallower of Light', areas: ['Abyss_Boss1'], entry: null, runSeconds: 240 },
  { id: 'poe2-vandroth', name: 'Vandroth, Blackblooded Enslaver', areas: ['Abyss_Boss2'], entry: null, runSeconds: 240 }
]

export const POE2_ESTIMATE_LABEL = 'one unique a kill, split evenly over its list (a guess: no public rates)'

const wikiUrl = (name: string) => GAME_PROFILES.poe2.wiki + encodeURIComponent(name.replace(/ /g, '_'))

// The uniques poe2wiki says drop from this boss, in name order. Removed and
// never-dropping ones are left out.
export function uniquesFrom (uniques: Poe2Uniques, boss: string): string[] {
  return Object.entries(uniques.file.uniques)
    .filter(([, u]) => !u.removed && !u.noDrop && u.from?.includes(boss))
    .map(([name]) => name)
    .sort()
}

export function buildPoe2Bosses (uniques: Poe2Uniques): Boss[] {
  return POE2_PINNACLES.map(spec => {
    const names = uniquesFrom(uniques, spec.name)
    const drops: BossDrop[] = [
      ...names.map(name => ({ name, chance: null })),
      ...(spec.extra ?? []).map(name => ({ name, chance: null }))
    ]
    const estimates: Record<string, number> = {}
    for (const name of names) estimates[name] = 100 / names.length
    return {
      id: spec.id,
      name: spec.name,
      tier: 'pinnacle' as const,
      entry: spec.entry ?? [],
      ...(spec.entry ? {} : { entryUnknown: true as const }),
      ...(spec.areas.length ? {} : { arenaUnknown: true as const }),
      runSeconds: spec.runSeconds,
      drops,
      source: {
        label: 'poe2wiki drop list, no rates yet',
        url: wikiUrl(spec.name),
        kills: null
      },
      ...(names.length ? { estimates, estimateSource: { label: POE2_ESTIMATE_LABEL, url: wikiUrl(spec.name) } } : {})
    }
  })
}

// The bosses that can be in this area at this level (the arena card).
export function poe2BossesHere (areaId: string, areaLevel: number | null, specs = POE2_PINNACLES): string[] {
  return specs.filter(s => s.areas.includes(areaId) && (s.minLevel == null || (areaLevel ?? 0) >= s.minLevel)).map(s => s.id)
}

// Boss ids by arena area id.
export function poe2ArenaIndex (specs = POE2_PINNACLES): Map<string, string[]> {
  const out = new Map<string, string[]>()
  for (const s of specs) {
    for (const a of s.areas) out.set(a, [...(out.get(a) ?? []), s.id])
  }
  return out
}
