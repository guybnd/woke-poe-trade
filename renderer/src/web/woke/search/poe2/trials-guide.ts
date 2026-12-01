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

export type Danger = 'Deadly' | 'Care' | 'Mild' | 'Reward'

// Families that hurt at any tier: a build can't play around them.
const ALWAYS_DEADLY = new Set(['Escalating Damage Taken'])
// What a round's modifier costs you, by tier: 1-2 mild, 3 take care, 4-5
// deadly. Wagers are the trial's reward side, not a danger.
export function chaosDanger (m: Pick<ChaosMod, 'family' | 'tier'>): Danger {
  if (m.family.startsWith('Wager')) return 'Reward'
  if (ALWAYS_DEADLY.has(m.family)) return m.tier >= 3 ? 'Deadly' : 'Care'
  return m.tier >= 4 ? 'Deadly' : m.tier === 3 ? 'Care' : 'Mild'
}
// Major afflictions end runs; minor ones you can carry.
export const afflictionDanger = (a: Pick<Affliction, 'major'>): Danger => a.major ? 'Deadly' : 'Care'

const ROMAN = ['', 'I', 'II', 'III', 'IV', 'V', 'VI']
const oneLine = (t: string) => t.replace(/\n/g, ' · ')

export interface ChaosFamily { family: string, tiers: ChaosMod[] }
export function chaosFamilies (mods: readonly ChaosMod[]): ChaosFamily[] {
  const by = new Map<string, ChaosMod[]>()
  for (const m of mods) by.set(m.family, [...by.get(m.family) ?? [], m])
  return [...by].map(([family, tiers]) => ({ family, tiers: tiers.sort((a, b) => a.tier - b.tier) }))
}

// Afflictions that share a name (Ghastly Scythe for 1, 2 or 3 rooms): one each.
export function uniqueAfflictions (list: readonly Affliction[]): Affliction[] {
  const seen = new Set<string>()
  return list.filter(a => { const k = `${a.name}|${a.text}`; if (seen.has(k)) return false; seen.add(k); return true })
}

export const TRIALS_GROUP = 'Trials'
const CHAOS_WORDS = ['trial of chaos', 'ultimatum', 'inscribed ultimatum', 'trialmaster']
const SEKHEMAS_WORDS = ['trial of the sekhemas', 'sekhemas', 'afflictions', 'affliction', 'barya', 'djinn barya']
const asks = (q: string, words: string[]) => q.length >= 4 && words.some(w => w.startsWith(q) || (q.length >= w.length && q.startsWith(w)))

function chaosOverview (fams: readonly ChaosFamily[]): LookupCard {
  const rows: LookupTableRow[] = fams.map(f => {
    const top = f.tiers[f.tiers.length - 1]
    return { cells: [{ text: f.family, sub: oneLine(top.text) }, f.tiers.length > 1 ? `${ROMAN[f.tiers[0].tier] ?? f.tiers[0].tier}-${ROMAN[top.tier] ?? top.tier}` : String(top.tier), chaosDanger(top)] }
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

function familyCard (f: ChaosFamily): LookupCard {
  return {
    id: `poe2:trials:chaos:${f.family}`,
    group: TRIALS_GROUP,
    name: f.family,
    sub: `Trial of Chaos modifier · tiers ${f.tiers.map(t => t.tier).join(', ')}`,
    icon: 'fas fa-skull',
    sections: [{ table: { head: ['Tier', 'Does', 'Danger'], rows: f.tiers.map(t => ({ cells: [String(t.tier), oneLine(t.text), chaosDanger(t)] })) } }],
    actions: []
  }
}

function afflictionsCard (list: readonly Affliction[]): LookupCard {
  const row = (a: Affliction): LookupTableRow => ({ cells: [a.name, oneLine(a.text), afflictionDanger(a)] })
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

function afflictionCard (name: string, list: readonly Affliction[]): LookupCard {
  const major = list.some(a => a.major)
  return {
    id: `poe2:trials:affliction:${name}`,
    group: TRIALS_GROUP,
    name,
    sub: `${major ? 'Major' : 'Minor'} affliction · ${afflictionDanger({ major })}`,
    icon: 'fas fa-hourglass-half',
    sections: [{ text: list.map(a => oneLine(a.text)) }],
    actions: []
  }
}

export function trialsLookup (file: TrialsFile | null): Lookup {
  if (!file) return () => []
  const fams = chaosFamilies(file.chaos)
  const afflictions = uniqueAfflictions(file.afflictions)
  return (query) => {
    const q = query.trim().toLowerCase().replace(/\s+/g, ' ')
    if (q.length < 4) return []
    const out: LookupCard[] = []
    if (asks(q, CHAOS_WORDS)) out.push(chaosOverview(fams))
    if (asks(q, SEKHEMAS_WORDS)) out.push(afflictionsCard(afflictions))
    if (out.length) return out
    // A modifier or an affliction by name: its start, or every word's start.
    // Under 6 letters only a name's start ("blood" alone is everyone's).
    const near = (name: string) => { const r = matchRank(name, q); return r === 0 || (r === 1 && q.length >= 6) }
    for (const f of fams) if (near(f.family)) out.push(familyCard(f))
    const names = [...new Set(afflictions.map(a => a.name))]
    for (const n of names) if (near(n)) out.push(afflictionCard(n, afflictions.filter(a => a.name === n)))
    return out.slice(0, 4)
  }
}
