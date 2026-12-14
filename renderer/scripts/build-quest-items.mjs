// Builds the quest item lookup's data for both games:
//
//   public/data/quest-items.json         PoE 1
//   public/data/poe2/quest-items.json    PoE 2
//   public/images/quest-art/<game>/...   each item's art, 47 px a cell
//
// From the game's own files: every quest item's name, flavour text, what it
// does (QuestItems' description and help text), its art, and the quest log
// steps that name it (QuestStates: the quest, its act, the step text). From
// the PoE wiki and PoE 2 wiki: the drop line ("Drops randomly from Vaal
// Goliaths in Utzaal and Aggorat"), which the game files don't have. It is
// built here, at release time: the app never calls the wikis.
//
//   npm run quest-items                    (renderer/)
//   node scripts/build-quest-items.mjs [poe1|poe2] [--steam] [--fresh]
//
// Read by src/web/woke/quest-items/quest-items.ts. Wiki replies are cached for
// a day in .quest-wiki-cache/ (--fresh reads them again).
import { createHash } from 'node:crypto'
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { CELL_PX, decodeDds, encodePng, fit } from './build-poe2-game-art.mjs'

const HERE = path.dirname(fileURLToPath(import.meta.url))
const RENDERER = path.join(HERE, '..')
const OUT = { poe1: 'public/data/quest-items.json', poe2: 'public/data/poe2/quest-items.json' }
const ART_URL = '/images/quest-art/'
const WIKI = { poe1: 'https://www.poewiki.net/w/api.php', poe2: 'https://www.poe2wiki.net/w/api.php' }
const CACHE = path.join(RENDERER, '.quest-wiki-cache')
const UA = 'woke-poe-trade quest-items'
const QUEST_ITEMS = 'Metadata/Items/QuestItems/'

// ---- text ----------------------------------------------------------------

/** Game text to plain text: "[Key|Shown]" and "[Armour]" keywords to their words, \r\n to \n. */
export function gameText (s) {
  if (!s) return ''
  return String(s)
    .replace(/\[([^\]|]*)\|([^\]]*)\]/g, '$2')
    .replace(/\[([^\]]*)\]/g, '$1')
    .replace(/\r\n?/g, '\n')
    .split('\n').map(l => l.replace(/[ \t]+/g, ' ').trim()).filter(Boolean).join('\n')
}

const decode = (s) => String(s ?? '')
  .replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&#0?39;/g, '\'').replace(/&quot;/g, '"')
  .replace(/&nbsp;/g, ' ').replace(/&#91;/g, '[').replace(/&#93;/g, ']').replace(/&amp;/g, '&')

function dropHoverDisplays (s) {
  let out = ''
  let skip = 0
  for (const m of s.matchAll(/(<span\b[^>]*>)|(<\/span>)|([^<]+|<)/g)) {
    if (m[1]) { if (skip) skip++; else if (/hoverbox__display/.test(m[1])) skip = 1; else out += m[1] } else if (m[2]) { if (skip) skip--; else out += m[2] } else if (!skip) out += m[3]
  }
  return out
}

/** Wiki markup to one plain line: links to their shown text, item hoverboxes to the item's name. */
export function wikiText (s) {
  return dropHoverDisplays(decode(decode(s)))
    .replace(/\[\[(?:File|Image):[^\]]*\]\]/gi, '')
    .replace(/\[\[(?:[^\]|]*\|)?([^\]]*)\]\]/g, '$1')
    .replace(/\{\{(?:il|ql)\|([^}|]*)(?:\|([^}|]*))?[^}]*\}\}/g, (_, page, shown) => shown || page)
    .replace(/\{\{[^}]*\}\}/g, '')
    .replace(/<br\s*\/?>/gi, ' ')
    .replace(/<[^>]+>/g, '')
    .replace(/\[(?:confirmation|citation) needed\]/gi, '')
    .replace(/'''?/g, '')
    .replace(/\s+/g, ' ')
    .replace(/ in in /g, ' in ')
    .trim()
}

// ---- building -------------------------------------------------------------

/** "Act 3" or "Interlude" from a PoE 2 quest item's folder (Gallows/Act3/...). */
/** Each game's last campaign act: the Quest table's higher acts are endgame quests. */
const LAST_ACT = { poe1: 10, poe2: 6 }

export function actFromId (id) {
  const m = /\/Act(\d+)\//.exec(id)
  if (m) return `Act ${Number(m[1])}`
  if (/\/Interlude\//.test(id)) return 'Interlude'
  return undefined
}

const UNUSED = /DNT|^\[|Fill Me In/i

/**
 * The quest items, one per name. `bases`: BaseItemTypes rows of the quest item
 * class ({ _index, Id, Name, flavour, art }); `questItems`: QuestItems rows
 * ({ base, desc, help }); `states`: QuestStates rows ({ item?, text, quest, act });
 * `wiki`: Map metadata id -> { from?, inGame } ; `keep(base)`: whether the item is this game's.
 */
export function buildQuestItems ({ bases, questItems, states, wiki, keep, lastAct = 10 }) {
  const qiOf = new Map(questItems.map(q => [q.base, q]))
  const byName = new Map()
  const seen = new Set()
  const shared = new Set()
  for (const b of bases) { const n = gameText(b.Name); if (seen.has(n)) shared.add(n); seen.add(n) }
  for (const b of bases) {
    const name = gameText(b.Name)
    if (!name || UNUSED.test(name) || UNUSED.test(b.flavour ?? '')) continue
    const w = wiki.get(b.Id)
    if (w && w.inGame === false) continue
    if (!keep(b, w)) continue
    const qi = qiOf.get(b._index)
    const desc = gameText(qi?.desc)
    const help = gameText(qi?.help)
    if (UNUSED.test(desc) || UNUSED.test(help)) continue
    // The quest log steps that name it: by the item's key (PoE 2), else by its name in the text.
    const nameRe = new RegExp(`(^|[^\\w'])${name.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}($|[^\\w'])`)
    // A name several items share (twelve Books of Specialisation) can't tell its steps apart: key only.
    const byKey = states.filter(s => s.item === b._index)
    const steps = byKey.length || shared.has(name) ? byKey : states.filter(s => s.text && nameRe.test(s.text))
    const log = [...new Set(steps.map(s => gameText(s.text).replace(/^Quest Complete\s*-\s*/i, '')).filter(Boolean))].slice(0, 4)
    const quest = steps.find(s => s.quest)
    // The Act column numbers endgame quests too (Act 12 in PoE 1, Act 10 in PoE 2): past the
    // game's last act it's the endgame.
    const act = quest?.act != null && quest.act > 0
      ? (quest.act > lastAct ? 'Endgame' : `Act ${quest.act}`)
      : actFromId(b.Id)
    const way = clean({ act, quest: quest?.quest, from: w?.from, log: log.length ? log : undefined })
    let e = byName.get(name)
    if (!e) {
      e = clean({ name, flavour: gameText(b.flavour) || undefined, does: desc || undefined, use: help || undefined, art: b.art, w: b.w, h: b.h, ways: [] })
      byName.set(name, e)
    }
    e.does ??= desc || undefined
    e.use ??= help || undefined
    e.art ??= b.art
    if (Object.keys(way).length && !e.ways.some(x => JSON.stringify(x) === JSON.stringify(way))) e.ways.push(way)
  }
  // An item with nothing to say past its name and picture gets no card.
  // A way that only says its act, beside ways that say more, is noise.
  for (const e of byName.values()) if (e.ways.some(w => Object.keys(w).some(k => k !== 'act'))) e.ways = e.ways.filter(w => Object.keys(w).some(k => k !== 'act'))
  const out = [...byName.values()].filter(e => e.flavour || e.does || e.use || e.ways.length).map(e => { if (!e.ways.length) delete e.ways; return clean(e) })
  return out.sort((a, b) => a.name.localeCompare(b.name))
}

function clean (o) {
  return Object.fromEntries(Object.entries(o).filter(([, v]) => v !== undefined && v !== ''))
}

// ---- sources --------------------------------------------------------------

async function wikiRows (game, fresh) {
  const params = { action: 'cargoquery', tables: 'items', fields: 'name,metadata_id,drop_text,is_in_game', where: 'class_id="QuestItem"', limit: '500', format: 'json' }
  const rows = []
  for (let offset = 0; ; offset += 500) {
    const query = new URLSearchParams({ ...params, offset: String(offset) }).toString()
    const file = path.join(CACHE, createHash('sha1').update(WIKI[game] + query).digest('hex') + '.json')
    let body
    if (!fresh && fs.existsSync(file) && Date.now() - fs.statSync(file).mtimeMs < 86_400_000) body = JSON.parse(fs.readFileSync(file, 'utf8'))
    else {
      const res = await fetch(`${WIKI[game]}?${query}`, { headers: { 'User-Agent': UA }, signal: AbortSignal.timeout(60_000) })
      if (!res.ok) throw new Error(`${res.status} from ${WIKI[game]}`)
      body = await res.json()
      if (!Array.isArray(body.cargoquery)) throw new Error(`no rows from ${WIKI[game]}: ${JSON.stringify(body).slice(0, 200)}`)
      fs.mkdirSync(CACHE, { recursive: true })
      fs.writeFileSync(file, JSON.stringify(body))
    }
    rows.push(...body.cargoquery.map(r => r.title))
    if (body.cargoquery.length < 500) break
    await new Promise(resolve => setTimeout(resolve, 1000))
  }
  const wiki = new Map()
  for (const r of rows) {
    const id = decode(r['metadata id'] ?? '')
    if (!id) continue
    const from = wikiText(r['drop text'] ?? '')
    const prev = wiki.get(id)
    wiki.set(id, { from: prev?.from || from || undefined, inGame: r['is in game'] !== '0' || prev?.inGame === true })
  }
  return wiki
}

const artFile = (game, name) => `${ART_URL}${game}/${name.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '')}.png`

async function build (game, { steam, fresh }) {
  const { openGame } = await import('../../scripts/game-data/game-data.mjs')
  const g = await openGame(game, steam ? { steam: true } : {})
  const classCol = game === 'poe1' ? 'ItemClassesKey' : 'ItemClass'
  const flavCol = game === 'poe1' ? 'FlavourTextKey' : 'FlavourText'
  const [classes, allBases, flavours, strings, qiRows, stateRows, quests, visuals] = await Promise.all([
    g.table('ItemClasses', ['Id']),
    g.table('BaseItemTypes', ['Id', 'Name', classCol, flavCol, 'ItemVisualIdentity', 'Width', 'Height']),
    g.table('FlavourText', ['Text']),
    g.table('ClientStrings', ['Text']),
    g.table('QuestItems'),
    g.table('QuestStates'),
    g.table('Quest', ['Name', 'Act']),
    g.table('ItemVisualIdentity', ['DDSFile'])
  ])
  const questClass = classes.find(c => c.Id === 'QuestItem')._index
  const bases = allBases.filter(b => b[classCol] === questClass)
    .map(b => ({ _index: b._index, Id: b.Id, Name: b.Name, flavour: flavours[b[flavCol]]?.Text, dds: visuals[b.ItemVisualIdentity]?.DDSFile, w: b.Width, h: b.Height }))
  const questItems = qiRows.map(q => ({ base: q.BaseItemType ?? q.Item, desc: strings[q.Description]?.Text, help: strings[q.HelpText]?.Text }))
  const states = stateRows.map(s => ({ item: s.QuestItem ?? undefined, text: s.Text, quest: quests[s.Quest]?.Name, act: quests[s.Quest]?.Act }))
  const wiki = await wikiRows(game, fresh)
  // PoE 2's tables still hold PoE 1's quest items (Shaper's Orb, Memory Fragments): only its own
  // campaign folder (Gallows) and what its wiki lists are PoE 2's.
  const keep = game === 'poe2'
    ? (b, w) => b.Id.startsWith(`${QUEST_ITEMS}Gallows/`) || !!w
    : (b) => !/\/Gallows\//.test(b.Id)

  // Art: one picture per name, the item's own size.
  const artDir = path.join(RENDERER, 'public', ART_URL, game)
  fs.rmSync(artDir, { recursive: true, force: true })
  fs.mkdirSync(artDir, { recursive: true })
  const artOf = new Map()
  const failed = []
  for (const b of bases) {
    const name = gameText(b.Name)
    if (!b.dds || artOf.has(name) || !name || UNUSED.test(name)) continue
    try {
      const img = decodeDds(Buffer.from(await g.file(b.dds)))
      const url = artFile(game, name)
      fs.writeFileSync(path.join(RENDERER, 'public', url), encodePng(fit(img, (b.w || 1) * CELL_PX, (b.h || 1) * CELL_PX)))
      artOf.set(name, url)
    } catch (e) { failed.push(`${name}: ${e.message}`) }
  }
  for (const b of bases) {
    b.art = artOf.get(gameText(b.Name))
    // The art's size in cells, only past 1x1.
    if (!b.art || b.w === 1) delete b.w
    if (!b.art || b.h === 1) delete b.h
  }

  const items = buildQuestItems({ bases, questItems, states, wiki, keep, lastAct: LAST_ACT[game] })
  // Art no item kept points at goes.
  const used = new Set(items.map(i => i.art).filter(Boolean))
  for (const url of artOf.values()) if (!used.has(url)) fs.rmSync(path.join(RENDERER, 'public', url), { force: true })
  fs.writeFileSync(path.join(RENDERER, OUT[game]), JSON.stringify({ patch: g.version, items }, null, 0).replace(/\},\{"name"/g, '},\n{"name"') + '\n')
  const n = (f) => items.filter(f).length
  console.log(`${game} ${g.version}: ${items.length} quest items; ${n(i => i.art)} with art, ${n(i => i.does || i.use)} say what they do, ${n(i => i.ways?.some(w => w.from))} where from (wiki), ${n(i => i.ways?.some(w => w.log))} with quest log steps`)
  if (failed.length) console.log(`art that failed (${failed.length}): ${failed.slice(0, 20).join(' | ')}`)
}

async function main () {
  const args = process.argv.slice(2)
  const games = args.filter(a => a === 'poe1' || a === 'poe2')
  for (const game of games.length ? games : ['poe1', 'poe2']) await build(game, { steam: args.includes('--steam'), fresh: args.includes('--fresh') })
}

if (process.argv[1] && fileURLToPath(import.meta.url) === path.resolve(process.argv[1])) {
  main().catch(e => { console.error(e); process.exit(1) })
}
