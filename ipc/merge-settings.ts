// Two pages of the app each hold a copy of the settings and save it whole: the
// overlay, a browser tab, a phone. What each changed since the copy it started
// from is put together here, so neither takes back what the other did.

type Obj = Record<string, unknown>
const isObj = (v: unknown): v is Obj => typeof v === 'object' && v !== null && !Array.isArray(v)

function same (a: unknown, b: unknown): boolean {
  if (Object.is(a, b)) return true
  if (Array.isArray(a)) return Array.isArray(b) && a.length === b.length && a.every((v, i) => same(v, b[i]))
  if (!isObj(a) || !isObj(b)) return false
  const keys = Object.keys(a)
  return keys.length === Object.keys(b).length && keys.every(k => Object.hasOwn(b, k) && same(a[k], b[k]))
}

// Windows, and what one keeps a list of by id, such as Map mods' profiles.
const idOf = (v: unknown): unknown => !isObj(v) ? undefined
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

/**
 * `mine` and `theirs` were both made from `since`. Undefined: gone. Where both
 * changed the same thing `mine` counts, unless that would take out something changed.
 */
export function mergeSettings (since: unknown, mine: unknown, theirs: unknown): unknown {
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
  const [s, m, t] = [byId(since), byId(mine), byId(theirs)]
  if (s && m && t) {
    // Another tool got the same number on the other side: both stay, this one under a new number.
    let top = Math.max(...[...t.keys(), ...m.keys()].map(Number))
    for (const [id, v] of [...m]) {
      const other = t.get(id)
      if (s.has(id) || !isTool(v) || !isTool(other) || v.wmType === other.wmType) continue
      m.delete(id)
      m.set(++top, { ...v, wmId: top })
    }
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
