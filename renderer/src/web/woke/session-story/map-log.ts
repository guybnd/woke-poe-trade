// Each map you run, read from Client.txt: time inside, deaths, level-ups, the
// league NPCs that spoke, and the character. Pure: no Vue or IO.
//
// The log has no character on a zone line: after the game starts, the first
// death or level-up decides (my-char.ts), kept between runs. Kills, XP and
// loot aren't logged.
import { lineTime } from '../campaign/log-tail'
import { parseLogLine, speakerOf } from '../campaign/log-parse'
import { mapNameFromArea } from '../shared/map-areas'
import { areaRules } from '../shared/area-rules'
import { PlayLog, runMs } from '../shared/play-log'
import { LOGBOOK_ITEM, STORY_RULES, isLogbookKey } from './logbook-runs'
import { isSkippedArea, knownAreaName } from '../shared/skip-areas'
import { NIGHT_GAP_MS } from './story'
import { MyChar, isGameStart } from './my-char'
import { ITEM_BY_REF } from '@/assets/data'
import type { BaseType } from '@/assets/data/interfaces'
import { dataUniqueName } from '../shared/item-identity'
import type { MapRecord } from '../shared/map-history'

// Map records and their saved days live in shared/map-history.ts (Net worth
// reads them too).
export { MAX_MAPS, isMapRecord, keepMap } from '../shared/map-history'
export type { MapRecord }

// Maps the "faster than usual" figure averages over.
export const USUAL_OF = 10

// Class and level come with a level-up, not with a death.
export interface CharInfo { name: string, className: string | null, level: number | null }

// Who speaks, and the mechanic it means. Checked against a real Client.txt.
const NPCS: Array<[RegExp, string]> = [
  [/^Einhar\b/, 'Einhar'],
  [/^Alva\b/, 'Alva'],
  [/^Niko\b/, 'Niko'],
  [/^Jun\b/, 'Jun'],
  [/^The Envoy$/, 'Envoy'],
  [/^Strange Voice$/, 'Delirium'],
  [/^Sister Cassia$/, 'Blight'],
  [/^Zana\b/, 'Zana'],
  [/^Oshabi$/, 'Harvest'],
  [/^(Tujen|Rog|Dannig|Gwennen)\b/, 'Expedition']
]

// Stepping into a Mirage reloads the same map instance, and only the
// loading screen tells: "[LOADING SCREEN] (Mirage of Fortress) Duration = …".
// Checked against a real Client.txt.
const MIRAGE_RE = /\[INFO Client \d+\] \[LOADING SCREEN\] \(Mirage of [^)]+\)/
export const MIRAGE = 'Mirage'

export function isMirageLoad (line: string): boolean {
  return MIRAGE_RE.test(line)
}

// A Settlers fallen star in a map opens Starfall Crater (the Black Knight):
// its own area with its own seed, then back to the map's seed. It stays in the
// run as a side area (`staysInRun`). Checked against a real Client.txt.
export const STARFALL = 'Starfall Crater'

export function isStarfallArea (areaId: string): boolean {
  return /^SettlersBossFallenStar/i.test(areaId)
}

// Every name the log can put on a map, for the chips' icons (ui/game-icons.ts).
export function logLabels (): string[] {
  return [...NPCS.map(([, label]) => label), MIRAGE, STARFALL]
}

export function npcOf (speaker: string): string | null {
  for (const [re, label] of NPCS) if (re.test(speaker)) return label
  return null
}

// "T16" for area levels 68-83, else the level.
// `name`: the map's, so PoE 2's league areas show their level, not a tier.
export function tierText (areaLevel: number, name?: string): string {
  const r = areaRules()
  if (r) return r.tierText(areaLevel, name)
  return areaLevel >= 68 && areaLevel <= 83 ? `T${areaLevel - 67}` : `Level ${areaLevel}`
}

export interface MapLogEvents {
  // Out of a map into the hideout or town (again, after a portal back in).
  onLeave: (rec: MapRecord) => void
  // The map is over: another map started, or the night ended.
  onDone: (rec: MapRecord) => void
  // Into a map (a new one, or back through a portal).
  onEnter?: () => void
}

export class MapLog {
  current: MapRecord | null = null
  char: CharInfo | null = null
  private inMap = false
  private since = 0
  // The next "You have entered" names the map just generated.
  private naming = false
  // Where you are and for how long; which map run each area is (side areas of
  // the current map, a portal back into one from the hideout).
  private readonly log = new PlayLog(STORY_RULES)
  // Whether `char` is decided since the game started.
  private who = new MyChar()

  constructor (private readonly events: MapLogEvents) {}

  // Inside a counted map right now (not a vault on the skip list), and since when
  // (this time through the portal). Read by the glance bar.
  get inCountedMap (): boolean { return this.inMap && !!this.current && !this.skipped }
  get enteredThisTime (): number { return this.since }
  // The map's time before that. It counts the AFK since as time you didn't
  // have, so this plus the time since is the map's time so far.
  get timeBefore (): number {
    return this.current ? this.current.mapMs - Math.max(0, (this.log.current?.from ?? 0) - this.since) : 0
  }

  // AFK right now, since then: the map's time stands still.
  get afkSince (): number | null { return this.log.current?.afk ? this.log.current.from : null }

  // Time of the last line read.
  get lastAt (): number { return this.log.lastAt ?? 0 }

  feed (line: string, fallbackAt: number): void {
    const at = lineTime(line) ?? fallbackAt
    // The game was closed, or nothing was written for a long time: the map
    // ended with the last line, not whenever the next one comes.
    if (this.lastAt && at - this.lastAt >= NIGHT_GAP_MS) this.finish(this.lastAt)
    if (isGameStart(line)) this.who.start()
    const ev = parseLogLine(line)
    const last = this.lastAt
    const ended = this.log.feed(line, at, ev)
    if (this.current) this.current.mapMs += runMs(ended, this.current.key)
    if (ev?.kind === 'opening') {
      // The game closed (a crash, a restart): the stretch inside ends with the
      // last line, but the map goes on if you're back in it soon (the same
      // instance is the same run; a long gap or another map ends it).
      this.pause(last || at)
      return
    }
    const step = this.log.entered
    if (ev?.kind === 'area' && step) {
      this.naming = false
      if (step.kind === 'side' && step.runKey != null && step.runKey === this.current?.key) {
        if (isStarfallArea(ev.areaId)) this.mark(STARFALL)
        if (!this.inMap) this.enter(at)
        return
      }
      if (step.kind === 'map') {
        // A vault on the skip list is still saved (Map history can show it),
        // but gets no toast and fires no map entry: see `skipped`.
        const known = knownAreaName(ev.areaId)
        const key = step.key
        if (this.current?.key !== key) {
          this.finish(at)
          this.current = {
            key,
            name: known ?? mapNameFromArea(ev.areaId),
            areaLevel: ev.areaLevel,
            enteredAt: at,
            leftAt: at,
            mapMs: 0,
            deaths: 0,
            npcs: [],
            char: this.char?.name ?? null,
            className: this.char?.className ?? null,
            charLevel: this.char?.level ?? null,
            levelsGained: 0
          }
          this.naming = true
        }
        // Back from a side area: still the same stretch inside.
        if (!this.inMap) this.enter(at)
        return
      }
      this.leave(at)
      return
    }
    if (ev?.kind === 'zone') {
      // "You have entered Strand." names the map just generated.
      if (this.naming && this.inMap && this.current) {
        this.current.name = ev.name
      }
      this.naming = false
      return
    }
    if (ev?.kind === 'level') {
      if (!this.isMe(ev.charName)) return
      this.char = { name: ev.charName, className: ev.className, level: ev.level }
      const cur = this.current
      if (this.inMap && cur) {
        if (cur.char !== ev.charName) this.runOn(cur, ev.charName, ev.className, ev.level - 1)
        // Set by a death first (no class or level then): fill them in now.
        else if (cur.charLevel == null) {
          cur.className ??= ev.className
          cur.charLevel = ev.level - 1 - cur.levelsGained
        }
        cur.levelsGained++
      }
      return
    }
    if (ev?.kind === 'death') {
      const slain = ev.charName
      if (!this.isMe(slain)) return
      if (this.char?.name !== slain) this.char = { name: slain, className: null, level: null }
      const cur = this.current
      if (this.inMap && cur) {
        if (cur.char !== slain) this.runOn(cur, slain, null, null)
        cur.deaths++
      }
      return
    }
    if (ev) return
    const speaker = speakerOf(line)
    const npc = speaker && /\[INFO Client \d+\]/.test(line) ? npcOf(speaker) : isMirageLoad(line) ? MIRAGE : null
    if (npc && this.inMap) this.mark(npc)
  }

  // A death or level-up of `name`: yours, or a party member's (my-char.ts).
  private isMe (name: string): boolean {
    this.who.name = this.char?.name ?? null
    return this.who.seen(name)
  }

  // The map turns out to be run on another character than the one known when
  // it started (none yet, or one from before the game started).
  private runOn (rec: MapRecord, name: string, className: string | null, level: number | null): void {
    rec.char = name
    rec.className = className
    rec.charLevel = level
  }

  // Adds a mechanic to the map you're in, once.
  private mark (label: string): void {
    if (this.current && !this.current.npcs.includes(label)) this.current.npcs.push(label)
  }

  // The current record is an area on the skip list (a vault): kept, never toasted.
  private get skipped (): boolean {
    return !!this.current && isSkippedArea(this.current.name)
  }

  // Into the current map (or one of its side areas) through a portal.
  private enter (at: number): void {
    this.inMap = true
    if (!this.skipped) this.events.onEnter?.()
    this.since = at
  }

  private leave (at: number): void {
    if (!this.inMap || !this.current) return
    this.current.leftAt = at
    this.inMap = false
    if (!this.skipped) this.events.onLeave(this.current)
  }

  // Out of the map without leaving it (the game closed): no toast.
  private pause (at: number): void {
    if (!this.inMap || !this.current) return
    this.current.leftAt = at
    this.inMap = false
  }

  // Ends the current map (the night is over, or another map started).
  finish (at: number): void {
    const open = this.log.current
    if (this.inMap && this.current) {
      if (open && at > open.from) this.current.mapMs += runMs([{ ...open, to: at }], this.current.key)
      this.current.leftAt = at
      this.inMap = false
    }
    const done = this.current
    this.current = null
    if (done) this.events.onDone(done)
  }
}

// Mean time of the last few finished maps before this one, or null with too few.
export function usualMapMs (history: readonly MapRecord[], n = USUAL_OF): number | null {
  // Maps only: a logbook run isn't timed against waystones.
  const recent = history.filter(m => m.mapMs > 30_000 && !isSkippedArea(m.name) && !isLogbookKey(m.key)).slice(0, n)
  if (recent.length < 3) return null
  return recent.reduce((s, m) => s + m.mapMs, 0) / recent.length
}

// The item a run shows as: a logbook run its logbook (logbook-runs.ts), a map its map.
// Whether a run's row is an item's (its waystone, map or logbook): not a
// PoE 2 league castle, which has no item to price.
export function runIsItem (m: Pick<MapRecord, 'name'>): boolean {
  return !areaRules()?.notItem?.(m.name)
}

export function runItemName (m: Pick<MapRecord, 'key' | 'name' | 'areaLevel'>): string {
  return isLogbookKey(m.key) ? LOGBOOK_ITEM : mapItemName(m.name, undefined, m.areaLevel)
}

// The item a map run's name is: "Strand" is the "Strand Map" base, but a
// unique map logs its own name ("Maelström of Chaos", "Cortex"), and is that
// unique. A name the data doesn't know keeps the base's form.
export function mapItemName (
  name: string,
  lookup: (ns: BaseType['namespace'], name: string) => readonly BaseType[] | undefined = ITEM_BY_REF,
  areaLevel?: number
): string {
  const r = areaRules()
  if (r) return r.mapItem(name, areaLevel)
  if (lookup('AREA', name)?.length) return `${name} Map`
  if (lookup('UNIQUE', dataUniqueName(name))?.some(u => u.unique?.base === 'Map')) return name
  return `${name} Map`
}
