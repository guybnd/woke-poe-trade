// Another page's save, or Settings, hands this page a whole new config. It is
// written into the config already held, never put in its place, so a window that
// kept `const config = props.config` (or a widget, or an object inside one)
// still edits what gets saved. No app imports: Config.ts loads it at startup
// and tests load it on its own.
import { reactive, shallowRef, toRaw } from 'vue'

type Obj = Record<string, unknown>
const isObj = (v: unknown): v is Obj => {
  if (v == null || typeof v !== 'object') return false
  const proto = Object.getPrototypeOf(v)
  return proto === Object.prototype || proto === null
}
const has = (o: object, k: string) => Object.prototype.hasOwnProperty.call(o, k)
// A key left undefined isn't in the saved text.
function keysOf (o: Obj): string[] {
  const keys = Object.keys(o)
  for (const k of keys) if (o[k] === undefined) return keys.filter(k => o[k] !== undefined)
  return keys
}

// Moves each time a config has been taken in, with all of it already in place.
// Watch it for what has to run then: the objects are the same ones as before,
// so watching the config itself says nothing.
export const configTaken = shallowRef(0)

// True while one is being written in: a change seen then isn't the user's.
let writing = false
export function isTakingConfig (): boolean { return writing }

// Would `live` be saved as the same text as `next`? `seen` collects live's
// objects (see patch).
function same (live: unknown, next: unknown, seen: Set<object>): boolean {
  if (live === next) return true
  if (live == null || typeof live !== 'object' || next == null || typeof next !== 'object') return false
  live = toRaw(live)
  if (Array.isArray(live)) {
    if (!Array.isArray(next) || live.length !== next.length) return false
    for (let i = 0; i < live.length; i++) if (!same(live[i], next[i], seen)) return false
    return true
  }
  if (!isObj(live) || !isObj(next)) return false
  seen.add(live)
  const a = keysOf(live)
  const b = keysOf(next)
  if (a.length !== b.length) return false
  for (let i = 0; i < a.length; i++) if (a[i] !== b[i] || !same(live[a[i]], next[a[i]], seen)) return false
  return true
}

// Reads the raw objects (through the proxies it costs about ten times more)
// and writes through the reactive ones, only where something differs. Objects
// are kept and filled; an array that differs is replaced whole. An object found
// in two places of the live config is only filled for the first: the second
// gets its own.
function patch (live: Obj, next: Obj, seen: Set<object>, skip?: string) {
  seen.add(live)
  const out = reactive(live) as Obj
  for (const k of Object.keys(live)) if (k !== skip && (!has(next, k) || next[k] === undefined)) Reflect.deleteProperty(out, k)
  const keys = keysOf(next)
  for (const k of keys) {
    if (k === skip) continue
    const was = toRaw(live[k])
    const now = next[k]
    if (isObj(was) && isObj(now) && !seen.has(was)) patch(was, now, seen)
    else if (!same(was, now, seen)) out[k] = now
  }
  // The same order as saved, so this page's next save isn't a different text.
  const order = Object.keys(live)
  const from = keys.findIndex((k, i) => order[i] !== k)
  if (from === -1) return
  for (const k of keys.slice(from)) {
    if (!has(live, k)) continue
    const v = live[k]
    Reflect.deleteProperty(out, k)
    out[k] = v
  }
}

interface AnyWidget { wmId: number, wmType: string, wmFlags?: unknown, wmWants?: unknown }
// As the tool list adds one: the window's own code fills in the rest once, when it mounts.
const isBare = (w: AnyWidget) => Array.isArray(w.wmFlags) && w.wmFlags.includes('uninitialized')

// `live` (the page's reactive config) becomes what `next` says. `next` is this
// call's to keep: parts of it are used as they are. Widgets are matched by id.
export function applyConfig<T extends { widgets: AnyWidget[] }> (live: T, next: T): void {
  writing = true
  try {
    const seen = new Set<object>()
    const rawLive = toRaw(live)
    const list = toRaw(rawLive.widgets)
    const byId = new Map<number, AnyWidget>()
    for (const w of list) if (!byId.has(w.wmId)) byId.set(w.wmId, toRaw(w))
    const widgets = next.widgets.map(n => {
      const w = byId.get(n.wmId)
      // Another tool can have taken a removed one's id.
      if (!w || w.wmType !== n.wmType) return n
      byId.delete(n.wmId)
      // Filled in here already, and whoever sent this hasn't heard: bare again,
      // the mounted window would have none of the settings it draws from.
      if (isBare(n) && !isBare(w)) {
        if (w.wmWants !== n.wmWants) (reactive(w) as AnyWidget).wmWants = n.wmWants
        return w
      }
      patch(w as unknown as Obj, n as unknown as Obj, seen)
      return w
    })
    if (widgets.length !== list.length || widgets.some((w, i) => w !== toRaw(list[i]))) reactive(list).splice(0, list.length, ...widgets)
    patch(rawLive as unknown as Obj, next as unknown as Obj, seen, 'widgets')
  } finally {
    writing = false
  }
  configTaken.value++
}
