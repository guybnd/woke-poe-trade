// Two pages of the app each hold a copy of the settings and save it whole: the
// overlay, a browser tab, a phone. What each changed since the copy it started
// from is put together here, so neither takes back what the other did.
import { gameOfFields, withGameOnTop } from './game-fields'

type Obj = Record<string, unknown>
const isObj = (v: unknown): v is Obj => typeof v === 'object' && v !== null && !Array.isArray(v)

function same (a: unknown, b: unknown): boolean {
  if (Object.is(a, b)) return true
  if (Array.isArray(a)) return Array.isArray(b) && a.length === b.length && a.every((v, i) => same(v, b[i]))
  if (!isObj(a) || !isObj(b)) return false
  const keys = Object.keys(a)
  return keys.length === Object.keys(b).length && keys.every(k => Object.hasOwn(b, k) && same(a[k], b[k]))
}

// Windows, and what one keeps a list of by id, such as Map mods' profiles. A
// list of names (the tools switched off, a build's order) goes by the names.
const idOf = (v: unknown): unknown => typeof v === 'string' ? v
  : !isObj(v) ? undefined
  : Number.isInteger(v.wmId) ? v.wmId
  : Number.isInteger(v.id) || typeof v.id === 'string' ? v.id : undefined
function byId (list: unknown): Map<unknown, unknown> | null {
  if (!Array.isArray(list)) return null
  const all = new Map(list.map(v => [idOf(v), v]))
  return all.size === list.length && !all.has(undefined) ? all : null
}

// A tool just placed, that its window has yet to fill in (window-manager.ts).
const isBare = (v: Obj) => Array.isArray(v.wmFlags) && v.wmFlags.includes('uninitialized')
const isTool = (v: unknown): v is Obj => isObj(v) && Number.isInteger(v.wmId)

// Entries of two pages that were given the same number, the highest plus one.
// With one name they are the same entry, which a page sent twice. A run's number
// is when it started: every page with the timer open writes down the same run.
const COUNTED = 1e9
function isAnother (a: unknown, b: unknown): boolean {
  if (!isObj(a) || !isObj(b) || same(a, b)) return false
  if (Number.isInteger(a.wmId)) return a.wmType !== b.wmType
  return Number.isInteger(a.id) && Number(a.id) < COUNTED && !(a.name && a.name === b.name)
}

type ById = Map<unknown, unknown>
// `m` with the numbers its new entries have next to `t`. Both came from `s`.
function renumbered (s: ById, m: ById, t: ById): ById {
  const out: ById = new Map()
  const news = (all: ById, type: unknown) => [...all].filter(([id, v]) => !s.has(id) && isTool(v) && v.wmType === type)
  let top = Math.max(0, ...[...t.keys(), ...m.keys()].filter(id => Number.isInteger(id)) as number[])
  for (const [id, v] of m) {
    if (s.has(id)) { out.set(id, v); continue }
    // A tool's first window, placed on both sides: one window.
    if (isTool(v) && ![...s.values()].some(o => isTool(o) && o.wmType === v.wmType)) {
      const there = news(t, v.wmType)
      if (there.length === 1 && news(m, v.wmType).length === 1) {
        out.set(there[0][0], { ...v, wmId: there[0][0] })
        continue
      }
    }
    if (!isAnother(v, t.get(id))) out.set(id, v)
    else out.set(++top, { ...v as Obj, [isTool(v) ? 'wmId' : 'id']: top })
  }
  return out
}

/**
 * `mine` and `theirs` were both made from `since`. Undefined: gone. Where both
 * changed the same thing `mine` counts, unless that would take out something changed.
 */
export function mergeSettings (since: unknown, mine: unknown, theirs: unknown): unknown {
  // Saved by a page of the other game (setup can be for either).
  if (isTool(mine)) [since, theirs] = [since, theirs].map(w => isTool(w) && w.wmType === mine.wmType ? withGameOnTop(w, gameOfFields(mine)) : w)
  if (same(mine, since) || same(mine, theirs)) return theirs
  if (same(theirs, since)) return mine
  // Bare on one side: field by field it could end up with neither its contents
  // nor the mark that has them filled in.
  if (isTool(mine) && isTool(theirs) && mine.wmType === theirs.wmType && isBare(mine) !== isBare(theirs) && !(isTool(since) && isBare(since))) {
    return { ...(isBare(mine) ? theirs : mine), wmWants: mergeSettings(isTool(since) ? since.wmWants : undefined, mine.wmWants, theirs.wmWants) }
  }
  // Placed on both sides there is no `since`.
  if (isObj(mine) && isObj(theirs) && mine.wmType === theirs.wmType) {
    const old = isObj(since) ? since : {}
    const out: Obj = {}
    for (const k of new Set([...Object.keys(theirs), ...Object.keys(mine)])) {
      const v = mergeSettings(old[k], mine[k], theirs[k])
      if (v !== undefined) out[k] = v
    }
    return out
  }
  // A list made on both sides: names, or nothing in it yet, can be put together too.
  const lists = [mine, theirs].filter(l => Array.isArray(l)) as unknown[][]
  const plain = lists.length === 2 && (lists.some(l => !l.length) || lists.flat().every(v => typeof v === 'string'))
  const [s, all, t] = [byId(since ?? (plain ? [] : undefined)), byId(mine), byId(theirs)]
  if (s && all && t) {
    const m = renumbered(s, all, t)
    // Whoever put them in another order has it their way.
    const moved = !same([...m.keys()].filter(id => s.has(id)), [...s.keys()].filter(id => m.has(id)))
    const ids = new Set(moved ? [...m.keys(), ...t.keys()] : [...t.keys(), ...m.keys()])
    return [...ids].map(id => mergeSettings(s.get(id), m.get(id), t.get(id))).filter(v => v !== undefined)
  }
  return mine === undefined ? theirs : mine
}

const isSettings = (v: unknown): v is { widgets: unknown[] } => isObj(v) && Array.isArray(v.widgets)

/** The same with texts, as pages send them. `mine` as it is when one isn't settings. */
export function mergeSettingsText (since: string, mine: string, theirs: string): string {
  if (since === theirs || mine === theirs) return mine
  if (mine === since) return theirs
  try {
    const [s, m, t] = [since, mine, theirs].map(text => JSON.parse(text) as unknown)
    if (!isSettings(s) || !isSettings(m) || !isSettings(t)) return mine
    return JSON.stringify(mergeSettings(s, m, t))
  } catch {
    return mine
  }
}
