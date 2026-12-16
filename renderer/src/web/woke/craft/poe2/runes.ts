// PoE 2's runes, soul cores, idols and Legacy runes for the Craft tool: what
// each gives on this item's class, from the item list's `augment` field (the
// game's own SoulCores tables). Loaded only in PoE 2.
import { ITEMS_ITERATOR } from '@/assets/data'
import { gameClassOf } from '../item'

interface Augment { categories: string[], string: string, values: number[] }
interface Socketable { name: string, tags?: string[], augment?: Augment[] }

export type RuneGroup = 'special' | 'legacy' | 'rune' | 'named' | 'core' | 'other'

export interface RuneEffect {
  // "# Suffix Modifier allowed": one more of that side.
  extra?: { prefix?: number, suffix?: number }
  // Aldur's runes: "Transforms all Fire and Cold modifiers ... into equivalent Lightning modifiers".
  transform?: Record<string, string>
  // "Can roll Destruction modifiers": a pool our mod list doesn't have.
  unlocks?: string
}

export interface Rune {
  name: string
  group: RuneGroup
  // What it gives on this class, numbers filled in.
  lines: string[]
  effect: RuneEffect
}

const RANK: Record<string, number> = { rune_lesser: 1, rune_normal: 2, rune_greater: 3, rune_perfect: 4 }

const fill = (a: Augment) => {
  let i = 0
  return a.string.replace(/#/g, () => String(a.values[i++] ?? '#'))
}

export function effectOf (lines: string[]): RuneEffect {
  const e: RuneEffect = {}
  for (const l of lines) {
    const side = /^(\d+) (Prefix|Suffix) Modifiers? allowed$/.exec(l)
    if (side) e.extra = { ...e.extra, [side[2] === 'Prefix' ? 'prefix' : 'suffix']: Number(side[1]) }
    const t = /^Transforms all (.+?) modifiers .*?(?:into|to) equivalent (\w+) modifiers/i.exec(l)
    if (t) {
      e.transform = {}
      for (const from of t[1].split(/, | and /)) e.transform[from.trim()] = t[2]
    }
    const pool = /^Can roll (\w+) modifiers$/.exec(l)
    if (pool) e.unlocks = pool[1]
  }
  return e
}

function groupOf (s: Socketable, effect: RuneEffect): RuneGroup {
  const tags = s.tags ?? []
  if (effect.extra || effect.transform || effect.unlocks) return 'special'
  if (tags.some(t => t.startsWith('aldurs_legacy'))) return 'legacy'
  if (tags.some(t => t in RANK)) return 'rune'
  if (tags.includes('soul_core')) return 'core'
  if (tags.includes('rune')) return 'named'
  return 'other'
}

/** Every socketable that fits this class, the best tier of each plain rune. */
export function runesFor (copyClass: string, all: Iterable<Socketable> = socketables()): Rune[] {
  const cls = gameClassOf(copyClass)
  const out: Rune[] = []
  const best = new Map<string, { rank: number, at: number }>()
  for (const s of all) {
    const lines = (s.augment ?? []).filter(a => a.categories.includes(cls)).map(fill)
    if (!lines.length) continue
    const effect = effectOf(lines)
    const group = groupOf(s, effect)
    const rank = Math.max(0, ...(s.tags ?? []).map(t => RANK[t] ?? 0))
    if (rank) {
      // Lesser, plain, Greater and Perfect are one rune: keep the best.
      const family = s.name.replace(/^(?:Lesser|Greater|Perfect) /, '')
      const had = best.get(family)
      if (had && had.rank >= rank) continue
      if (had) out.splice(had.at, 1, { name: s.name, group, lines, effect })
      else { best.set(family, { rank, at: out.length }); out.push({ name: s.name, group, lines, effect }) }
      if (had) best.set(family, { rank, at: had.at })
      continue
    }
    out.push({ name: s.name, group, lines, effect })
  }
  return out
}

function * socketables (): Generator<Socketable> {
  for (const r of ITEMS_ITERATOR('"augment"')) yield r as unknown as Socketable
}
