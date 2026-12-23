// PoE 2's campaign route for the Campaign tool (WOKEPOET-729), from Exile-UI's
// PoE 2 act tracker guide (MIT, https://github.com/Lailloken/Exile-UI), with
// area names, levels, towns and waypoints from the game's WorldAreas table
// (scripts/game-data; a saved world_areas.json in <dir> runs offline).
//
// The guide is rewritten into the exile-leveling route syntax PoE 1's route
// uses ({enter|G1_4}, {kill|Beira}, #sub, #ifdef LEAGUE_START), so the same
// parser and the same step rules run it, and Client.txt's area ids move it on.
//
//   npm run poe2-route                       fetch both at the pinned commit
//   npm run poe2-route -- <sha>              another Exile-UI commit (rerun on its updates)
//   npm run poe2-route -- <sha> <dir>        rebuild from saved files in <dir>:
//                                            guide.json, areas.json, world_areas.json
//
// Writes public/data/poe2/campaign-route.json (fetched by poe2/campaign the
// first time PoE 2's Campaign tool or Ctrl+Space needs it, never in PoE 1).
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { gameWorldAreas } from './build-poe2-areas.mjs'

const HERE = path.dirname(fileURLToPath(import.meta.url))
const OUT = path.join(HERE, '../public/data/poe2/campaign-route.json')

// Exile-UI's guide for 1.0: Acts 5 and 6, no interludes.
const COMMIT = '1c315bb0d1fea57010a7beefb6dc12c706b26375'
const RAW = (sha, file) => `https://raw.githubusercontent.com/Lailloken/Exile-UI/${sha}/data/english/${encodeURIComponent(file)}`

// ---- areas ----

// The route's act number for an area: 1-6 for the acts, 21-23 for the
// interludes of guides from before 1.0 (20 + the interlude), 0 elsewhere.
export function chapterOf (id) {
  let m = /^G(\d+)_/i.exec(id)
  if (m && /^G\d/i.test(id)) return Number(m[1])
  m = /^P(\d+)_/i.exec(id)
  if (m) return 20 + Number(m[1])
  m = /_Act(\d+)$/i.exec(id)
  if (m) return Number(m[1])
  return 0
}

const isTownId = id => /_town$/i.test(id)

// "2 | 4" → [2, 4]
function recommendation (text) {
  const m = /^\s*(\d+)\s*\|\s*(\d+)\s*$/.exec(text ?? '')
  return m ? [Number(m[1]), Number(m[2])] : null
}

// AreaRow (route-parse.ts): [name, act, level, isTown, hasWaypoint, parentTown, crafting]
export function buildAreas (euiAreas, worldAreas) {
  const rows = Array.isArray(worldAreas) ? worldAreas : Object.values(worldAreas)
  const byLower = new Map(rows.filter(a => a.id).map(a => [String(a.id).toLowerCase(), a]))
  const areas = {}
  const recommend = {}
  const idOf = new Map()
  const towns = new Map()
  for (const a of rows) {
    if (a.id && isTownId(a.id) && chapterOf(a.id)) towns.set(chapterOf(a.id), a.id)
  }
  const add = (euiId, rec) => {
    const a = byLower.get(euiId.toLowerCase())
    if (!a) throw new Error(`area ${euiId} is not in WorldAreas`)
    const id = a.id
    idOf.set(euiId.toLowerCase(), id)
    if (areas[id]) return id
    const chapter = chapterOf(id)
    const town = isTownId(id)
    areas[id] = [String(a.name).trim(), chapter, a.area_level ?? 0, town, !!a.has_waypoint, town ? null : (towns.get(chapter) ?? null), []]
    const r = recommendation(rec)
    if (r) recommend[id] = r
    return id
  }
  for (const act of euiAreas) for (const a of act) add(a.id, a.recommendation)
  return { areas, recommend, idOf, add }
}

// ---- text ----

const ICON_TEXT = {
  skill: 'Uncut Skill Gem',
  skill2: 'Uncut Skill Gem',
  support: 'Uncut Support Gem',
  support2: 'Uncut Support Gem',
  spirit: 'Uncut Spirit Gem',
  spirit2: 'Uncut Spirit Gem',
  trans: 'Orb of Transmutation',
  alch: 'Orb of Alchemy',
  exa: 'Exalted Orb',
  regal: 'Regal Orb',
  jeweller: "Jeweller's Orb",
  artificer: "Artificer's Orb",
  gcp: "Gemcutter's Prism",
  rune: 'rune',
  'b-rune': 'rune',
  ring: 'ring',
  flasks: 'flasks',
  craft: 'crafting'
}
// Markers that only place the line on Exile-UI's map: nothing to say.
const SILENT = new Set(['checkpoint', 'in-out', 'in-out2', 'town', 'town2', 'hideout', 'skip', 'quest', 'lab'])
const SMALL = new Set(['of', 'the', 'and', 'to', 'in', 'a'])

const words = s => s.replace(/_/g, ' ').replace(/\s+/g, ' ')
export function titleCase (s) {
  return words(s).trim().split(' ').map((w, i) => (i > 0 && SMALL.has(w)) ? w : w.charAt(0).toUpperCase() + w.slice(1)).join(' ')
}

// Zones the guide sends you into without naming them, found by where it goes on
// from: the Hallowed Tombs' first side area has the waypoint it later takes to
// the Blighted Crypt.
const UNNAMED = [['side-area_1 for (img:waypoint)', 'side-area_1: areaidg5_8_2 for (img:waypoint)']]
// A note that sends you into a zone for its waypoint and back.
const DETOUR = /^\(img:in-out2\).*areaid\w+(?::| for) \(img:waypoint\)/

// The text of one guide line, in route syntax. `moves`: the line takes you
// somewhere (its last area is entered); otherwise areas are only named.
export function convertLine (raw, idOf, { moves }) {
  let line = raw.replace(/\s*;;.*$/, '').replace(/\s+/g, ' ').trim()
    .replace(/\(img:checkpoint\) -travel/g, 'checkpoint-travel')
    .replace(/^\(img:checkpoint\) to /, 'checkpoint-travel to ')
    .replace(/^find \(img:checkpoint\) \|\|/, 'find checkpoint ||')
    .replace(/ (and|with) \(img:checkpoint\)/g, ' $1 checkpoint')
    // An arena's icon before the arena's own name.
    .replace(/\(img:arena\) (?=arena\b|areaid|dreams\b|doors\b|side-area|heart_of|deserted_)/g, '')
    // Not an NPC's name: what they hold, or what you do with them.
    .replace(/\(img:quest_2\) (?=ship\b)/g, '')
    .replace(/\(img:quest_2\) (?=interactions\b)/g, 'NPC ')
    .replace(/\(img:(portal|waypoint)\) (?=areaid)/g, '(img:$1) to ')
  const ids = [...line.matchAll(/areaid(\w+)/g)]
  const moveAt = moves && ids.length ? ids[ids.length - 1].index : -1
  const out = []
  let i = 0
  const push = s => { if (s) out.push(s) }
  const areaId = euiId => {
    const id = idOf.get(euiId.toLowerCase())
    if (!id) throw new Error(`area ${euiId} in "${raw}" is not in the area list`)
    return id
  }
  while (i < line.length) {
    const rest = line.slice(i)
    let m
    if ((m = /^\(img:waypoint\) to areaid(\w+)/.exec(rest)) && i + rest.indexOf('areaid') === moveAt) {
      push(`{waypoint|${areaId(m[1])}}`)
    } else if ((m = /^areaid(\w+)/.exec(rest))) {
      push(i === moveAt ? `{enter|${areaId(m[1])}}` : `{area|${areaId(m[1])}}`)
    } else if ((m = /^\(img:waypoint\)/.exec(rest))) {
      push('{waypoint_get}')
    } else if ((m = /^\(img:portal\)/.exec(rest))) {
      push('{portal|set}')
    } else if ((m = /^\(img:quest_2\) ?(\(color:[^)]*\))?/.exec(rest))) {
      // An NPC's name follows, unless a coloured thing (an object) does.
      if (!m[1]) {
        // "lumerius's loot": the name, then the rest as text.
        const owner = /^\(img:quest_2\) ?([a-z]+(?: [a-z]+)?)(?='s )/.exec(rest)
        if (owner) {
          push(`{generic|${titleCase(owner[1])}}`)
          i += owner[0].length
          continue
        }
        const npc = /^\(img:quest_2\) ?([a-z][a-z']*(?: (?!or\b|and\b|to\b|in\b)[a-z][a-z']*)?)(?=[:,(|]|$| )/.exec(rest)
        if (npc && npc[1].trim()) {
          push(`{generic|${titleCase(npc[1])}}`)
          i += npc[0].length
          continue
        }
      } else {
        i += m[0].length - m[1].length
        continue
      }
    } else if ((m = /^\(img:(\d)\)/.exec(rest))) {
      push(`{dir|${Number(m[1]) * 45}}`)
    } else if ((m = /^\(img:arena\)/.exec(rest))) {
      push('arena')
    } else if ((m = /^\(img:([\w-]+)\) ?/.exec(rest))) {
      if (SILENT.has(m[1])) {
        // Drop the icon and the space after it.
      } else {
        push(`{quest_text|${ICON_TEXT[m[1]] ?? words(m[1])}}`)
        if (m[0].endsWith(' ')) push(' ')
      }
    } else if ((m = /^\(color:[^)]*\)(\S+)/.exec(rest))) {
      push(words(m[1]))
    } else if ((m = /^\(quest:((?:\([^()]*\)|[^()])*)\)/.exec(rest))) {
      push(`{quest_text|${words(m[1]).trim()}}`)
    } else if ((m = /^arena:([\w'.&-]+)/.exec(rest))) {
      push(`{arena|${titleCase(m[1].replace(/^boss_/, '')).replace(/&/g, '&')}}`)
    } else if ((m = /^<([^>]+)>/.exec(rest))) {
      push(`{quest_text|${words(m[1])}}`)
    } else if ((m = /^\|\|/.exec(rest))) {
      push('→')
    } else if ((m = /^(kill|defeat) /i.exec(rest)) && /^(\(img:checkpoint\) )?[a-z][\w'&.-]*/.test(rest.slice(m[0].length))) {
      // A boss: one word, its spaces written as underscores.
      const after = rest.slice(m[0].length)
      const b = /^(\(img:checkpoint\) )?([a-z][\w'&-]*)/.exec(after)
      if (b && !b[2].startsWith('arena') && !/^(the|all|duo)$/.test(b[2])) {
        push(m[1] + ' ')
        push(`{kill|${titleCase(b[2]).replace(/ & /g, ' & ')}}`)
        i += m[0].length + b[0].length
        continue
      }
      push(m[0])
    } else {
      m = /^[^({a<|kKdD]+|^./.exec(rest)
      push(words(m[0]))
    }
    i += m[0].length
  }
  let text = out.join('').replace(/\s+/g, ' ').replace(/ ,/g, ',').trim()
  text = text.replace(/^-\s*/, '').replace(/[,:]$/, '')
  // A line that is only a zone, or a zone for its waypoint: go there.
  if (/^\{enter\|[^}]+\}(?: for \{waypoint_get\})?$/.test(text)) text = `Enter ${text}`
  // First letter up, unless the line starts with a fragment.
  if (text && !text.startsWith('{')) text = text.charAt(0).toUpperCase() + text.slice(1)
  return text
}

// ---- guide ----

// One guide line, sorted: a step of its own, a note under a step, or dropped.
export function classify (raw) {
  let line = UNNAMED.reduce((l, [was, is]) => l.replace(was, is), raw.trim())
  let cond = null
  for (;;) {
    let m
    if ((m = /^leaguestart:\s*/.exec(line))) { cond = 'LEAGUE_START'; line = line.slice(m[0].length); continue }
    if ((m = /^twinkrun:\s*/.exec(line))) { cond = '!LEAGUE_START'; line = line.slice(m[0].length); continue }
    break
  }
  // About Exile-UI's own settings and timer, or the state of its guide.
  if (/\(quest:optionals\)|0\.5\.5_event|act-tracker_ends_here|using_the_timer|<guide_is_ready|semi-optimized route|turned on in the settings|^how to: rough world-map|info: \(quest:optional\) loot/.test(line)) return null
  line = line.replace(/^\(color:red\)timer-users:\s*/, '')
  if (/^\(hint\)/.test(line)) {
    const text = line.replace(/^\(hint\)[_\s-]*/, '')
    return { kind: DETOUR.test(text) ? 'detour' : 'hint', cond, text }
  }
  if (/^optional:\s*/.test(line)) return { kind: 'optional', cond, text: line.replace(/^optional:\s*/, '') }
  if (/^\(color:\w+\)info:|^how to:|^\(color:yellow\)non-linear/.test(line)) return { kind: 'note', cond, text: line }
  return { kind: 'step', cond, text: line }
}

// A line without the area name Exile-UI keeps after ";;".
const bare = text => text.replace(/\s*;;.*$/, '').trimEnd()

// A detour is a step of its own, or walking it would jump to the zone's later
// visit. It comes after the notes around it, which are about the step above.
export function detoursAsSteps (items) {
  const out = []
  let waiting = []
  for (const it of items) {
    if (it.kind !== 'hint' && it.kind !== 'detour') { out.push(...waiting); waiting = [] }
    if (it.kind === 'detour') waiting.push({ ...it, kind: 'step' }); else out.push(it)
  }
  return [...out, ...waiting]
}

// The guide breaks a long note over two lines ("skip it if" / "you find it
// along the way"): a note that stops mid-sentence takes the next one in.
export function joinNotes (items) {
  const out = []
  for (const it of items) {
    const last = out[out.length - 1]
    if (it.kind === 'hint' && last?.kind === 'hint' && last.cond === it.cond && /(?: (?:for|to|if|of|the|in)|'s)$/.test(bare(last.text))) {
      last.text = `${bare(last.text)} ${it.text}`
    } else {
      out.push({ ...it })
    }
  }
  return out
}

function wrap (cond, text) {
  if (!cond) return [text]
  return cond.startsWith('!') ? [`#ifndef ${cond.slice(1)}`, text, '#endif'] : [`#ifdef ${cond}`, text, '#endif']
}

export function buildRoute (guide, idOf, start) {
  const lines = []
  let area = start
  let chapter = -1
  for (const act of guide) {
    for (const group of act) {
      const isObj = !Array.isArray(group)
      const groupCond = isObj && group.condition?.[0] === 'league-start' ? (group.condition[1] === 'yes' ? 'LEAGUE_START' : '!LEAGUE_START') : null
      const raw = isObj ? group.lines : group
      const items = detoursAsSteps(joinNotes(raw.map(classify).filter(Boolean))).map(c => ({ ...c, cond: c.cond ?? groupCond }))
      // Notes and optional stops before the group's first step go under it.
      // A note goes under a step that's in the same route as the note:
      // notes before the group's first step wait for it, and a note for one
      // mode (league start or twink) waits for a step that mode keeps, so
      // the parser never hangs it on some earlier step. A note for both modes
      // above a step of one of them goes under that, and for the other mode
      // under the next step it has.
      const held = []
      let stepCond
      const fits = (note, cond) => note.cond == null || cond == null || note.cond === cond
      const emit = (note, cond) => lines.push(...wrap(note.cond ?? cond ?? null, `#sub ${note.text}`))
      const ch = chapterOf(area)
      if (ch && ch !== chapter) {
        chapter = ch
        lines.push(`#section Act ${ch}`)
      }
      for (const it of items) {
        if (it.kind === 'step') {
          const text = convertLine(it.text, idOf, { moves: true })
          if (!text) continue
          lines.push(...wrap(it.cond, text))
          stepCond = it.cond
          const moved = /\{(?:enter|waypoint)\|([^}]+)\}/g
          let m; let last = null
          while ((m = moved.exec(text))) last = m[1]
          // A conditional move still says where the main line goes next:
          // league start and twink lines end in the same place.
          if (last && it.cond !== '!LEAGUE_START') area = last
          for (const h of held.splice(0)) {
            if (!fits(h, stepCond)) { held.push(h); continue }
            emit(h, stepCond)
            if (h.cond == null && stepCond) held.push({ ...h, cond: stepCond === 'LEAGUE_START' ? '!LEAGUE_START' : 'LEAGUE_START' })
          }
        } else {
          const prefix = it.kind === 'optional' ? 'Optional: ' : ''
          const text = convertLine(it.text, idOf, { moves: false })
          if (!text) continue
          const note = { cond: it.cond, text: prefix + text }
          if (stepCond !== undefined && fits(note, stepCond)) emit(note, stepCond)
          else held.push(note)
        }
      }
      // Left over: under whatever step came last.
      for (const h of held) emit(h, null)
    }
  }
  return lines.join('\n') + '\n'
}

// ---- run ----

async function getJson (url) {
  const r = await fetch(url, { signal: AbortSignal.timeout(60_000) })
  if (!r.ok) throw new Error(`${url}: HTTP ${r.status}`)
  return r.json()
}

if (process.argv[1] && fileURLToPath(import.meta.url) === path.resolve(process.argv[1])) {
  // [<sha>] [<dir of saved files>]: areas from the game's files unless a dir is given.
  const [sha = COMMIT, dir] = process.argv.slice(2)
  const read = f => JSON.parse(fs.readFileSync(path.join(dir, f), 'utf8'))
  const guide = dir ? read('guide.json') : await getJson(RAW(sha, '[leveltracker] default guide 2.json'))
  const euiAreas = dir ? read('areas.json') : await getJson(RAW(sha, '[leveltracker] areas 2.json'))
  const world = dir ? read('world_areas.json') : (await gameWorldAreas()).rows
  const { areas, recommend, idOf, add } = buildAreas(euiAreas, world)
  // Areas the guide names but the area list doesn't.
  const text = JSON.stringify(guide)
  for (const m of text.matchAll(/areaid(\w+)/g)) if (!idOf.has(m[1].toLowerCase())) add(m[1])
  // The acts' zones the guide has no steps for (Deshar's second area, Library
  // of Kamasa): Ctrl+Space finds them and Client.txt names them. The app adds
  // them too (zone-list.ts); versions up to 1.330.46 don't for a guide with Act 5.
  const known = JSON.parse(fs.readFileSync(path.join(HERE, '../public/data/poe2/areas.json'), 'utf8')).areas
  for (const [id, a] of Object.entries(known)) if (a.kind === 'act' && a.act != null) add(id)
  const start = idOf.get('g1_1')
  const route = buildRoute(guide, idOf, start)
  const out = {
    source: `Exile-UI PoE 2 act tracker guide (MIT), https://github.com/Lailloken/Exile-UI/tree/${sha}; areas from the game's WorldAreas table`,
    commit: sha,
    start: [start, idOf.get('g1_town')],
    areas,
    recommend,
    route
  }
  fs.mkdirSync(path.dirname(OUT), { recursive: true })
  fs.writeFileSync(OUT, JSON.stringify(out, null, 1) + '\n')
  console.log(`${Object.keys(areas).length} areas, ${route.split('\n').filter(l => l && !l.startsWith('#')).length} steps → ${path.relative(process.cwd(), OUT)}`)
}
