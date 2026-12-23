// Zones the game has and the guide doesn't: added to the area list, with no
// steps. Acts the route has no steps for (Guy's pick, 2026-12-10): 1.0 opened
// with Acts 5 and 6 and without the interludes, before Exile-UI's guide
// covered them. Those acts get a plain list of their zones and levels from the game's
// area table, and the guide's interlude steps go. A route that has the acts
// replaces the list by itself.
import type { Poe2RouteFile } from '.'
import type { Poe2Area } from '@/assets/data/poe2/areas'

// A line that goes to, or names, an interlude's area ("{waypoint|P3_3}").
const INTERLUDE_LINE = /\{\w+\|P\d+_/i

// The route up to its first interlude step, with any #ifdef left open closed.
function beforeInterludes (route: string): string {
  const lines = route.split('\n')
  const cut = lines.findIndex(l => INTERLUDE_LINE.test(l) || /^#section\s+Act\s+2\d\b/.test(l))
  if (cut < 0) return route
  const kept = lines.slice(0, cut)
  // "#ifdef" right above the cut had only interlude steps under it.
  while (kept.length && /^#ifn?def\b/.test(kept[kept.length - 1])) kept.pop()
  // The step before them that only says how to do them.
  const step = kept.findLastIndex(l => !l.startsWith('#'))
  if (kept.slice(step).some(l => /interlude/i.test(l))) kept.splice(step)
  let open = 0
  for (const l of kept) {
    if (/^#ifn?def\b/.test(l)) open++
    else if (/^#endif\b/.test(l)) open--
  }
  for (; open > 0; open--) kept.push('#endif')
  return kept.join('\n').trimEnd() + '\n'
}

export function withZoneActs (file: Poe2RouteFile, areas: Record<string, Poe2Area>): Poe2RouteFile {
  // By its steps: the guide's area list can come before its steps do.
  const inGuide = new Set([...file.route.matchAll(/^#section\s+Act\s+(\d+)/gm)].map(m => Number(m[1])))
  const acts = new Map<number, Array<[string, Poe2Area]>>()
  const towns = new Map<number, [string, Poe2Area]>()
  for (const [id, a] of Object.entries(areas)) {
    if (a.act == null || a.act < 5 || inGuide.has(a.act)) continue
    if (a.kind === 'town') towns.set(a.act, [id, a])
    else if (a.kind === 'act') acts.set(a.act, [...(acts.get(a.act) ?? []), [id, a]])
  }
  // Areas and a guide from before 1.0: nothing to add.
  if (!acts.size && !inGuide.has(5)) return file

  // Interludes went when Act 5 came: a guide that has Act 5 knows that. Their
  // zones too, once the game's table no longer has them: Ctrl+Space and the
  // area names would still offer them.
  const gone = (id: string, act: number) => !inGuide.has(5) && act > 20 && !Object.prototype.hasOwnProperty.call(areas, id)
  const out: Poe2RouteFile = { ...file, areas: Object.fromEntries(Object.entries(file.areas).filter(([id, row]) => !gone(id, row[1]))) }
  let route = inGuide.has(5) ? file.route : beforeInterludes(file.route)
  // Zones the game added to the guide's acts (Deshar, Library of Kamasa): an
  // area with no steps, so Ctrl+Space finds them and Client.txt names them.
  for (const [id, a] of Object.entries(areas)) {
    if (a.kind !== 'act' || a.act == null || acts.has(a.act) || out.areas[id]) continue
    const town = `G${a.act}_town`
    out.areas[id] = [a.name, a.act, a.level, false, a.waypoint === true, out.areas[town] ? town : null, []]
  }
  if (!acts.size) return out
  if (route && !route.endsWith('\n')) route += '\n'
  for (const act of [...acts.keys()].sort((a, b) => a - b)) {
    const town = towns.get(act)
    if (town) out.areas[town[0]] = [town[1].name, act, town[1].level, true, true, null, []]
    const zones = acts.get(act)!.sort(([x, a], [y, b]) => a.level - b.level || x.localeCompare(y, 'en', { numeric: true }))
    const named = new Set<string>()
    const lines = [`#section Act ${act}`]
    for (const [id, a] of zones) {
      out.areas[id] = [a.name, act, a.level, false, a.waypoint === true, town?.[0] ?? null, []]
      // One zone can have two ids (a story change): one step.
      if (named.has(a.name)) continue
      named.add(a.name)
      lines.push(`Enter {enter|${id}}`, `#sub Area level ${a.level}`)
    }
    route += lines.join('\n') + '\n'
  }
  out.route = route
  out.listed = true
  out.listedActs = [...acts.keys()].sort((a, b) => a - b)
  return out
}
