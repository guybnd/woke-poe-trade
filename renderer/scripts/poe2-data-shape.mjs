// What every PoE 2 data file looks like (its shape) and which ids it holds, so a
// data refresh (scripts/refresh-poe2-all.mjs, WOKEPOET-736: PoE 2 1.0 on Dec 11)
// can say what a new game version added and removed, and stop when a file's
// shape changes: a reader built for the old shape could quietly read nothing.
//
// A shape is a sorted list of "path: type" lines, one per field and type seen
// anywhere in the file: "areas.*.level: number", "nodes[].stats[]: string".
// `*` is a keyed list (one entry per area, unique, class...), `[]` an array.
// Keyed lists must be named in FILES below (`maps`), or each new id would read
// as a new field. testing/fixtures/poe2-data-shapes.json holds the shapes the
// readers expect; poe2-data-shapes.test.ts holds the shipped data to them.
import fs from 'fs'
import path from 'path'
import { fileURLToPath } from 'url'

export const RENDERER = path.join(path.dirname(fileURLToPath(import.meta.url)), '..')
export const ROOT = path.join(RENDERER, '..')
export const SHAPES_FILE = path.join(ROOT, 'testing/fixtures/poe2-data-shapes.json')

const typeOf = (v) => v === null ? 'null' : Array.isArray(v) ? 'array' : v instanceof RegExp ? 'regexp' : typeof v

/** Every "path: type" in `value`. `maps`: paths whose object is a keyed list. */
export function shapeOf (value, maps = [], at = '', out = new Set()) {
  const t = typeOf(value)
  out.add(`${at || '.'}: ${t}`)
  if (t === 'array') {
    for (const v of value) shapeOf(v, maps, `${at}[]`, out)
  } else if (t === 'object') {
    // A keyed list: named in `maps`, or every key a number (node ids).
    const ks = Object.keys(value)
    const keyed = maps.includes(at) || (ks.length > 0 && ks.every(k => /^\d+$/.test(k)))
    for (const [k, v] of Object.entries(value)) shapeOf(v, maps, keyed ? `${at}.*` : at ? `${at}.${k}` : k, out)
  }
  return out
}

const sorted = (set) => [...set].sort()

/** Lines only in `before` (removed) and only in `after` (added). */
export function compareShapes (before, after) {
  const a = new Set(before)
  const b = new Set(after)
  return { removed: before.filter(l => !b.has(l)), added: after.filter(l => !a.has(l)) }
}

const keys = (o) => Object.keys(o ?? {})
const ndjson = (text) => text.split(/\r?\n/).filter(l => l.trim()).map(l => JSON.parse(l))

/** A JSON array or ndjson file read as rows. */
const rows = (text) => text.trimStart().startsWith('[') ? JSON.parse(text) : ndjson(text)

// client_strings.js is a plain `export default { ... }` with no imports of its
// own: run it as a function body (a dynamic import of a copy trips vitest).
function readModule (file) {
  const text = fs.readFileSync(file, 'utf8')
  if (!/^export default /m.test(text)) throw new Error(`${file}: no "export default"`)
  // eslint-disable-next-line no-new-func
  return new Function(text.replace(/^export default /m, 'return '))()
}

// Each file the refresh writes: how to read it, its keyed lists, and the id
// lists the report compares (name -> ids, with each id's value to spot changes).
const P2 = 'renderer/public/data/poe2'
const byKey = (o) => Object.fromEntries(Object.entries(o ?? {}).map(([k, v]) => [k, JSON.stringify(v)]))
/**
 * [id, value] pairs as an id list. An id that repeats (one unique on several
 * bases, a trade id listed twice) gets " #2", " #3"... in the order of its
 * values, so every row counts and a reordered source changes nothing.
 */
export function idList (pairs) {
  const groups = new Map()
  for (const [id, value] of pairs) groups.set(id, [...(groups.get(id) ?? []), value])
  const out = {}
  for (const [id, values] of groups) {
    if (values.length === 1) { out[id] = values[0]; continue }
    values.sort().forEach((v, i) => { out[i ? `${id} #${i + 1}` : id] = v })
  }
  return out
}
const byField = (list, idOf) => idList(list.map(o => [idOf(o), JSON.stringify(o)]))
const joinLines = (o) => (o.lines ?? []).join(' / ')

export const FILES = {
  [`${P2}/bespoke-pools.json`]: { maps: [], ids: j => ({ 'grip mods': byField(j.grip, o => `${o.lord}: ${joinLines(o)}`), 'lich mods': byField(j.lich, joinLines), 'lich skills': idList(j.lichSkills.map(n => [String(n), ''])) }) },
  [`${P2}/affinities.json`]: { maps: [], ids: j => ({ affinities: byField(j.list, o => `${o.tier} ${o.name}`) }) },
  [`${P2}/areas.json`]: { maps: ['areas'], ids: j => ({ areas: byKey(j.areas) }), version: j => j.version },
  [`${P2}/filter-names.json`]: { maps: ['renamed'], ids: j => ({ 'filter bases': idList(j.bases.map(n => [n, ''])), 'filter classes': idList(j.classes.map(n => [n, ''])), 'renamed bases': byKey(j.renamed) }), version: j => j.version },
  [`${P2}/bosses.json`]: { maps: ['bosses', 'areas'], ids: j => ({ bosses: byKey(j.bosses), 'boss areas': byKey(j.areas) }) },
  [`${P2}/uniques.json`]: { maps: ['uniques'], ids: j => ({ uniques: byKey(j.uniques) }) },
  [`${P2}/item-text.json`]: { maps: ['gems', 'stackables', 'flasks'], ids: j => ({ gems: byKey(j.gems), stackables: byKey(j.stackables), flasks: byKey(j.flasks ?? {}) }) },
  [`${P2}/campaign-route.json`]: {
    maps: ['areas', 'recommend'],
    ids: j => ({
      'route areas': byKey(j.areas),
      'route steps': idList(j.route.split('\n').filter(l => l.trim() && !l.startsWith('#')).map(l => [l.trim(), '']))
    }),
    version: j => j.commit?.slice(0, 7)
  },
  [`${P2}/passive-tree.json`]: {
    maps: ['groups', 'overrides'],
    ids: j => ({
      'tree nodes': byField(j.nodes, n => `${n.id} ${n.name ?? ''}`.trim()),
      classes: byField(j.classes, c => c.name),
      ascendancies: byField(j.classes.flatMap(c => c.ascendancies), a => `${a.id} ${a.name ?? ''}`.trim())
    }),
    version: j => j.version
  },
  [`${P2}/mod-tiers.json`]: {
    maps: ['classes'],
    ids: j => {
      const mods = []
      for (const [page, c] of Object.entries(j.classes)) {
        for (const m of c.mods) mods.push([`${page}: ${j.texts[m[3]]?.replace(/\n/g, ' / ')}`, JSON.stringify(m.map((v, i) => i === 3 ? j.texts[v] : i === 4 ? j.words[v] : v))])
      }
      return { 'gear pages': byKey(j.classes), 'gear mods': idList(mods) }
    }
  },
  [`${P2}/explicit-pools.json`]: { maps: ['kinds'], ids: j => ({ 'explicit pools': Object.fromEntries(Object.entries(j.kinds).map(([k, v]) => [k, `${v.cls} ${v.tag}: ${v.ids.length}`])) }) },
  [`${P2}/waystone-mods.json`]: { maps: [], ids: j => ({ 'waystone mods': byField(j.waystone, joinLines), 'tablet mods': byField(j.tablet, o => `${o.name ?? ''}: ${joinLines(o)}`) }) },
  [`${P2}/maps.json`]: { maps: [], ids: j => ({ 'endgame maps': byField(j.maps, o => `${o.name}: ${(o.bosses ?? []).join(', ')}`) }) },
  [`${P2}/corruption.json`]: { maps: [], ids: j => ({ 'vaal orb enchantments': byField(j.enchants, o => `${o.text} (${Object.keys(o.on).join(', ')})`) }) },
  // Special corruptions (Craft): built from saved poe2db pages, not by the refresh.
  [`${P2}/corruption-special.json`]: { maps: ['cultivation'], ids: j => ({ 'cultivated uniques': Object.fromEntries(Object.entries(j.cultivation).map(([k, v]) => [k, v.join(' / ')])), 'upgraded enchantments': byField(j.upgrades, o => `${o.text} (${o.on.join(', ')})`) }) },
  // Forgemarks (Craft): the Bloodforged suffixes per class page, built from saved poe2db pages, not by the refresh.
  [`${P2}/emotions.json`]: { maps: [], ids: j => ({ 'liquid emotions': Object.fromEntries(j.emotions.map(e => [e.name, Object.entries(e.adds).map(([c, l]) => `${c}: ${l.map(a => a[2]).join(' | ')}`).join(' / ')])) }) },
  [`${P2}/forgemarks.json`]: { maps: ['blood'], ids: j => ({ 'bloodforged mods': Object.fromEntries(Object.entries(j.blood).map(([k, v]) => [k, v.map(r => `${r.text} (${r.vials.join(', ')})`).join(' / ')])) }) },
  [`${P2}/base-drops.json`]: { maps: ['drops', 'reqs', 'implicits', 'weapons'], ids: j => ({ 'base drop levels': Object.fromEntries(Object.entries(j.drops).map(([k, v]) => [k, String(v)])) }) },
  // Day-one stand-in prices (scripts/gen-poe2-day1-prices.mjs), not built by the refresh.
  [`${P2}/day1-prices.json`]: { maps: [], ids: j => ({ 'day-one prices': idList(j.items.map(r => [`${r[0]}: ${r[1]}${r[2] ? ` (${r[2]})` : ''}`, String(r[3])])) }), version: j => j.league },
  // The trade site's exchange groups (scripts/poe2-exchange-groups.mjs, written by poe2-trade-sync.mjs).
  [`${P2}/exchange-groups.json`]: { maps: [], ids: j => ({ 'exchange groups': idList(j.groups.flatMap(g => g.names.map(n => [`${g.id}: ${n}`, g.label]))) }) },
  [`${P2}/gem-levels.json`]: { maps: ['gems'], ids: j => ({ 'gem levels': byKey(j.gems) }) },
  // The game's keywords and the phrases it links (scripts/build-keywords.mjs).
  [`${P2}/keywords.json`]: { maps: ['k'], ids: j => ({ keywords: byKey(j.k), 'linked phrases': idList(j.p) }), version: j => j.v },
  // Skills that items and passives grant (scripts/build-poe2-granted-skills.mjs, then build-item-skills.mjs), not built by the refresh.
  [`${P2}/granted-skills.json`]: { maps: ['uniques', 'bases', 'passives'], ids: j => ({ 'uniques that grant a skill': byKey(j.uniques), 'bases that grant a skill': byKey(j.bases), 'passives that grant a skill': byKey(j.passives) }) },
  [`${P2}/item-skills.json`]: { maps: ['gems', 'levels'], ids: j => ({ 'skills only items grant': byKey(j.gems), 'their levels': byKey(j.levels) }) },
  // Unique lines the trade site has no filter for (test/woke/unique-mod-sweep.test.ts).
  [`${P2}/unique-no-trade.json`]: { maps: [], ids: j => ({ 'unique lines with no trade filter': idList(j.lines.map(l => [l, true])) }) },
  // Quest items (scripts/build-quest-items.mjs).
  [`${P2}/quest-items.json`]: { maps: [], ids: j => ({ 'quest items': byField(j.items, o => o.name) }), version: j => j.patch },
  [`${P2}/trials.json`]: { maps: [], ids: j => ({ 'trial of chaos mods': byField(j.chaos, o => `${o.name} (tier ${o.tier})`), 'sekhemas afflictions': byField(j.afflictions, o => o.name) }) },
  [`${P2}/expedition-mods.json`]: { maps: [], ids: j => ({ 'remnant mods': byField(j.remnant, o => o.id), 'logbook island mods': byField(j.island, joinLines) }) },
  [`${P2}/en/items.ndjson`]: { read: ndjson, maps: [], ids: r => ({ items: byField(r, o => `${o.namespace}:${o.name}${o.unique?.base ? ` (${o.unique.base})` : ''}`) }) },
  [`${P2}/en/stats.ndjson`]: {
    read: ndjson,
    maps: [],
    ids: r => ({ stats: idList(r.flatMap(o => ('stats' in o ? o.stats : [o]).map(s => [s.ref, JSON.stringify(s)]))) })
  },
  [`${P2}/en/client_strings.js`]: { module: true, maps: ['.'], ids: j => ({ 'client strings': Object.fromEntries(keys(j).map(k => [k, String(j[k])])) }) },
  'testing/fixtures/poe2-trade2/stats.json': { read: rows, maps: [], ids: r => ({ 'trade stats': idList(r.map(([id, text]) => [id, text])) }) },
  'testing/fixtures/poe2-trade2/items.json': { read: rows, maps: [], ids: r => ({ 'trade items': idList(r.map(row => [row.slice(0, 3).filter(Boolean).join(' | '), JSON.stringify(row)])) }) },
  'testing/fixtures/poe2-trade2/static.json': { read: rows, maps: [], ids: r => ({ 'trade exchange': idList(r.map(row => [`${row[0]} | ${row[1]}`, row[2]])) }) }
}

// client_strings.js is one flat object: its keys are the wording ids, so the
// whole file is one keyed list ('.' above); a string turning into a RegExp
// still shows as a changed shape through the type.
function moduleShape (value) {
  const out = new Set(['.: object'])
  for (const v of Object.values(value)) out.add(`.*: ${typeOf(v)}`)
  return out
}

/** Reads one file of FILES (`rel` from the repo root): its parsed value, shape and ids. */
export async function readDataFile (rel, root = ROOT) {
  const spec = FILES[rel]
  if (!spec) throw new Error(`${rel} is not a PoE 2 data file the refresh knows`)
  const file = path.join(root, rel)
  if (!fs.existsSync(file)) return null
  const value = spec.module ? readModule(file) : (spec.read ?? JSON.parse)(fs.readFileSync(file, 'utf8'))
  return {
    shape: sorted(spec.module ? moduleShape(value) : shapeOf(value, spec.maps)),
    ids: spec.ids(value),
    version: spec.version?.(value) ?? null
  }
}

/** Ids added, removed and changed between two id lists ({ id: value }). */
export function compareIds (before = {}, after = {}) {
  return {
    added: Object.keys(after).filter(k => !(k in before)),
    removed: Object.keys(before).filter(k => !(k in after)),
    changed: Object.keys(after).filter(k => k in before && before[k] !== after[k])
  }
}

/** The shapes of every file, as the baseline file stores them. */
export async function currentShapes (root = ROOT) {
  const out = {}
  for (const rel of Object.keys(FILES)) {
    const d = await readDataFile(rel, root)
    if (d) out[rel] = d.shape
  }
  return out
}

export function readShapes () {
  return JSON.parse(fs.readFileSync(SHAPES_FILE, 'utf8'))
}

export function writeShapes (shapes) {
  const lines = Object.entries(shapes).map(([file, shape]) => `  ${JSON.stringify(file)}: [\n${shape.map(l => `    ${JSON.stringify(l)}`).join(',\n')}\n  ]`)
  fs.writeFileSync(SHAPES_FILE, `{\n${lines.join(',\n')}\n}\n`)
}

// ---- poe.ninja ----
// The fields ninja.ts reads from poe.ninja's PoE 2 replies. A live reply
// missing one of these (or giving it another type) breaks every PoE 2 price.
export const NINJA_READ = {
  exchange: ['core: object', 'core.primary: string', 'core.rates: object', 'core.rates.chaos: number', 'items: array', 'items[].id: string', 'items[].name: string', 'lines: array', 'lines[].id: string', 'lines[].primaryValue: number'],
  item: ['core: object', 'core.primary: string', 'core.rates: object', 'core.rates.chaos: number', 'lines: array', 'lines[].name: string', 'lines[].primaryValue: number']
}

// Fields ninja.ts reads but does without: the Exalted Orb's row from the rate
// (Currency only),
// traded volume (thin prices), unique bases, listing counts.
export const NINJA_SOFT = {
  exchange: ['core.rates.exalted: number', 'lines[].volumePrimaryValue: number'],
  item: ['lines[].baseType: string', 'lines[].listingCount: number']
}

/** A poe.ninja reply's shape, for the fields the readers care about and anything new. */
export function ninjaShape (reply) {
  // core.rates is keyed by currency: name the two rates the reader uses.
  const out = shapeOf(reply, ['core.rates']).add('core.rates.chaos: ' + typeOf(reply?.core?.rates?.chaos))
  if (reply?.core?.rates?.exalted !== undefined) out.add('core.rates.exalted: ' + typeOf(reply.core.rates.exalted))
  return sorted(out)
}

/** The type lists in background/poe2/ninja.ts, read from its source (a TS file). */
export function ninjaTypes (root = ROOT) {
  const ts = fs.readFileSync(path.join(root, 'renderer/src/web/background/poe2/ninja.ts'), 'utf8')
  const exchange = ts.match(/POE2_BASE_EXCHANGE_TYPES = \[([^\]]*)\]/)?.[1]
  const item = ts.match(/POE2_ITEM_TYPES: Record<string, string> = \{([^}]*)\}/)?.[1]
  if (!exchange || !item) throw new Error('could not find POE2_BASE_EXCHANGE_TYPES / POE2_ITEM_TYPES in ninja.ts')
  // Then the trade site's exchange groups, as ninja.ts poe2ExchangeTypes adds them.
  const base = [...exchange.matchAll(/'(\w+)'/g)].map(m => m[1])
  const groups = JSON.parse(fs.readFileSync(path.join(root, 'renderer/public/data/poe2/exchange-groups.json'), 'utf8')).groups
  return {
    exchange: [...base, ...groups.map(g => g.id).filter((id, i, all) => /^\w+$/.test(id) && !base.includes(id) && all.indexOf(id) === i)],
    item: [...item.matchAll(/^\s*(\w+):/gm)].map(m => m[1])
  }
}
