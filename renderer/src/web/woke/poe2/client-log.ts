// PoE 2's Client.txt lines (WOKEPOET-729, wave 1 F2). Loaded only when the
// overlay runs for PoE 2 (web/woke/game.ts): PoE 1 keeps campaign/log-parse.ts
// as it is. The full catalogue, with where each line was seen and what is
// still unverified, is in client-log.md beside this file.
//
// What differs from PoE 1:
// - No "You have entered <zone>." line. The zone's name comes from the scene
//   line, "[SCENE] Set Source [<name>]", right after "Generating level ...".
// - The scene line also names screens that aren't zones: "(null)" between
//   scenes, "(unknown)" at character select and full-screen panels, "Act <n>"
//   while the world map is open, "Atlas" on the endgame map. Closing the
//   world map logs the zone's name again, so a zone line here means "you are
//   in <name>", not "you just came in": count entries by the area line.
// Everything else (level up, death, whispers, AFK, joined/left, trade
// results) reads as in PoE 1. English client lines only, like PoE 1's.
import type { LogEvent } from '../campaign/log-parse'

export type Poe2LogEvent =
  // A new instance: the area id ("G1_4", "G1_town", "MapBluff"), its level
  // and seed. Going back through a portal logs the same seed again.
  { kind: 'area', areaId: string, areaLevel: number, seed?: string } |
  // The current scene's display name ("The Grelwood").
  { kind: 'zone', name: string } |
  // A scene line that isn't a zone (see SCREENS).
  { kind: 'screen', name: string } |
  { kind: 'level', charName: string, className: string, level: number } |
  { kind: 'death', charName: string, suicide: boolean } |
  { kind: 'whisper', to: boolean, charName: string, guild: string | null, body: string } |
  { kind: 'afk', mode: 'afk' | 'dnd', on: boolean, reply: string | null } |
  { kind: 'party', charName: string, joined: boolean } |
  { kind: 'trade', accepted: boolean }

// The part after "[INFO Client 1234] ". The hex field can lose a leading zero,
// so it isn't matched on.
const BODY_RE = /\[[A-Z]+ Client \d+\] (.*?)\s*$/

const AREA_RE = /^Generating level (\d+) area "([^"]+)"(?: with seed (\d+))?$/
const SCENE_RE = /^\[SCENE\] Set Source \[(.*)\]$/
const ENTERED_RE = /^: You have entered (.+?)\.?$/
const LEVEL_RE = /^: (\S+) \(([^)]+)\) is now level (\d+)$/
const DEATH_RE = /^: (\S+) has (been slain|committed suicide)\.$/
const FROM_RE = /^@From (?:<(.+?)> )?(.+?): (.*)$/
const TO_RE = /^@To (?:<(.+?)> )?(.+?): (.*)$/
const AFK_RE = /^: (AFK|DND) mode is now (ON|OFF)\.?(?: Autoreply "(.*)")?$/
const PARTY_RE = /^: (\S+) has (joined|left) the area\.$/
const TRADE_RE = /^: Trade (accepted|cancelled)\.$/

// Scene names that are screens, not zones.
const SCREENS = /^(?:\(null\)|\(unknown\)|Act \d+|Interlude(?: \d+)?|Atlas)$/

export function isScreen (scene: string): boolean {
  return SCREENS.test(scene)
}

export function parsePoe2Line (line: string): Poe2LogEvent | null {
  const body = BODY_RE.exec(line)?.[1]
  if (!body) return null
  let m: RegExpExecArray | null
  if (body.startsWith('[')) {
    m = SCENE_RE.exec(body)
    if (!m) return null
    // Some names come with a space before the bracket ("[Sel Khari Sanctuary ]").
    const name = m[1].trim()
    return isScreen(name) ? { kind: 'screen', name } : { kind: 'zone', name }
  }
  if ((m = AREA_RE.exec(body))) return { kind: 'area', areaLevel: Number(m[1]), areaId: m[2], seed: m[3] }
  if (body.startsWith('@')) {
    if ((m = FROM_RE.exec(body))) return { kind: 'whisper', to: false, guild: m[1] ?? null, charName: m[2], body: m[3] }
    if ((m = TO_RE.exec(body))) return { kind: 'whisper', to: true, guild: m[1] ?? null, charName: m[2], body: m[3] }
    return null
  }
  // System lines only from here: player chat (#, $, %, &) can't pass as one.
  if (!body.startsWith(': ')) return null
  if ((m = LEVEL_RE.exec(body))) return { kind: 'level', charName: m[1], className: m[2], level: Number(m[3]) }
  if ((m = DEATH_RE.exec(body))) return { kind: 'death', charName: m[1], suicide: m[2] !== 'been slain' }
  if ((m = AFK_RE.exec(body))) return { kind: 'afk', mode: m[1] === 'AFK' ? 'afk' : 'dnd', on: m[2] === 'ON', reply: m[3] ?? null }
  if ((m = PARTY_RE.exec(body))) return { kind: 'party', charName: m[1], joined: m[2] === 'joined' }
  if ((m = TRADE_RE.exec(body))) return { kind: 'trade', accepted: m[1] === 'accepted' }
  // Not seen in PoE 2 yet; read like PoE 1's if it ever shows up.
  if ((m = ENTERED_RE.exec(body))) return { kind: 'zone', name: m[1] }
  return null
}

// The shared area / zone / level reading every module gets (shared/game-log.ts).
export function poe2LogEvent (line: string): LogEvent | null {
  const ev = parsePoe2Line(line)
  if (!ev) return null
  if (ev.kind === 'area' || ev.kind === 'zone' || ev.kind === 'level') return ev
  return null
}
