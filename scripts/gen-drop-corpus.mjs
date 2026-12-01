// The drop corpus's sources (WOKEPOET-859): real PoE 1 items from the app's
// own stash and trade-sale reads, trimmed to what a loot filter sees, one per
// distinct drop, plus the newest saved price snapshot. Run on a PC with the
// app's data; see testing/fixtures/drops/README.md.
//
//   node scripts/gen-drop-corpus.mjs [league]
//
// Writes testing/fixtures/drops/poe1-prices.json and poe1-drops.json (every
// drop with expect "Hidden": run the test with WOKE_DROPS_ACCEPT=1, then
// review the steps it wrote before committing).
import fs from 'node:fs'
import path from 'node:path'
import os from 'node:os'

const league = process.argv[2] ?? 'Covens'
const APP = path.join(process.env.APPDATA ?? path.join(os.homedir(), '.config'), 'woke-poe-trade')
const OUT = path.resolve(import.meta.dirname, '../testing/fixtures/drops')
const FIXTURE_ITEMS = path.resolve(import.meta.dirname, '../testing/fixtures/items')
const read = f => JSON.parse(fs.readFileSync(path.join(APP, f), 'utf8'))

// Prices: the newest snapshot, chaos to 3 figures.
const snapDir = path.join(APP, 'woke-market', league, 'snapshots')
const snap = JSON.parse(fs.readFileSync(path.join(snapDir, fs.readdirSync(snapDir).sort().pop()), 'utf8'))
const r3 = x => Number(x.toPrecision(3))
const prices = { league: snap.league, ts: snap.ts, divine: snap.divine, items: snap.items.map(i => [i.type, i.name, i.variant || '', r3(i.chaos), i.gaps || 0]) }
// Cluster jewels come from their own poe.ninja page; keep the last file's.
const old = path.join(OUT, 'poe1-prices.json')
prices.clusters = fs.existsSync(old) ? JSON.parse(fs.readFileSync(old, 'utf8')).clusters : []
const priced = new Set(prices.items.map(i => i[1]))

// Not ground drops any more (retired, or a beast imprint).
const SKIP = /^Imprint$|Sextant$| Net$|^Blessing of |^Prophecy$|Bestiary Orb$|Cartographer's Seal$|^(Perandus|Silver) Coin$|^Eternal Orb$|^(Harbinger's|Engineer's) (Orb|Shard)$|^Vial of |Scouting Report$|Recombinator$|Power Core$|Maven's Chisel of|Flawless Breachstone$|^Skittering Delirium Orb$/

function size (icon) {
  try {
    const j = JSON.parse(Buffer.from(icon.split('/image/')[1].split('/')[0], 'base64').toString())
    const o = Array.isArray(j) ? j[2] : j
    return o?.w ? [o.w, o.h] : null
  } catch { return null }
}

const drops = []
const seen = new Set()
function add (src, i) {
  const frame = i.frame ?? i.frameType
  const t = i.tip ?? {}
  if (SKIP.test(i.baseType)) return
  // Standard's stackables this league no longer has (scarabs, shards, old fragments).
  if (src === 'standard-stash' && [0, 5, 6].includes(frame) && !/\(Tier \d+\)/.test(i.baseType) && !priced.has(i.baseType)) return
  const mods = i.mods ?? [...(t.implicitMods ?? []).map(m => m.description), ...(t.explicitMods ?? []).map(m => m.description)]
  const d = { src, name: i.name || '', typeLine: i.typeLine, baseType: i.baseType, frame }
  if ((i.stack ?? 1) > 1) d.stack = i.stack
  if (i.ilvl ?? t.ilvl) d.ilvl = i.ilvl ?? t.ilvl
  if (i.links) d.links = i.links
  if (i.corrupted || t.corrupted) d.corrupted = true
  if (i.unidentified) d.unidentified = true
  if (i.gemLevel) d.gemLevel = i.gemLevel
  if (i.quality) d.quality = i.quality
  if (i.foulborn) d.foulborn = true
  if (t.influences) d.influences = Object.keys(t.influences)
  if (t.sockets) d.sockets = t.sockets
  if (t.enchantMods) d.enchants = t.enchantMods
  if (mods.length) d.mods = mods.slice(0, 12)
  const sz = size(i.icon ?? '')
  if (sz) d.size = sz
  if (i.price) d.sold = i.price
  const unique = frame === 3 || frame === 10
  const key = [frame, d.baseType, unique ? d.name : '', d.ilvl >= 86 ? 86 : d.ilvl >= 82 ? 82 : d.ilvl >= 75 ? 75 : 0, d.links ?? 0, !!d.corrupted, d.gemLevel ?? 0, d.quality >= 20 ? 20 : 0, d.foulborn ?? 0,
    (d.influences ?? []).join(), frame === 2 && /Map/.test(d.baseType) ? mods.filter(m => /Originator|Delirium|Mirage/.test(m)).length : 0].join('|')
  if (seen.has(key)) return
  seen.add(key)
  // Stackables lie on the ground one at a time, not as the stash's pile.
  drops.push({ item: d, ...(d.stack > 1 ? { stack: 1 } : {}), expect: 'Hidden' })
}
for (const [f, src] of [[`woke-personal/stash/${league}.json`, `${league.toLowerCase()}-stash`], ['woke-personal/stash/Standard.json', 'standard-stash']]) {
  if (!fs.existsSync(path.join(APP, f))) continue
  for (const t of read(f).tabs) for (const i of t.items) add(src, i)
}
for (const s of read(`woke-personal/sales/${league}.json`).sales) add(`${league.toLowerCase()}-sale`, { ...s, frame: s.frameType })
// The Ctrl+C fixtures (not the itemised beast: it never drops).
for (const f of fs.readdirSync(FIXTURE_ITEMS).sort()) if (!/^beast-/.test(f)) drops.push({ text: f, expect: 'Hidden' })

fs.mkdirSync(OUT, { recursive: true })
fs.writeFileSync(path.join(OUT, 'poe1-prices.json'), JSON.stringify(prices).replace(/\],\[/g, '],\n[').replace(/\},\{/g, '},\n{'))
fs.writeFileSync(path.join(OUT, 'poe1-drops.json'), '[\n' + drops.map(d => JSON.stringify(d)).join(',\n') + '\n]\n')
console.log(`${drops.length} drops, ${prices.items.length} prices (${prices.league})`)
