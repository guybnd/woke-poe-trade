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
//   spread evenly over the boss's list (pick A), marked as an estimate.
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
  { id: 'poe2-arbiter-of-divinity', name: 'The Arbiter of Divinity', areas: ['MapUberBoss_Divinity'], entry: null, runSeconds: 240 },
  { id: 'poe2-aberration', name: 'The Aberration', areas: ['MapUberBoss_FallenStar'], entry: null, runSeconds: 240 },
  { id: 'poe2-bodach', name: 'The Bodach', areas: ['MapUberBoss_Ritual'], entry: null, runSeconds: 240 },
  // The Delirium pinnacle, The Withered Willow. The wiki gives the boss no
  // area id ("The Withered Hollow"), so the arena is matched by hand: the
  // Delirium uniques it drops (Split Personality and the rest).
  { id: 'poe2-raven-trickster', name: 'The Raven Trickster', areas: ['MapUberBoss_Delirium'], entry: null, runSeconds: 240, wikiArena: false }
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

// Boss ids by arena area id.
export function poe2ArenaIndex (specs = POE2_PINNACLES): Map<string, string[]> {
  const out = new Map<string, string[]>()
  for (const s of specs) {
    for (const a of s.areas) out.set(a, [...(out.get(a) ?? []), s.id])
  }
  return out
}
