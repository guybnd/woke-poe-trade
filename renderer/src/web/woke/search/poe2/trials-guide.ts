// Trial guide in PoE 2's Ctrl+Space: the Trial of Chaos modifiers a round can
// offer, each tier rated, and the Trial of the Sekhemas afflictions. An
// Inscribed Ultimatum carries no modifiers: the trial offers three each round,
// so a player looks up the ones on screen here ("drought", "reduced
// resistances"). Data: data/poe2/trials.json (scripts/build-poe2-trials.mjs).
// Plain functions, so they test without the app; trials.ts is the provider.
import { matchRank } from '../search'
import type { Lookup, LookupCard, LookupTableRow } from '../lookups/types'

export interface ChaosMod { name: string, family: string, tier: number, text: string }
export interface Affliction { name: string, major: boolean, text: string }
export interface TrialsFile { chaos: ChaosMod[], afflictions: Affliction[] }

export type Danger = 'Deadly' | 'Care' | 'Mild' | 'Trade-off'
// What a player can rate a modifier or an affliction (Map mods, Trials tab).
// Wagers keep 'Trade-off': they are no danger to rate.
export type TrialRating = Exclude<Danger, 'Trade-off'>
export const TRIAL_RATINGS: readonly TrialRating[] = ['Mild', 'Care', 'Deadly']
// The player's own ratings by key (chaosKey / sekhemasKey); undefined = none.
export type TrialRatingOf = (key: string) => TrialRating | undefined
export const chaosKey = (family: string) => `chaos:${family}`
export const sekhemasKey = (name: string) => `sekhemas:${name}`
export const isWager = (family: string) => family.startsWith('Wager')
// A saved ratings record as a lookup: a value a hand-edited config got wrong
// counts as no rating.
export function trialRatingOf (ratings: Readonly<Record<string, unknown>> | null | undefined): TrialRatingOf {
  return (key) => {
    const r = ratings?.[key]
    return (TRIAL_RATINGS as readonly unknown[]).includes(r) ? r as TrialRating : undefined
  }
}
// The ratings after a pick. A pick is kept even when it equals the computed
// rating (that's the top tier's, and a saved one covers every tier, so Deadly
// on every tier needs saving too); picking the saved one again clears it, back
// to the computed rating.
export function withTrialRating (ratings: Readonly<Record<string, TrialRating>>, key: string, rating: TrialRating): Record<string, TrialRating> {
  const next = Object.fromEntries(Object.entries(ratings).filter(([k]) => k !== key))
  if (ratings[key] !== rating) next[key] = rating
  return next
}

// Families that can end a run at their top tier whatever the build: you
// can't act, can't hurt them, or take more damage the longer you stay.
const RUN_ENDERS = new Set(['Escalating Damage Taken', 'Occasional Impotence', 'Blood Mist', 'Stalking Shade', 'Reduced Resistances', 'Reduced Recovery', 'Damaged Defences'])
// Families that only make monsters tougher or slower to kill: a nuisance.
const NUISANCE = new Set(['Resistant Monsters', 'Shielding Monsters', 'Unstoppable Monsters', 'Prismatic Monsters', 'Random Projectiles', 'Volatile Fiends', 'Drought'])
// Rated by where a tier sits in its own family (a family can stop at tier
// 2 or 3), then by what the family does. Wagers trade rewards for danger.
export function chaosDanger (m: Pick<ChaosMod, 'family' | 'tier'>, top = 5): Danger {
  if (isWager(m.family)) return 'Trade-off'
  const atTop = m.tier >= top
  const upper = m.tier * 2 > top
  if (RUN_ENDERS.has(m.family)) return atTop || upper ? 'Deadly' : 'Care'
  if (NUISANCE.has(m.family)) return atTop ? 'Care' : 'Mild'
  return atTop ? 'Deadly' : upper ? 'Care' : 'Mild'
}

// Afflictions by what they do to you, not only Major or Minor: the ones that
// hit hard or take Honour away are deadly; the ones that only cost you
// rewards or information are a nuisance.
const AFFLICTION_DEADLY = new Set(['Corrosive Concoction', 'Chiselled Stone', 'Ghastly Scythe', 'Branded Balbalakh', 'Death Toll', 'Deadly Snare', 'Honed Claws', 'Hungry Fangs', 'Haemorrhage', 'Dishonoured Tattoo', 'Weakened Flesh'])
const AFFLICTION_MILD = new Set(["Tradition's Demand", 'Season of Famine', 'Trade Tariff', 'Tattered Blindfold', 'Veiled Sight', 'Costly Aid', 'Gate Toll', 'Golden Smoke', 'Purple Smoke'])
export function afflictionDanger (a: Pick<Affliction, 'name' | 'major'>): Danger {
  if (AFFLICTION_DEADLY.has(a.name)) return 'Deadly'
  if (AFFLICTION_MILD.has(a.name)) return 'Mild'
  return 'Care'
}

// The danger with the player's rating over the computed one. A player rates a
// family as a whole (its top tier's line on the Trials tab), so their rating
// stands for every tier of it: lower tiers are not stepped down, to keep it
// plain. A tier nobody rated keeps chaosDanger's own by-tier rating.
export function chaosRating (m: Pick<ChaosMod, 'family' | 'tier'>, top = 5, ratingOf?: TrialRatingOf): Danger {
  if (isWager(m.family)) return 'Trade-off'
  return ratingOf?.(chaosKey(m.family)) ?? chaosDanger(m, top)
}
export function afflictionRating (a: Pick<Affliction, 'name' | 'major'>, ratingOf?: TrialRatingOf): Danger {
  return ratingOf?.(sekhemasKey(a.name)) ?? afflictionDanger(a)
}

const oneLine = (t: string) => t.replace(/\n/g, ' · ')
// The tier as the game names it: "Time Paradox II" is tier 3. "I" when the
// name has no numeral.
const numeral = (m: ChaosMod) => / (I|II|III|IV|V|VI)$/.exec(m.name)?.[1] ?? 'I'

export interface ChaosFamily { family: string, tiers: ChaosMod[] }
export function chaosFamilies (mods: readonly ChaosMod[]): ChaosFamily[] {
  const by = new Map<string, ChaosMod[]>()
  for (const m of mods) by.set(m.family, [...by.get(m.family) ?? [], m])
  return [...by].map(([family, tiers]) => ({ family, tiers: tiers.sort((a, b) => a.tier - b.tier) }))
}
export const topTier = (f: ChaosFamily) => f.tiers[f.tiers.length - 1].tier

// Afflictions that share a name (Ghastly Scythe for 1, 2 or 3 rooms): one each.
export function uniqueAfflictions (list: readonly Affliction[]): Affliction[] {
  const seen = new Set<string>()
  return list.filter(a => { const k = `${a.name}|${a.text}`; if (seen.has(k)) return false; seen.add(k); return true })
}

export const TRIALS_GROUP = 'Trials'
const CHAOS_WORDS = ['trial of chaos', 'ultimatum', 'inscribed ultimatum', 'trialmaster', 'trials']
const SEKHEMAS_WORDS = ['trial of the sekhemas', 'sekhemas', 'afflictions', 'affliction', 'barya', 'djinn barya']
const asks = (q: string, words: string[]) => q.length >= 4 && words.some(w => w.startsWith(q) || (q.length >= w.length && q.startsWith(w)))

function chaosOverview (fams: readonly ChaosFamily[], ratingOf?: TrialRatingOf): LookupCard {
  const rows: LookupTableRow[] = fams.map(f => {
    const top = f.tiers[f.tiers.length - 1]
    const names = [...new Set(f.tiers.map(numeral))]
    // The top tier's own name ("Impending Doom II"), never a bare gem name.
    return { cells: [{ text: top.name, sub: oneLine(top.text) }, names.length > 1 ? `${names[0]}-${names[names.length - 1]}` : names[0], chaosRating(top, topTier(f), ratingOf)] }
  })
  return {
    id: 'poe2:trials:chaos',
    group: TRIALS_GROUP,
    name: 'Trial of Chaos modifiers',
    sub: `${fams.length} modifiers a round can offer · danger at the top tier`,
    icon: 'fas fa-skull',
    sections: [
      { text: ["An Inscribed Ultimatum shows no modifiers: the trial offers three each round. Type one's name (\"drought\") for every tier."] },
      { table: { head: ['Modifier', 'Tiers', 'Danger'], rows } }
    ],
    actions: []
  }
}

function familyCard (f: ChaosFamily, ratingOf?: TrialRatingOf): LookupCard {
  return {
    id: `poe2:trials:chaos:${f.family}`,
    group: TRIALS_GROUP,
    name: f.family,
    // Not a bare name the item tooltip would take for a gem ("Impending Doom").
    title: `${f.family} (Trial of Chaos)`,
    tip: { name: `${f.family} (Trial of Chaos)` },
    sub: `Trial of Chaos modifier · ${[...new Set(f.tiers.map(numeral))].join(', ')}`,
    icon: 'fas fa-skull',
    sections: [{ table: { head: ['Tier', 'Does', 'Danger'], rows: f.tiers.map(t => ({ cells: [numeral(t), oneLine(t.text), chaosRating(t, topTier(f), ratingOf)] })) } }],
    actions: []
  }
}

function afflictionsCard (list: readonly Affliction[], ratingOf?: TrialRatingOf): LookupCard {
  const row = (a: Affliction): LookupTableRow => ({ cells: [a.name, oneLine(a.text), afflictionRating(a, ratingOf)] })
  const major = list.filter(a => a.major)
  const minor = list.filter(a => !a.major)
  return {
    id: 'poe2:trials:afflictions',
    group: TRIALS_GROUP,
    name: 'Trial of the Sekhemas afflictions',
    sub: `${major.length} major, ${minor.length} minor`,
    icon: 'fas fa-hourglass-half',
    sections: [
      { label: 'Major', table: { head: ['Affliction', 'Does', 'Danger'], rows: major.map(row) } },
      { label: 'Minor', table: { head: ['Affliction', 'Does', 'Danger'], rows: minor.map(row) } }
    ],
    actions: []
  }
}

function afflictionCard (name: string, list: readonly Affliction[], ratingOf?: TrialRatingOf): LookupCard {
  const major = list.some(a => a.major)
  return {
    id: `poe2:trials:affliction:${name}`,
    group: TRIALS_GROUP,
    name,
    sub: `${major ? 'Major' : 'Minor'} affliction · ${afflictionRating({ name, major }, ratingOf)}`,
    icon: 'fas fa-hourglass-half',
    sections: [{ text: list.map(a => oneLine(a.text)) }],
    actions: []
  }
}

// ratingOf: the player's own ratings (Map mods, Trials tab), asked on every
// search so a new rating shows without building the lookup again.
export function trialsLookup (file: TrialsFile | null, ratingOf?: TrialRatingOf): Lookup {
  if (!file) return () => []
  const fams = chaosFamilies(file.chaos)
  const afflictions = uniqueAfflictions(file.afflictions)
  return (query) => {
    const q = query.trim().toLowerCase().replace(/\s+/g, ' ')
    if (q.length < 4) return []
    const out: LookupCard[] = []
    if (asks(q, CHAOS_WORDS)) out.push(chaosOverview(fams, ratingOf))
    if (asks(q, SEKHEMAS_WORDS)) out.push(afflictionsCard(afflictions, ratingOf))
    if (out.length) return out
    // A modifier or an affliction by its name's start, typed far enough to
    // mean it ("blood", "temple" and "deadly" alone are other answers'), with
    // the numeral on screen allowed: "drought iii", "time paradox 2".
    const asked = q.replace(/ (?:i|ii|iii|iv|v|vi|\d)$/, '')
    const near = (name: string) => matchRank(name, asked) === 0 && asked.length >= Math.min(name.length, 8)
    for (const f of fams) if (near(f.family)) out.push(familyCard(f, ratingOf))
    const names = [...new Set(afflictions.map(a => a.name))]
    for (const n of names) if (near(n)) out.push(afflictionCard(n, afflictions.filter(a => a.name === n), ratingOf))
    return out.slice(0, 4)
  }
}
