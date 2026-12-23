// Parser for the exile-leveling route files bundled in ./route (MIT, see
// route/README.md), plus the rules that move the route forward as you play.
// Pure functions only: route-data.ts feeds in the bundled text and data.

export type AreaRow = [name: string, act: number, level: number, isTown: boolean, hasWaypoint: boolean, parentTown: string | null, crafting: string[]]

export interface RouteData {
  areas: Record<string, AreaRow>
  quests: Record<string, string>
  killWaypoints: Record<string, string[]>
  // Where the route starts and its first town (left out: PoE 1's Twilight
  // Strand and Lioneye's Watch).
  start?: [area: string, town: string]
}

export interface RouteOptions {
  // Trials, the Den portal and other extra stops worth doing on a fresh league.
  leagueStart: boolean
  // Siosa's library gem stop in act 3.
  library: boolean
  bandit: 'kill' | 'oak' | 'kraityn' | 'alira'
}

export const DEFAULT_ROUTE_OPTIONS: RouteOptions = { leagueStart: true, library: true, bandit: 'kill' }

export type PartKind =
  'text' | 'area' | 'town' | 'kill' | 'quest' | 'item' | 'waypoint' | 'portal' |
  'logout' | 'trial' | 'craft' | 'dir' | 'generic'

export interface Part {
  kind: PartKind
  text: string
}

export interface RouteStep {
  // Index in the flat step list.
  index: number
  act: number
  parts: Part[]
  subs: Part[][]
  // Where you are before and after doing this step.
  areaBefore: string
  areaAfter: string
  // "Recommended Level: 16" pulled out of the sub-steps.
  recommendedLevel: number | null
  // Crafting recipes to pick up after this step, in the zone it leaves you
  // in. The route files give them their own "Get crafting recipe" step; they
  // ride along here instead, as an icon.
  crafts?: string[]
  // The zone those recipes are in (a lab's own for the lab's).
  craftsAt?: string
}

export interface Route {
  steps: RouteStep[]
  // First step index of each act.
  actStarts: Map<number, number>
  // Where the crafting steps folded into the step before were, in the old
  // numbering (one step per line), to move saved progress over.
  folded: number[]
}

const TRIAL_TEXT = 'Trial of Ascendancy'

// Typos in the upstream route files, put right when shown. The files stay as
// exile-leveling has them, so an update copies straight over.
const ARENA_FIXES: Record<string, string> = {
  "The Bring King's Throne": "The Brine King's Throne"
}
export const arenaName = (name: string) => ARENA_FIXES[name] ?? name

const DIRS = ['↑', '↗', '→', '↘', '↓', '↙', '←', '↖']

function defines (opts: RouteOptions): Set<string> {
  const set = new Set<string>()
  if (opts.leagueStart) set.add('LEAGUE_START')
  if (opts.library) set.add('LIBRARY')
  set.add({ kill: 'BANDIT_KILL', oak: 'BANDIT_OAK', kraityn: 'BANDIT_KRAITYN', alira: 'BANDIT_ALIRA' }[opts.bandit])
  return set
}

// "Ryslatha, the Puppet Mistress" reads as "Ryslatha" on the card: the
// title after the comma only makes the step too long for the pill.
export function shortBossName (name: string): string {
  return name.split(',')[0].replace(/^High Templar /, '').trim()
}

interface ParseState {
  area: string
  lastTown: string
  portalArea: string | null
}

// Each fragment of a step line ("kill|Hillock"), with the area before and
// after it and the index the step gets: what the zone facts are read from.
export type OnFragment = (raw: string, before: string, after: string, step: number) => void

// sources: route file text in act order.
export function parseRoute (sources: string[], data: RouteData, opts: RouteOptions = DEFAULT_ROUTE_OPTIONS, onFragment?: OnFragment): Route {
  const defs = defines(opts)
  const state: ParseState = { area: data.start?.[0] ?? '1_1_1', lastTown: data.start?.[1] ?? '1_1_town', portalArea: null }
  const steps: RouteStep[] = []
  const actStarts = new Map<number, number>()
  const folded: number[] = []
  let oldIndex = 0
  let lastRecipes: string[] = []
  let lastCraftArea = ''
  // Sub-lines under a folded crafting line: they say how to get through the
  // zone, so they go to the next step, the one current while you're there.
  let heldSubs: Part[][] | null = null
  let act = 1

  const areaName = (id: string) => data.areas[id]?.[0] ?? id
  const enterArea = (id: string) => {
    const row = data.areas[id]
    if (row?.[3]) state.lastTown = id
    state.area = id
  }

  function fragment (raw: string): Part | null {
    const [kind, ...args] = raw.split('|')
    switch (kind) {
      case 'enter': {
        enterArea(args[0])
        const town = data.areas[args[0]]?.[3]
        return { kind: town ? 'town' : 'area', text: areaName(args[0]) }
      }
      case 'area': return { kind: 'area', text: areaName(args[0]) }
      case 'arena': return { kind: 'area', text: arenaName(args[0]) }
      case 'kill': return { kind: 'kill', text: shortBossName(args[0]) }
      case 'logout':
        enterArea(state.lastTown)
        state.portalArea = null
        return { kind: 'logout', text: 'Portal scroll / logout' }
      case 'waypoint':
        if (args[0]) {
          enterArea(args[0])
          return { kind: 'waypoint', text: `Waypoint to ${areaName(args[0])}` }
        }
        return { kind: 'waypoint', text: 'waypoint' }
      case 'waypoint_get': return { kind: 'waypoint', text: 'waypoint' }
      case 'portal':
        if (args[0] === 'set') {
          state.portalArea = state.area
          return { kind: 'portal', text: 'portal' }
        }
        if (args[0] === 'use') {
          const row = data.areas[state.area]
          if (state.portalArea && state.portalArea !== state.area && row?.[3]) {
            enterArea(state.portalArea)
            state.portalArea = null
          } else {
            if (!row?.[3]) state.portalArea = state.area
            const town = row?.[5]
            if (town) enterArea(town)
          }
          return { kind: 'portal', text: 'portal' }
        }
        return null
      case 'quest': return { kind: 'quest', text: data.quests[args[0]] ?? args[0] }
      case 'quest_text': return { kind: 'item', text: args[0] }
      case 'generic': return { kind: 'generic', text: args[0] }
      case 'trial': return { kind: 'trial', text: TRIAL_TEXT }
      case 'ascend':
        enterArea(state.lastTown)
        return { kind: 'trial', text: `${args[0][0].toUpperCase()}${args[0].slice(1)} Labyrinth` }
      case 'crafting': {
        const recipes = data.areas[args[0] ?? state.area]?.[6] ?? []
        lastRecipes = recipes
        lastCraftArea = args[0] ?? state.area
        return { kind: 'craft', text: recipes.length ? `crafting recipe (${recipes.join(', ')})` : 'crafting recipe' }
      }
      case 'dir': {
        const deg = ((Number(args[0]) % 360) + 360) % 360
        return { kind: 'dir', text: DIRS[Math.floor(deg / 45)] ?? '' }
      }
      default: return null
    }
  }

  // `step`: the line is a step (not a #sub), so `onFragment` hears of it.
  function parseLine (text: string, step = false): Part[] {
    const parts: Part[] = []
    // Drop "#comment" tails (area names the route author wrote for themselves).
    const re = /\{([^}]+)\}|([^{#]+)|(#.*)/g
    let m: RegExpExecArray | null
    while ((m = re.exec(text))) {
      if (m[3]) break
      if (m[2]) {
        if (m[2].trim() || parts.length) parts.push({ kind: 'text', text: m[2] })
      } else if (m[1]) {
        const before = state.area
        const part = fragment(m[1])
        if (step) onFragment?.(m[1], before, state.area, steps.length)
        if (part) parts.push(part)
      }
    }
    // Trim trailing whitespace text.
    while (parts.length && parts[parts.length - 1].kind === 'text' && !parts[parts.length - 1].text.trim()) parts.pop()
    if (parts.length && parts[parts.length - 1].kind === 'text') {
      parts[parts.length - 1] = { kind: 'text', text: parts[parts.length - 1].text.trimEnd() }
    }
    return parts
  }

  for (const source of sources) {
    const cond: boolean[] = []
    for (const raw of source.split(/\r\n|\r|\n/)) {
      const line = raw.trim()
      if (!line) continue
      let m = /^#section\s*(.*)/.exec(line)
      if (m) {
        const n = /Act\s+(\d+)/i.exec(m[1])
        if (n) act = Number(n[1])
        if (!actStarts.has(act)) actStarts.set(act, steps.length)
        continue
      }
      if (/^#endif/.test(line)) { cond.pop(); continue }
      m = /^#(ifn?def)\s+(\S+)/.exec(line)
      if (m) {
        cond.push(m[1] === 'ifdef' ? defs.has(m[2]) : !defs.has(m[2]))
        continue
      }
      if (cond.includes(false)) continue
      m = /^#sub\s*(.*)/.exec(line)
      if (m) {
        const prev = steps[steps.length - 1]
        if (!prev) continue
        const parts = parseLine(m[1])
        const text = parts.map(p => p.text).join('')
        const lvl = /Recommended Level:\s*(\d+)/i.exec(text)
        if (lvl) prev.recommendedLevel = Number(lvl[1])
        else if (parts.length) (heldSubs ?? prev.subs).push(parts)
        continue
      }
      if (line.startsWith('#')) continue
      const areaBefore = state.area
      const parts = parseLine(line, true)
      if (!parts.length) continue
      const prev = steps[steps.length - 1]
      if (prev && isCraftOnly(parts)) {
        prev.crafts = [...(prev.crafts ?? []), ...(lastRecipes.length ? lastRecipes : [CRAFT_TEXT])]
        prev.craftsAt = lastCraftArea
        heldSubs = heldSubs ?? []
        folded.push(oldIndex++)
        continue
      }
      oldIndex++
      steps.push({ index: steps.length, act, parts, subs: heldSubs ?? [], areaBefore, areaAfter: state.area, recommendedLevel: null })
      heldSubs = null
    }
  }
  return { steps, actStarts, folded }
}

const CRAFT_TEXT = 'Crafting recipe'

// "Get {crafting}" and nothing else.
function isCraftOnly (parts: Part[]): boolean {
  const craft = parts.filter(p => p.kind === 'craft')
  return craft.length === 1 && parts.every(p => p.kind === 'craft' || (p.kind === 'text' && /^\s*get\s*$/i.test(p.text)))
}

// A step index saved before crafting steps were folded, in today's numbering.
// A saved crafting step lands on the step after it.
export function stepFromOld (route: Route, old: number): number {
  let n = 0
  for (const f of route.folded) if (f < old) n++
  return old - n
}

// The crafting recipes of the zone `step` is done in: those picked up after
// earlier steps that are still in this zone, plus the step's own when it
// doesn't leave the zone.
export function zoneCrafts (route: Route, step: number): string[] {
  const st = route.steps[step]
  if (!st) return []
  const out: string[] = []
  for (let i = step - 1; i >= 0; i--) {
    const prev = route.steps[i]
    if (prev.crafts && prev.craftsAt === st.areaBefore) out.unshift(...prev.crafts)
    if (prev.areaBefore !== st.areaBefore) break
  }
  if (st.crafts && st.craftsAt === st.areaBefore) out.push(...st.crafts)
  return [...new Set(out)]
}

// ---- progress ----

// How far ahead a zone change may move the route. Keeps a town visit or a
// detour from jumping to some later step in the same town.
const LOOKAHEAD = 14

function entersArea (step: RouteStep, areaId: string): boolean {
  return step.areaAfter === areaId && step.areaBefore !== areaId
}

function entersFightZone (step: RouteStep, data: RouteData): boolean {
  if (step.areaAfter === step.areaBefore) return false
  const row = data.areas[step.areaAfter]
  return row != null && !row[3]
}

const lastFight = new WeakMap<Route, number>()
function lastFightEntry (route: Route, data: RouteData): number {
  let i = lastFight.get(route)
  if (i == null) {
    i = route.steps.length - 1
    while (i >= 0 && !entersFightZone(route.steps[i], data)) i--
    lastFight.set(route, i)
  }
  return i
}

// The route has taken you to `areaId` before step `current` (or starts there).
function beenTo (route: Route, current: number, areaId: string, data: RouteData): boolean {
  if (current <= 0) return false
  if ((data.start?.[0] ?? route.steps[0]?.areaBefore) === areaId) return true
  const end = Math.min(current, route.steps.length)
  for (let i = 0; i < end; i++) if (route.steps[i].areaAfter === areaId) return true
  return false
}

// Returns the new current step after entering an area, or `current` when
// the area isn't the next stop on the route.
export function advanceOnEnter (route: Route, current: number, areaId: string, data: RouteData): number {
  const steps = route.steps
  const end = Math.min(steps.length, current + LOOKAHEAD)
  // Towns come up again and again: a town visit never moves the route past a
  // zone you haven't been to (a portal home mid-zone, or zones done in another
  // order, used to jump to a later town step and skip whole zones).
  // Past the last such zone (the epilogue's town steps) nothing later could
  // catch up, so there the town step is taken anyway.
  // The same goes for going back to a zone the route has already been
  // through (a waypoint back, a death in the zone you're in): a trip back
  // isn't progress, unless that zone is the route's next stop. Guy's PoE 2
  // log, 2026-12-12: dying in the Grelwood jumped to its later "Break the 3
  // runic seals", and a trip back to Freythorn skipped Ogham Village.
  const toTown = data.areas[areaId]?.[3] === true
  const back = toTown || beenTo(route, current, areaId, data)
  let skipsZone = false
  for (let i = current; i < end; i++) {
    if (entersArea(steps[i], areaId)) return skipsZone && i < lastFightEntry(route, data) ? current : i + 1
    if (back && entersFightZone(steps[i], data)) skipsZone = true
  }
  // Far ahead (skipped part of the route, or progress was lost): only trust
  // non-town areas the route hasn't been to yet, which it enters once or
  // twice at most.
  if (back) return current
  const act = actOfArea(areaId, data)
  if (act == null) return current
  for (let i = end; i < steps.length; i++) {
    if (steps[i].act > act + 1) break
    if (entersArea(steps[i], areaId)) return i + 1
  }
  return current
}

// A town visit that moved the route on, from a zone with monsters: where the
// route was, and the zone left. A portal home from the middle of a zone looks
// the same as going home once it's done (Ogham Manor's bosses log no line),
// so going back into that zone takes the route back to where it was.
export interface TownTrip { step: number, area: string }

export interface AreaMove {
  // The step before the area change, and the one the change moved it to.
  prev: number
  step: number
  from: string
  to: string
}

// The step after an area change, given the town trip it may end (Guy's PoE 2
// log, 2026-12-12: a portal home from Ogham Manor's first floor jumped to Act
// 2's "Hooded One: Vastiri Outskirts", and going back in left it there).
// When the zone is the route's next stop anyway, the move forward stands.
export function stepAfterTrip (m: AreaMove, trip: TownTrip | undefined): number {
  return trip && m.to === trip.area && m.step === m.prev ? trip.step : m.step
}

// The town trip to keep after an area change: a new one when a town visit
// from a zone with monsters moved the route on; the one before through towns
// and places off the route (a hideout, a league area); none otherwise.
export function nextTownTrip (m: AreaMove, trip: TownTrip | undefined, data: RouteData, onRoute: (areaId: string) => boolean): TownTrip | undefined {
  const toTown = data.areas[m.to]?.[3] === true
  const fromZone = onRoute(m.from) && data.areas[m.from]?.[3] !== true
  if (toTown && fromZone && m.step > m.prev) return { step: m.prev, area: m.from }
  if (trip && m.to !== trip.area && (toTown || !onRoute(m.to))) return trip
  return undefined
}

// PoE 2's acts that are a plain zone list (no guide steps yet: Acts 5 and 6
// at 1.0's launch). Their zones can be played in any order, so entering one
// ticks that zone's step only (Guy's pick): `done` keeps it, and the route
// moves on only when it was the current step, then past steps ticked before.
// LOOKAHEAD isn't used here. null: not a zone of a listed act (a town, or a
// guided act), for advanceOnEnter.
export function enterListedZone (route: Route, current: number, areaId: string, data: RouteData, listedActs: readonly number[], done: readonly number[]): { step: number, done: number[] } | null {
  if (!listedActs.length) return null
  const row = data.areas[areaId]
  if (!row || row[3] || !listedActs.includes(row[1])) return null
  const steps = route.steps
  // One zone with two ids (a story change) is one step: by name too.
  const i = steps.findIndex(s => listedActs.includes(s.act) && s.areaBefore !== s.areaAfter &&
    (s.areaAfter === areaId || (s.act === row[1] && data.areas[s.areaAfter]?.[0] === row[0])))
  if (i < 0) return null
  if (i < current) return { step: current, done: [...done] }
  // From an earlier act (the end of Act 4, or an Act 5 zone left undone),
  // the route comes to the entered zone's act first: a zone skipped in an
  // act behind never holds up the next act. Its own act's zones stay to do.
  let step = current
  const actStart = route.actStarts.get(steps[i].act) ?? i
  const curAct = steps[current]?.act
  if (current < actStart) {
    // Far behind in the guide's acts (an alt): advanceOnEnter's rules.
    if (curAct != null && !listedActs.includes(curAct) && curAct < steps[i].act - 1) return null
    step = actStart
  }
  const marks = new Set(done.filter(d => d >= step))
  marks.add(i)
  while (marks.has(step)) marks.delete(step++)
  return { step, done: [...marks].sort((a, b) => a - b) }
}

// A step moved forward by hand lands past zones already ticked out of order;
// the ticks it passes are dropped.
export function skipTicked (step: number, ticked: readonly number[]): { step: number, done: number[] } {
  const marks = new Set(ticked.filter(d => d >= step))
  while (marks.has(step)) marks.delete(step++)
  return { step, done: [...marks].sort((a, b) => a - b) }
}

// Izaro's trial-finished line while in `areaId`: the step past the
// "Complete Trial of Ascendancy" coming up in that area, or `current` when
// there is none (already ticked, trials left out of the route, or the trial
// was done early, before steps elsewhere such as a town hand-in, which stay).
export function advanceOnTrial (route: Route, current: number, areaId: string): number {
  const end = Math.min(route.steps.length, current + LOOKAHEAD)
  for (let i = current; i < end; i++) {
    const step = route.steps[i]
    if (step.areaBefore !== areaId) break
    if (step.parts.some(isTrialPart)) return i + 1
  }
  return current
}

// A boss-dead line for `kill` while in `areaId`: the step past that kill
// coming up in the area, or `current` when there is none. Steps without a
// kill in between are passed over (a crafting stop); another boss's kill
// step is never skipped, so a boss done out of order (the Harvest's three)
// leaves the route where it is.
export function advanceOnKill (route: Route, current: number, areaId: string, kill: string): number {
  const end = Math.min(route.steps.length, current + LOOKAHEAD)
  for (let i = current; i < end; i++) {
    const step = route.steps[i]
    if (step.areaBefore !== areaId) break
    const kills = step.parts.filter(p => p.kind === 'kill')
    if (kills.some(p => p.text === kill)) return i + 1
    if (kills.length) break
  }
  return current
}

// The lab steps ("Normal Labyrinth") are trial parts too; only trials count.
function isTrialPart (p: Part): boolean {
  return p.kind === 'trial' && p.text === TRIAL_TEXT
}

// The next zone with monsters the route takes you to from `current`, for the
// XP band while in town (a town's logged area level is far above its act's
// zones: Highgate logs 40 at the start of act 4).
export function nextFightZone (route: Route, current: number, data: RouteData): { areaId: string, level: number } | null {
  for (let i = current; i < route.steps.length; i++) {
    const id = route.steps[i].areaAfter
    const row = data.areas[id]
    if (row && !row[3] && row[2] > 0) return { areaId: id, level: row[2] }
  }
  return null
}

// The step's line about where to go, for the always-on pill: the first sub
// line that isn't shopping, chat commands or level notes.
const NOT_A_HINT = /^(Vendor|Buy|Put|Type|Farm Level|High chance)\b/i
export function areaHint (step: RouteStep): string | null {
  for (const sub of step.subs) {
    const text = sub.map(p => p.text).join('').replace(/\s+/g, ' ').trim()
    if (text && !NOT_A_HINT.test(text)) return text
  }
  return null
}

// Best guess of where you are on a freshly built route (options changed).
export function resyncTo (route: Route, areaId: string): number {
  const i = route.steps.findIndex(s => entersArea(s, areaId))
  return i >= 0 ? i + 1 : 0
}

// A saved step from before Acts 5 and 6 were on the route, or were laid out
// another way: past Act 4 it's the last zone's step, else the start of its act
// (a zone the guide only names, Asala's Dream), else Act 5's first.
export function stepInLateActs (route: Route, step: number, areaId: string, act: number | null = null): number {
  const from = route.actStarts.get(5)
  if (from == null || step <= from) return step
  return Math.max(from, resyncTo(route, areaId) || (route.actStarts.get(act ?? 0) ?? 0))
}

// A saved step on a route that got new steps: the nearest one taken in the
// zone you were last in, or the same number when the route has none there.
export function stepNear (route: Route, step: number, areaId: string): number {
  let best = step
  let off = Infinity
  for (const s of route.steps) {
    const d = Math.abs(s.index - step)
    if (s.areaBefore === areaId && d < off) { best = s.index; off = d }
  }
  return best
}

export function actOfArea (areaId: string, data: RouteData): number | null {
  return data.areas[areaId]?.[1] ?? null
}

// The steps to show: the current one and the next `count - 1`, leaving out
// steps already ticked ahead of it (a listed zone entered early).
export function upcoming (route: Route, current: number, count: number, ticked: readonly number[] = []): RouteStep[] {
  if (!ticked.length) return route.steps.slice(current, current + count)
  const out: RouteStep[] = []
  for (let i = current; i < route.steps.length && out.length < count; i++) {
    if (!ticked.includes(i)) out.push(route.steps[i])
  }
  return out
}

// The last `count` finished steps, oldest first.
export function behind (route: Route, current: number, count: number): RouteStep[] {
  if (count <= 0) return []
  return route.steps.slice(Math.max(0, current - count), Math.min(current, route.steps.length))
}

// How far into the current step's act you are: steps done of the act's total.
export function actProgress (route: Route, current: number): { done: number, total: number } | null {
  const step = route.steps[current]
  if (!step) return null
  const inAct = route.steps.filter(s => s.act === step.act)
  return { done: inAct.filter(s => s.index < current).length, total: inAct.length }
}

// ---- XP penalty ----

// PoE 1: no penalty while the gap to the monster level is within
// 3 + floor(level / 16). Past that the XP multiplier is
// ((L + 5) / (L + 5 + d^2.5))^1.5 where d is the gap beyond the safe range.
// (Characters 95+ get an extra penalty that doesn't matter in the campaign.)
export function xpSafeRange (charLevel: number): number {
  return 3 + Math.floor(charLevel / 16)
}

export function xpMultiplier (charLevel: number, areaLevel: number): number {
  const d = Math.max(0, Math.abs(charLevel - areaLevel) - xpSafeRange(charLevel))
  if (d === 0) return 1
  return Math.pow((charLevel + 5) / (charLevel + 5 + Math.pow(d, 2.5)), 1.5)
}

export type XpBand = 'safe' | 'edge' | 'penalty'

export interface XpState {
  band: XpBand
  // Character level minus area level: + over-levelled, − under-levelled.
  diff: number
  safeRange: number
  multiplier: number
}

// Green inside the band, amber on its last level (one more level and you
// start losing XP), red once XP is lost.
export function xpState (charLevel: number, areaLevel: number): XpState {
  const diff = charLevel - areaLevel
  const safeRange = xpSafeRange(charLevel)
  const multiplier = xpMultiplier(charLevel, areaLevel)
  const band: XpBand = multiplier < 1 ? 'penalty' : Math.abs(diff) >= safeRange ? 'edge' : 'safe'
  return { band, diff, safeRange, multiplier }
}
