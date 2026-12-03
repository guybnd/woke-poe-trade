// Builds public/data/poe2/waystone-mods.json: every PoE 2 waystone mod and
// precursor tablet mod. In PoE 2 each waystone mod also adds a fixed reward
// (more rarity, pack size, waystones, magic and rare monsters or monster
// effectiveness). Map mods (PoE 2) rates mods by family and shows those
// rewards on each row.
//
// From the game's own tables (scripts/game-data/poe2-waystone.mjs) by default.
// With --poe2db, from poe2db.tw as before (a release day whose tables the
// dat-schema can't read yet); its pages are cached in .poe2-waystone-cache/.
//
//   node scripts/build-poe2-waystone-mods.mjs [--poe2db]
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const RENDERER = join(dirname(fileURLToPath(import.meta.url)), '..')
const OUT = join(RENDERER, 'public/data/poe2/waystone-mods.json')
const CACHE = join(RENDERER, '.poe2-waystone-cache')
const UA = { 'User-Agent': 'Mozilla/5.0 (woke-poe-trade waystone-mods)' }
// Tablet item pages on poe2db, by the tablet's type word.
const TABLETS = ['Abyss', 'Breach', 'Delirium', 'Expedition', 'Irradiated', 'Overseer', 'Ritual', 'Temple']

const sleep = ms => new Promise(resolve => setTimeout(resolve, ms))

async function page (slug) {
  const file = join(CACHE, `${slug}.html`)
  if (existsSync(file)) return readFileSync(file, 'utf8')
  const res = await fetch(`https://poe2db.tw/us/${slug}`, { headers: UA, signal: AbortSignal.timeout(120_000) })
  if (!res.ok) throw new Error(`${slug}: ${res.status}`)
  const html = await res.text()
  if (!html.length) throw new Error(`${slug}: empty page`)
  mkdirSync(CACHE, { recursive: true })
  writeFileSync(file, html)
  await sleep(1500)
  return html
}

function plain (html) {
  return html
    .replace(/<br\s*\/?>/gi, '\n')
    .replace(/<span class="ndash">[^<]*<\/span>/g, '-')
    .replace(/<[^>]+>/g, '')
    .replace(/&amp;/g, '&').replace(/&#39;/g, '\'').replace(/&quot;/g, '"').replace(/&lt;/g, '<').replace(/&gt;/g, '>')
    .replace(/[—–�]/g, '-')
    .split('\n').map(l => l.trim()).filter(Boolean)
}

// "(5-9)% of Damage" -> "#% of Damage", with each roll's [min, max].
const NUM = /\+?\((-?\d+(?:\.\d+)?)-(-?\d+(?:\.\d+)?)\)|[+-]?\d+(?:\.\d+)?/g
function template (line) {
  const rolls = []
  const text = line.replace(NUM, (m, a, b) => {
    if (a !== undefined) rolls.push([Number(a), Number(b)])
    else rolls.push([Number(m), Number(m)])
    return '#'
  })
  return { text, rolls }
}

// poe2db's wording where the game copies a line differently ("Monsters have
// +26% Critical Damage Bonus" reads "+26% to Monster Critical Damage Bonus").
const GAME_WORDING = {
  'Monsters have #% Critical Damage Bonus': '#% to Monster Critical Damage Bonus'
}

// The reward lines every waystone mod carries, by key.
const REWARD = [
  [/^Monsters have (\d+)% more Effectiveness$/, 'effect'],
  [/^(\d+)% more Rarity of Items found in this Area$/, 'rarity'],
  [/^(\d+)% more Pack size$/, 'pack'],
  [/^(\d+)% more Waystones found in Area$/, 'waystones'],
  [/^(\d+)% more Magic and Rare Monsters$/, 'magicRare'],
  // Rides with "more Magic and Rare Monsters", same number: not shown apart.
  [/^Rare Monsters have (\d+)% more chance of Monster Modifiers$/, null],
  // Desecrated mods show their rewards as raw stat ids.
  [/^map map item drop chance \+% final from map \[(\d+)\]$/, 'waystones'],
  [/^map item drop rarity \+% final from map \[(\d+)\]$/, 'rarity'],
  [/^map pack size \+% final from map \[(\d+)\]$/, 'pack'],
  [/^map number of (?:magic|rare) packs \+% \[(\d+)\]$/, 'magicRare']
]

function rewardOf (line) {
  for (const [re, key] of REWARD) {
    const m = re.exec(line)
    if (m) return { key, value: Number(m[1]) }
  }
  return undefined
}

// Waystones page: a plain table of Level | Prefix/Suffix | Description.
function waystoneRows (html, tabId) {
  const at = html.indexOf(`id="${tabId}"`)
  if (at < 0) throw new Error(`no ${tabId} table`)
  const seg = html.slice(at, html.indexOf('</table>', at))
  const rows = []
  for (const tr of seg.matchAll(/<tr>(.*?)<\/tr>/gs)) {
    const cells = [...tr[1].matchAll(/<td[^>]*>(.*?)<\/td>/gs)].map(m => m[1])
    if (cells.length < 3) continue
    // Raw stat lines ("map ground effect radius [20]") aren't shown in game;
    // keep only the reward ones.
    const lines = plain(cells[2]).filter(l => !l.includes('[') || rewardOf(l))
    if (!lines.length) continue
    rows.push({ kind: cells[1].includes('Suffix') ? 'S' : 'P', lines })
  }
  return rows
}

// Group rows into families by their mod lines (rewards and numbers aside).
function families (rows, source) {
  const byKey = new Map()
  for (const row of rows) {
    const mod = []
    const rewards = {}
    for (const line of row.lines) {
      const r = rewardOf(line)
      if (r) { if (r.key) rewards[r.key] = Math.max(rewards[r.key] ?? 0, r.value); continue }
      const t = template(line)
      mod.push({ ...t, text: GAME_WORDING[t.text] ?? t.text })
    }
    if (!mod.length) continue
    const key = mod.map(m => m.text).join('\n')
    let fam = byKey.get(key)
    if (!fam) {
      fam = { lines: mod.map(m => m.text), kind: row.kind, source, rewards, tiers: [] }
      byKey.set(key, fam)
    }
    fam.tiers.push(mod.flatMap(m => m.rolls))
  }
  // Lowest roll first, so the last tier is the strongest.
  for (const fam of byKey.values()) {
    fam.tiers.sort((a, b) => Math.abs(a[0]?.[1] ?? 0) - Math.abs(b[0]?.[1] ?? 0))
    if (fam.tiers.every(t => t.length === 0)) delete fam.tiers
  }
  return [...byKey.values()]
}

// Tablet pages embed `new ModsView({...})` with the rollable mods in "normal".
function modsView (html) {
  const at = html.indexOf('new ModsView(')
  if (at < 0) return null
  const start = at + 'new ModsView('.length
  let depth = 0; let inStr = false; let i = start
  for (; i < html.length; i++) {
    const c = html[i]
    if (inStr) { if (c === '\\') i++; else if (c === '"') inStr = false; continue }
    if (c === '"') inStr = true
    else if (c === '{') depth++
    else if (c === '}' && --depth === 0) { i++; break }
  }
  return JSON.parse(html.slice(start, i))
}


async function fromPoe2db () {
  const waystones = await page('Waystones')
  const waystoneMods = [
    ...families(waystoneRows(waystones, 'WaystonesMods'), 'waystone'),
    ...families(waystoneRows(waystones, 'DesecratedWaystoneMods'), 'desecrated')
  ]

  // poe2db names some Temple tablet mods by their internal id
  // ("TowerIncursionPackSize"): those have no name in game, so none here.
  const modName = name => /[a-z][A-Z]/.test(name) && !/\s/.test(name) ? '' : name

  // Tablet mods: the shared ones roll on every tablet ("default" spawn tag),
  // the rest only on their own type.
  const tabletMods = new Map()
  for (const type of TABLETS) {
    const view = modsView(await page(`${type}_Tablet`))
    if (!view) throw new Error(`${type} Tablet: no mod list`)
    for (const m of view.normal) {
      const lines = plain(m.str).map(template)
      const key = lines.map(l => l.text).join('\n')
      const own = m.spawn_no.some(t => t.startsWith('tower_augment_'))
      let mod = tabletMods.get(key)
      if (!mod) {
        mod = { lines: lines.map(l => l.text), kind: m.ModGenerationTypeID === '2' ? 'S' : 'P', name: modName(m.Name), rolls: lines.flatMap(l => l.rolls), tablets: own ? [] : null }
        tabletMods.set(key, mod)
      }
      if (own && mod.tablets && !mod.tablets.includes(type)) mod.tablets.push(type)
    }
  }
  // tablets: null = rolls on every tablet type.
  return { v: 1, source: 'poe2db.tw', built: new Date().toISOString().slice(0, 10), waystone: waystoneMods, tablet: [...tabletMods.values()] }
}

// Old first lines the game words differently now (its singular for a mod that
// only rolls 1, "an additional"): ratings saved under them move by
// RENAMED_KEYS in map-mods/poe2/waystone-rules.ts, so list them for a check.
function renamed (old, out) {
  const norm = l => l.toLowerCase().replace(/\ban additional\b/, '# additional').replace(/s\b/g, '')
  const lines = []
  for (const kind of ['waystone', 'tablet']) {
    const now = out[kind].map(r => r.lines[0])
    for (const r of old?.[kind] ?? []) {
      const was = r.lines[0]
      if (now.includes(was)) continue
      const to = now.filter(l => norm(l) === norm(was))
      lines.push(`${kind}: ${was} -> ${to.length ? to.join(' | ') : '(gone)'}`)
    }
  }
  return lines
}

async function main () {
  const old = existsSync(OUT) ? JSON.parse(readFileSync(OUT, 'utf8')) : null
  let out
  if (process.argv.includes('--poe2db')) out = await fromPoe2db()
  else {
    const { openGame } = await import('../../scripts/game-data/game-data.mjs')
    const { poe2WaystoneMods } = await import('../../scripts/game-data/poe2-waystone.mjs')
    const game = await openGame('poe2')
    const mods = await poe2WaystoneMods(game, old)
    if (mods.waystone.length < 30 || mods.tablet.length < 30) throw new Error(`only ${mods.waystone.length} waystone and ${mods.tablet.length} tablet mods read: has the game data changed?`)
    out = { v: 1, source: `the game's tables (${game.version})`, built: new Date().toISOString().slice(0, 10), ...mods }
  }
  writeFileSync(OUT, JSON.stringify(out) + '\n')
  console.log(`${out.waystone.length} waystone families, ${out.tablet.length} tablet mods -> ${OUT}`)
  const moved = renamed(old, out)
  if (moved.length) console.log(`first lines no longer in the file (check RENAMED_KEYS in map-mods/poe2/waystone-rules.ts) (${moved.length}):\n  ${moved.join('\n  ')}`)
}

main().catch(e => { console.error(e); process.exit(1) })
