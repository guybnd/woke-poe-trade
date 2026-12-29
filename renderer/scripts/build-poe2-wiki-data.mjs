// Builds three PoE 2 data files from poe2wiki.net (WOKEPOET PoE 2 push),
// keyed by English name, read by src/assets/data/poe2/wiki.ts:
//
//   public/data/poe2/uniques.json    every unique: base, required level,
//     implicit and explicit mod lines (ranges kept), flavour text, and where
//     it drops when that's restricted (a boss, a league mechanic).
//   public/data/poe2/item-text.json  for Ctrl+Space: gems (tags, attribute,
//     tier, level, description) and stackables (currency, omens, runes and
//     soul cores, fragments...: what they do, how they're used).
//     Only with --item-text: the file is the game's own now
//     (build-poe2-item-text.mjs), and this brings in, on a release day, the
//     stat and augment lines the game's tables lack.
//   public/data/poe2/bosses.json     unique monsters (bosses) with their
//     level, areas and what they resist, and each area id with its bosses.
//
// Area ids are the ones Client.txt logs ('Generating level 1 area "G1_1"'),
// the same keys as areas.json (scripts/build-poe2-areas.mjs), so the run
// tracker can join the two.
//
// Sources: the wiki's Cargo tables `items`, `skill_gems`, `augments` and `areas`, and the MonsterBox on
// each page in Category:Unique monsters (the wiki's `monsters` table is empty
// for PoE 2, so boss names come from their pages).
//
//   npm run poe2-wiki-data            (add --fresh to skip the cache, --item-text for item-text.json)
//   npm run poe2-wiki-data -- --drops-only
//     only each unique's drop fields (restricted, noDrop, drop, from) in
//     uniques.json, the rest left as it is. The weekly Drop flags workflow
//     runs it, so a unique the wiki marks restricted (a Warlord's drop, which
//     a Chance Orb can't make) leaves the chancing list without a full rebuild.
//
// Requests go one at a time, RATE_MS apart, and are cached for a day in
// .poe2-wiki-cache/ (delete it, or pass --fresh, to read the wiki again).
import { createHash } from 'node:crypto'
import { existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const RENDERER = join(dirname(fileURLToPath(import.meta.url)), '..')
const OUT = join(RENDERER, 'public/data/poe2')
const CACHE = join(RENDERER, '.poe2-wiki-cache')
const API = 'https://www.poe2wiki.net/w/api.php'
const UA = 'woke-poe-trade poe2-wiki-data'
const RATE_MS = 1000
const CACHE_MS = 24 * 3600 * 1000
const PAGE = 500
const sleep = ms => new Promise(resolve => setTimeout(resolve, ms))

let lastRequest = 0
let fresh = false

// One GET to the wiki's API, cached by its query. Retries 429 and 5xx with a
// growing wait; anything else throws.
export async function wiki (params) {
  const query = new URLSearchParams({ ...params, format: 'json' }).toString()
  const file = join(CACHE, createHash('sha1').update(query).digest('hex') + '.json')
  if (!fresh && existsSync(file) && Date.now() - statSync(file).mtimeMs < CACHE_MS) {
    return JSON.parse(readFileSync(file, 'utf8'))
  }
  for (let attempt = 0; ; attempt++) {
    const wait = lastRequest + RATE_MS - Date.now()
    if (wait > 0) await sleep(wait)
    lastRequest = Date.now()
    let res
    try {
      res = await fetch(`${API}?${query}`, { headers: { 'User-Agent': UA }, signal: AbortSignal.timeout(60_000) })
    } catch (e) {
      // A dropped connection or the timeout: wait and try again, like a 5xx.
      if (attempt >= 4) throw e
      await sleep(5000 * 2 ** attempt)
      continue
    }
    if ((res.status === 429 || res.status >= 500) && attempt < 4) {
      const after = Number(res.headers.get('retry-after'))
      await sleep(after > 0 ? after * 1000 : 5000 * 2 ** attempt)
      continue
    }
    if (!res.ok) throw new Error(`${res.status} from ${API}?${query}`)
    const body = await res.json()
    if (body.error) throw new Error(`${body.error.code}: ${body.error.info} (${query})`)
    mkdirSync(CACHE, { recursive: true })
    writeFileSync(file, JSON.stringify(body))
    return body
  }
}

// Every row of a Cargo query, a page at a time.
async function cargo (params) {
  const rows = []
  for (let offset = 0; ; offset += PAGE) {
    const body = await wiki({ action: 'cargoquery', limit: String(PAGE), offset: String(offset), ...params })
    if (!Array.isArray(body.cargoquery)) throw new Error(`No rows for ${params.tables}: ${JSON.stringify(body).slice(0, 200)}`)
    // Cargo names a plain field "drop text" but an alias "drop_text": one way.
    rows.push(...body.cargoquery.map(r => Object.fromEntries(Object.entries(r.title).map(([k, v]) => [k.replace(/_/g, ' '), v]))))
    if (body.cargoquery.length < PAGE) return rows
  }
}

// The wiki sends Cargo text HTML-escaped. (Same helpers as build-drop-data.mjs,
// PoE 1's, kept apart so the two games' scripts change on their own.)
export const decode = (s) => String(s ?? '')
  .replace(/&lt;/g, '<')
  .replace(/&gt;/g, '>')
  .replace(/&#0?39;/g, '\'')
  .replace(/&quot;/g, '"')
  .replace(/&nbsp;/g, ' ')
  .replace(/&#91;/g, '[')
  .replace(/&#93;/g, ']')
  .replace(/&amp;/g, '&')

// Drops every <span> only shown on hover (an item link's whole item box), with
// all that's inside it, however deep.
function dropHoverDisplays (s) {
  let out = ''
  let skipDepth = 0
  for (const m of s.matchAll(/(<span\b[^>]*>)|(<\/span>)|([^<]+|<)/g)) {
    if (m[1]) {
      if (skipDepth) skipDepth++
      else if (/hoverbox__display/.test(m[1])) skipDepth = 1
      else out += m[1]
    } else if (m[2]) {
      if (skipDepth) skipDepth--
      else out += m[2]
    } else if (!skipDepth) out += m[3]
  }
  return out
}

// Wiki markup to plain text: links to their shown text, file links and tags
// gone. `lines` keeps <br> as a line break (flavour text), else a space.
export function plainText (s, { lines = false } = {}) {
  // Some text comes escaped twice ("&amp;lt;Keystone Passive Skill&amp;gt;").
  return dropHoverDisplays(decode(decode(s)))
    // A "<Random stat penalty>" line with its options folded in a table: the
    // line only.
    .replace(/<table\b[^>]*random-modifier-stats[^>]*>[\s\S]*?<th\b[^>]*>([\s\S]*?)<\/th>[\s\S]*?<\/table>/gi, '$1')
    .replace(/\[\[(?:File|Image):[^\]]*\]\]/gi, '')
    .replace(/\[\[(?:[^\]|]*\|)?([^\]]*)\]\]/g, '$1')
    // {{il|Item}}, {{ql|Quest page|Shown}}, {{c|colour|Text}}: the shown text.
    .replace(/\{\{(?:il|ql)\|([^}|]*)(?:\|([^}|]*))?[^}]*\}\}/g, (_, page, shown) => shown || page)
    .replace(/\{\{c\|[^}|]*\|([^}|]*)\}\}/g, '$1')
    .replace(/\{\{[^}]*\}\}/g, '')
    // The line the game draws between an item's properties and its mods breaks the text too.
    .replace(/<br\s*\/?>|<span\b[^>]*item-stat-separator[^>]*>/gi, lines ? '\n' : ' ')
    // HTML tags only: "<Random Mage's Legacy modifier>" is mod text.
    .replace(/<\/?(?:span|br|em|strong|b|i|div|p|a|abbr|sup|sub|small|ul|ol|li|table|tr|td|th|hr)\b[^>]*>/gi, '')
    .replace(/\[(?:confirmation|citation) needed\]/gi, '')
    .replace(/'''?/g, '')
    .split('\n').map(l => l.replace(/[ \t]+/g, ' ').trim()).join('\n')
    .replace(/\n{2,}/g, '\n')
    .trim()
}

// A MonsterBox field that lists things a line each, as "A, B".
const listText = (s) => plainText(s, { lines: true }).split('\n').join(', ')

// Wiki text a line each, as an array (mod lines, flavour text, effects).
const textLines = (s) => { const t = plainText(s, { lines: true }); return t ? t.split('\n') : [] }

// The pages a bit of wiki markup links to, in order, once each ("[[A|b]]" -> A).
export function linkedPages (s) {
  const pages = []
  for (const m of dropHoverDisplays(decode(decode(s))).matchAll(/\[\[([^\]|]+)(?:\|[^\]]*)?\]\]/g)) {
    const page = m[1].split('#')[0].trim()
    if (!page || /^(File|Image|Category):/i.test(page)) continue
    const name = page.charAt(0).toUpperCase() + page.slice(1)
    if (!pages.includes(name)) pages.push(name)
  }
  return pages
}

// --- Uniques -------------------------------------------------------------

export function buildUniques (rows) {
  const uniques = {}
  for (const r of rows) {
    const name = plainText(r.name)
    if (!name) continue
    // Several rows of one name: a removed old version loses to a live row; a
    // live variant with its own base or mods (Grand Spectrum's three jewels)
    // goes in the first live row's `variants`.
    const removed = !!r['removal version'] || r['is in game'] === '0'
    const old = uniques[name]
    if (old && removed) continue
    const row = { base: plainText(r['base item']) }
    const level = parseInt(r['required level'], 10)
    if (level > 1) row.level = level
    // Mod lines as the wiki shows them, ranges kept: "(15-30)% increased ...".
    const implicit = textLines(r['implicit stat text'])
    if (implicit.length) row.implicit = implicit
    const explicit = textLines(r['explicit stat text'])
    if (explicit.length) row.explicit = explicit
    const flavour = textLines(r['flavour text'])
    if (flavour.length) row.flavour = flavour
    if (old && !old.removed) {
      const variant = { base: row.base }
      if (row.implicit) variant.implicit = row.implicit
      if (row.explicit) variant.explicit = row.explicit
      const same = (v) => JSON.stringify(v) === JSON.stringify(variant)
      const main = { base: old.base, ...(old.implicit && { implicit: old.implicit }), ...(old.explicit && { explicit: old.explicit }) }
      if (!same(main) && !(old.variants ?? []).some(same)) (old.variants ??= []).push(variant)
      continue
    }
    if (r['drop enabled'] === '0') row.noDrop = true
    else if (r['is drop restricted'] === '1') row.restricted = true
    const drop = plainText(r['drop text'])
    if (drop) row.drop = drop
    // The pages the drop text links (bosses, areas, league mechanics), for a
    // tool to join against bosses.json by name.
    const from = linkedPages(r['drop text'])
    if (from.length) row.from = from
    if (removed) row.removed = true
    uniques[name] = row
  }
  return sortKeys(uniques)
}

// --- Gems and stackables (Ctrl+Space) -------------------------------------

const GEM_CLASS = { 'Active Skill Gem': 'active', 'Support Skill Gem': 'support', 'Meta Skill Gem': 'meta' }

// A unique the game still has (en/items.ndjson) but the wiki no longer lists
// under that name (renamed pages: "Horns of Bynden", "Vow of Noama") keeps
// its entry from the file being replaced, so a rebuild never loses a tooltip.
export function keepInGame (uniques, previous, inGame) {
  const kept = []
  for (const [name, row] of Object.entries(previous ?? {})) {
    if (!uniques[name] && inGame.has(name)) { uniques[name] = row; kept.push(name) }
  }
  return kept
}

// The wiki trails the game: where it still has a unique's old mods, level or
// base (`was` in data/poe2-unique-fixes.json), the game's (`now`) go in. Once
// the wiki says anything else, it counts again: returns the names of those, to
// take out of the file.
const ORDER = ['base', 'level', 'implicit', 'explicit']
export function applyFixes (uniques, fixes) {
  const moved = []
  const text = (v) => JSON.stringify(v?.length === 0 ? null : v ?? null)
  for (const [name, { was, now }] of Object.entries(fixes)) {
    const row = uniques[name]
    if (!row) continue
    if (!Object.keys(was).every(k => text(was[k]) === text(row[k]))) { moved.push(name); continue }
    const next = { ...row, ...now }
    uniques[name] = Object.fromEntries([...ORDER, ...Object.keys(next).filter(k => !ORDER.includes(k))]
      .filter(k => text(next[k]) !== 'null').map(k => [k, next[k]]))
  }
  return moved
}

// The drop fields of each unique, from a fresh build, onto the current file's
// entries; mods, flavour text and variants stay as they are. A unique the
// fresh build lacks keeps its old fields. `removed` is only ever added: the
// wiki calling a unique in the game again (Echo of Kalandra, Dec 2026) isn't
// enough to bring back one the trade site no longer lists. Key order as
// buildUniques writes it.
const DROP_KEYS = ['noDrop', 'restricted', 'drop', 'from']
export function withDropFlags (current, built) {
  const out = {}
  for (const [name, row] of Object.entries(current)) {
    const fresh = built[name]
    if (!fresh) { out[name] = row; continue }
    const { removed, variants, ...other } = row
    const rest = Object.fromEntries(Object.entries(other).filter(([k]) => !DROP_KEYS.includes(k)))
    for (const k of DROP_KEYS) if (fresh[k] !== undefined) rest[k] = fresh[k]
    if (removed || fresh.removed) rest.removed = true
    if (variants) rest.variants = variants
    out[name] = rest
  }
  return out
}

function inGameUniques () {
  const file = join(OUT, 'en/items.ndjson')
  if (!existsSync(file)) return new Set()
  return new Set(readFileSync(file, 'utf8').split('\n').filter(Boolean).map(l => JSON.parse(l))
    .filter(i => i.namespace === 'UNIQUE').map(i => i.name))
}

// Gem rows (items joined to skill_gems) by name.
export function buildGems (rows) {
  const gems = {}
  // Item-granted copies of a gem (a weapon's own Spark) share its name: the
  // real gem, with a tier and an attribute, wins.
  const score = (r) => (parseInt(r['gem tier'], 10) > 0 ? 2 : 0) + (r['primary attribute'] && r['primary attribute'] !== 'none' ? 1 : 0)
  const best = {}
  for (const r of rows) {
    const name = plainText(r.name)
    if (!name || r['removal version'] || r['is in game'] === '0') continue
    if (best[name] && score(best[name]) >= score(r)) continue
    best[name] = r
  }
  for (const [name, r] of Object.entries(best)) {
    const row = { class: GEM_CLASS[r['class id']] }
    const tags = String(decode(r['gem tags']) || '').split(',').map(t => t.trim()).filter(Boolean)
    if (tags.length) row.tags = tags
    if (r['primary attribute'] && r['primary attribute'] !== 'none') row.attr = r['primary attribute']
    const tier = parseInt(r['gem tier'], 10)
    if (tier > 0) row.tier = tier
    const level = parseInt(r['required level'], 10)
    if (level > 0) row.level = level
    // A paragraph: its <br>s only wrap the game's text box.
    const text = plainText(r['gem description'])
    if (text) row.text = text
    gems[name] = row
  }
  return sortKeys(gems)
}

// Stackable classes Ctrl+Space describes: currency, omens, runes and soul
// cores, fragments, keys and the like. Not quest items, hideout decorations
// or shop items.
export const STACKABLE_CLASSES = [
  'StackableCurrency', 'Omen', 'SoulCore', 'MapFragment', 'PinnacleKeyStackable', 'Breachstone',
  'VaultKey', 'UltimatumKey', 'ItemisedSanctum', 'TowerAugmentation', 'IncubatorStackable',
  'ExpeditionLogbook', 'BrequelFruit', 'UncutSkillGemStackable', 'UncutSupportGemStackable',
  'UncutReservationGemStackable', 'TrapTool'
]

// Stackable rows (items left-joined to augments) by name: what it does
// (`text`, the item's description), how it's used (`help`), and for runes and
// soul cores what they add, by slot.
export function buildStackables (rows) {
  const out = {}
  for (const r of rows) {
    const name = plainText(r.name)
    if (!name || out[name] || r['removal version'] || r['is in game'] === '0') continue
    const row = { class: r['class id'] }
    const text = plainText(r.description)
    if (text) row.text = text
    const stats = textLines(r['stat text'])
    if (stats.length) row.stats = stats
    const augment = textLines(r['augment stat text'])
    if (augment.length) {
      row.augment = { type: plainText(r['augment type']), stats: augment }
      const bonded = textLines(r['augment bonded'])
      if (bonded.length) row.augment.bonded = bonded
      const limit = plainText(r['augment limit'])
      if (limit) row.augment.limit = limit
    }
    const help = plainText(r['help text'])
    if (help) row.help = help
    out[name] = row
  }
  return sortKeys(out)
}

// --- Bosses --------------------------------------------------------------

// The fields of the first {{MonsterBox ...}} on a page, as raw markup.
export function monsterBox (wikitext) {
  const start = wikitext.search(/\{\{\s*MonsterBox\b/i)
  if (start < 0) return null
  // Walk to the template's own closing braces, past nested {{...}}.
  let depth = 0
  let end = start
  for (let i = start; i < wikitext.length - 1; i++) {
    if (wikitext[i] === '{' && wikitext[i + 1] === '{') { depth++; i++ } else if (wikitext[i] === '}' && wikitext[i + 1] === '}') {
      depth--; i++
      if (depth === 0) { end = i + 1; break }
    }
  }
  const body = wikitext.slice(start + 2, end - 2)
  const fields = {}
  // Split on top-level pipes only.
  let part = ''
  depth = 0
  const parts = []
  for (let i = 0; i < body.length; i++) {
    const two = body.slice(i, i + 2)
    if (two === '{{' || two === '[[') { depth++; part += two; i++; continue }
    if (two === '}}' || two === ']]') { depth--; part += two; i++; continue }
    if (body[i] === '|' && depth === 0) { parts.push(part); part = ''; continue }
    part += body[i]
  }
  parts.push(part)
  for (const p of parts.slice(1)) {
    const eq = p.indexOf('=')
    if (eq < 0) continue
    fields[p.slice(0, eq).trim().toLowerCase()] = p.slice(eq + 1).trim()
  }
  return fields
}

// "{{res|fire}} {{res|light|weak}}" -> ['fire'] / ['lightning'].
const RES = { phys: 'physical', physical: 'physical', fire: 'fire', cold: 'cold', light: 'lightning', lightning: 'lightning', chaos: 'chaos' }
function resList (s) {
  const out = []
  for (const m of String(s ?? '').matchAll(/\{\{\s*res\s*\|\s*([a-z]+)/gi)) {
    const r = RES[m[1].toLowerCase()]
    if (r && !out.includes(r)) out.push(r)
  }
  return out
}

// Area rows from Cargo, plus each boss page's MonsterBox, to the bosses file.
export function buildBosses (areaRows, pages) {
  // Area name (and the page a map links to) -> area ids.
  const idsByName = new Map()
  const addName = (name, id) => {
    if (!name) return
    const key = name.toLowerCase().replace(/^the /, '')
    if (!idsByName.has(key)) idsByName.set(key, [])
    if (!idsByName.get(key).includes(id)) idsByName.get(key).push(id)
  }
  const areaById = {}
  for (const r of areaRows) {
    if (!r.id || r['removal version']) continue
    areaById[r.id] = r
    addName(plainText(r.name), r.id)
    // A map or trial area also goes by its main page ("Trial of the
    // Sekhemas"), but only an area the game puts a boss in takes a boss by it:
    // the trial's foyers don't.
    if (r['boss monster ids']) addName(plainText(r['main page']), r.id)
  }

  const bosses = {}
  const areas = {}
  for (const { title, wikitext } of pages) {
    const box = monsterBox(wikitext)
    if (!box) continue
    const name = plainText(box.name || title)
    if (!name) continue
    const row = {}
    const level = parseInt(plainText(box.level), 10)
    if (level > 0) row.level = level
    const locationPages = linkedPages(box.location)
    const location = plainText(box.location, { lines: true }).split('\n').join(', ')
    if (location) row.location = location
    const ids = []
    for (const p of locationPages) {
      let match = idsByName.get(p.toLowerCase().replace(/^the /, '')) ?? []
      // Several areas of one name (a trial's floors and foyers): only the ones
      // the game puts a boss in, when any.
      const withBoss = match.filter(id => areaById[id]['boss monster ids'])
      if (withBoss.length) match = withBoss
      for (const id of match) if (!ids.includes(id)) ids.push(id)
    }
    if (ids.length) row.areas = ids.sort()
    const resist = resList(box.resistance)
    if (resist.length) row.resist = resist
    const weak = resList(box.weakness)
    if (weak.length) row.weak = weak
    const damage = listText(box.damage)
    if (damage) row.damage = damage
    const quest = listText(box.quest)
    if (quest) row.quest = quest
    // Two pages for one boss name (The King in the Mists in Freythorn and as
    // Ritual's boss): one row, met in both places. A level that differs is
    // left out rather than wrong for one of them.
    const old = bosses[name]
    if (old) {
      if (old.level !== row.level) delete old.level
      if (row.location && old.location !== row.location) old.location = old.location ? `${old.location}, ${row.location}` : row.location
      if (ids.length) old.areas = [...new Set([...(old.areas ?? []), ...ids])].sort()
      for (const k of ['resist', 'weak', 'damage', 'quest']) if (old[k] === undefined && row[k] !== undefined) old[k] = row[k]
    } else bosses[name] = row
    for (const id of ids) {
      areas[id] ??= { name: plainText(areaById[id].name), bosses: [] }
      if (!areas[id].bosses.includes(name)) areas[id].bosses.push(name)
    }
  }
  // Areas the game gives a boss to that no boss page names: kept with the
  // count, so a tool knows a boss is there even unnamed.
  for (const [id, r] of Object.entries(areaById)) {
    const n = String(r['boss monster ids'] ?? '').split(',').filter(Boolean).length
    if (!n) continue
    areas[id] ??= { name: plainText(r.name), bosses: [] }
    areas[id].bossCount = Math.max(n, areas[id].bosses.length)
  }
  for (const a of Object.values(areas)) a.bosses.sort()
  return { bosses: sortKeys(bosses), areas: sortKeys(areas) }
}

function sortKeys (o) {
  return Object.fromEntries(Object.entries(o).sort(([x], [y]) => x < y ? -1 : x > y ? 1 : 0))
}

// Every page title in a category, pages only (no subcategories or user pages).
async function categoryPages (category) {
  const titles = []
  let cont = {}
  for (;;) {
    const body = await wiki({ action: 'query', list: 'categorymembers', cmtitle: category, cmnamespace: '0', cmlimit: '500', ...cont })
    titles.push(...body.query.categorymembers.map(m => m.title))
    if (!body.continue) return titles
    cont = { cmcontinue: body.continue.cmcontinue }
  }
}

// Wikitext of many pages, 50 a request.
async function pageTexts (titles) {
  const pages = []
  for (let i = 0; i < titles.length; i += 50) {
    const body = await wiki({ action: 'query', prop: 'revisions', rvprop: 'content', rvslots: 'main', titles: titles.slice(i, i + 50).join('|') })
    for (const p of Object.values(body.query.pages)) {
      const text = p.revisions?.[0]?.slots?.main?.['*']
      if (text) pages.push({ title: p.title, wikitext: text })
    }
  }
  return pages.sort((a, b) => a.title < b.title ? -1 : 1)
}

// One entry a line, so a wiki edit is a small diff.
function writeKeyed (head, key, entries) {
  const lines = Object.entries(entries).map(([k, v]) => `    ${JSON.stringify(k)}: ${JSON.stringify(v)}`)
  const top = Object.entries(head).map(([k, v]) => `  ${JSON.stringify(k)}: ${JSON.stringify(v)},`).join('\n')
  return `${top}\n  ${JSON.stringify(key)}: {\n${lines.join(',\n')}\n  }`
}

async function wikiItemText (head) {
  const gemRows = await cargo({
    tables: 'items,skill_gems',
    join_on: 'items._pageID=skill_gems._pageID',
    fields: 'items.name=name,items.class_id=class_id,items.required_level=required_level,items.is_in_game=is_in_game,items.removal_version=removal_version,' +
      'skill_gems.gem_tags=gem_tags,skill_gems.gem_tier=gem_tier,skill_gems.primary_attribute=primary_attribute,skill_gems.gem_description=gem_description',
    where: `items.class_id IN (${Object.keys(GEM_CLASS).map(c => `"${c}"`).join(',')})`,
    order_by: 'items.name'
  })
  const gems = buildGems(gemRows)
  const stackRows = await cargo({
    tables: 'items,augments',
    join_on: 'items._pageID=augments._pageID',
    fields: 'items.name=name,items.class_id=class_id,items.description=description,items.stat_text=stat_text,items.help_text=help_text,items.is_in_game=is_in_game,items.removal_version=removal_version,' +
      'augments.type_name=augment_type,augments.stat_text=augment_stat_text,augments.stat_text_bonded=augment_bonded,augments.augment_limit=augment_limit',
    where: `items.class_id IN (${STACKABLE_CLASSES.map(c => `"${c}"`).join(',')})`,
    order_by: 'items.name'
  })
  const stackables = buildStackables(stackRows)
  writeFileSync(join(OUT, 'item-text.json'),
    `{\n${writeKeyed(head, 'gems', gems)},\n${writeKeyed({}, 'stackables', stackables).replace(/^\n/, '')}\n}\n`)
  console.log(`${Object.keys(gems).length} gems, ${Object.keys(stackables).length} stackables`)
}

async function main () {
  fresh = process.argv.includes('--fresh')
  const date = new Date().toISOString().slice(0, 10)
  const head = { source: 'poe2wiki.net (https://www.poe2wiki.net), CC BY-NC-SA 3.0', fetched: date }

  const itemRows = await cargo({
    tables: 'items',
    fields: 'name,base_item,required_level,implicit_stat_text,explicit_stat_text,flavour_text,drop_text,drop_enabled,is_drop_restricted,is_in_game,removal_version',
    where: 'rarity_id="unique"',
    order_by: 'name'
  })
  const built = buildUniques(itemRows)
  const uniquesFile = join(OUT, 'uniques.json')
  if (process.argv.includes('--drops-only')) {
    const file = JSON.parse(readFileSync(uniquesFile, 'utf8'))
    const { uniques: current, ...oldHead } = file
    const next = withDropFlags(current, built)
    const changed = Object.keys(next).filter(n => [...DROP_KEYS, 'removed'].some(k => JSON.stringify(next[n][k]) !== JSON.stringify(current[n][k])))
    console.log(`drop fields changed (${changed.length}): ${changed.join(', ')}`)
    if (changed.length) writeFileSync(uniquesFile, `{\n${writeKeyed({ ...oldHead, fetched: date }, 'uniques', next)}\n}\n`)
    return
  }
  const previous = existsSync(uniquesFile) ? JSON.parse(readFileSync(uniquesFile, 'utf8')).uniques : {}
  const inGame = inGameUniques()
  const moved = applyFixes(built, JSON.parse(readFileSync(join(RENDERER, 'scripts/data/poe2-unique-fixes.json'), 'utf8')).uniques)
  if (moved.length) console.log(`changed on the wiki, so its text is used: check them and take them out of poe2-unique-fixes.json (${moved.length}): ${moved.join(', ')}`)
  const kept = keepInGame(built, previous, inGame)
  if (kept.length) console.log(`kept from the last build, not on the wiki under that name (${kept.length}): ${kept.join(', ')}`)
  const uniques = Object.fromEntries(Object.entries(built).sort(([a], [b]) => a < b ? -1 : a > b ? 1 : 0))
  const noTip = [...inGame].filter(n => !uniques[n])
  if (noTip.length) console.log(`in game with no wiki entry, no tooltip mods (${noTip.length}): ${noTip.join(', ')}`)
  writeFileSync(join(OUT, 'uniques.json'), `{\n${writeKeyed(head, 'uniques', uniques)}\n}\n`)

  // item-text.json is the game's (build-poe2-item-text.mjs): the wiki's
  // only with --item-text, on a release day, to bring in the lines the game's
  // tables lack for new items; run build-poe2-item-text.mjs after it.
  if (process.argv.includes('--item-text')) await wikiItemText(head)

  const areaRows = await cargo({
    tables: 'areas',
    fields: 'id,name,main_page,boss_monster_ids,removal_version',
    order_by: 'id'
  })
  const titles = new Set()
  for (const c of ['Category:Unique monsters', 'Category:Boss monsters']) for (const t of await categoryPages(c)) titles.add(t)
  const { bosses, areas } = buildBosses(areaRows, await pageTexts([...titles]))
  writeFileSync(join(OUT, 'bosses.json'),
    `{\n${writeKeyed(head, 'bosses', bosses)},\n${writeKeyed({}, 'areas', areas).replace(/^\n/, '')}\n}\n`)

  const restricted = Object.values(uniques).filter(u => u.restricted || u.noDrop).length
  const flavour = Object.values(uniques).filter(u => u.flavour).length
  console.log(`${Object.keys(uniques).length} uniques (${restricted} restricted or no drop, ${flavour} with flavour text)`)
  const placed = Object.values(bosses).filter(b => b.areas).length
  console.log(`${Object.keys(bosses).length} bosses (${placed} placed in an area), ${Object.keys(areas).length} areas with a boss`)
  // Check these after a wiki update: a boss page whose location no area name matches.
  const unplaced = Object.entries(bosses).filter(([, b]) => !b.areas).map(([n, b]) => `${n} (${b.location ?? 'no location'})`)
  console.log(`not placed (${unplaced.length}): ${unplaced.join('; ')}`)
}

if (process.argv[1] && fileURLToPath(import.meta.url) === resolve(process.argv[1])) {
  main().catch(e => { console.error(e); process.exit(1) })
}
