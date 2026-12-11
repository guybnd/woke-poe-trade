// Fills in art for PoE 2 items that have none in items.ndjson ("%NOT_FOUND%":
// every item new in 1.0, traps, many gems) from where items get listed:
// poe.ninja's PoE 2 replies for the league (exchange items' images, unique
// rows' icons) and the trade site's bulk exchange list (data/static). GGG's
// CDN urls hold a hash only GGG can make, so an item gets art once someone
// lists it: rerun this as the league fills up. A full data build keeps the
// art it filled (refresh-poe2-data.mjs carries every line's icon over).
//
//   node scripts/build-poe2-item-art.mjs [--league <name>] [--check]
//
// --league: the poe.ninja league (default: the first indexed non-Standard
// softcore league). --check: print what would change, write nothing.
// The app fills the rest as it goes too: web/woke/ui/poe2/listed-art.ts learns
// art from the poe.ninja rows and trade listings it loads.
import fs from 'fs'
import path from 'path'
import { fileURLToPath } from 'url'
import { fillListedArt, listedArt } from './poe2-item-build.mjs'
import { ninjaTypes } from './poe2-data-shape.mjs'

const HERE = path.dirname(fileURLToPath(import.meta.url))
const ITEMS = path.join(HERE, '../public/data/poe2/en/items.ndjson')
const UA = { 'User-Agent': 'woke-poe-trade poe2 data build' }

async function getJson (url) {
  const res = await fetch(url, { headers: UA, signal: AbortSignal.timeout(30_000) })
  if (!res.ok) throw new Error(`${url}: HTTP ${res.status}`)
  return res.json()
}

function arg (name) {
  const i = process.argv.indexOf(name)
  return i === -1 ? undefined : process.argv[i + 1]
}

/** Every reply a source gave; one that fails is reported and skipped. */
async function readAll (urls) {
  const out = []
  for (const url of urls) {
    try {
      out.push(await getJson(url))
    } catch (e) {
      console.warn(`skipped: ${e.message}`)
    }
  }
  return out
}

async function main () {
  let league = arg('--league')
  if (!league) {
    const state = await getJson('https://poe.ninja/poe2/api/data/index-state')
    league = (state.economyLeagues ?? []).find(l => l.indexed && !l.hardcore && l.name !== 'Standard')?.name
    if (!league) throw new Error('no indexed PoE 2 league on poe.ninja: pass --league')
  }
  const q = encodeURIComponent(league)
  const types = ninjaTypes()
  const exchange = await readAll(types.exchange.map(t => `https://poe.ninja/poe2/api/economy/exchange/current/overview?league=${q}&type=${t}`))
  const items = await readAll(types.item.map(t => `https://poe.ninja/poe2/api/economy/stash/current/item/overview?league=${q}&type=${t}`))
  const [staticReply] = await readAll(['https://www.pathofexile.com/api/trade2/data/static'])
  const tradeStatic = (staticReply?.result ?? []).flatMap(g => (g.entries ?? []).map(e => [g.id, e.id, e.text, e.image]))

  const art = listedArt({ exchange, items, tradeStatic })
  const text = fs.readFileSync(ITEMS, 'utf8')
  const eol = text.includes('\r\n') ? '\r\n' : '\n'
  const lines = text.split(/\r?\n/).filter(Boolean).map(l => JSON.parse(l))
  const { lines: out, filled } = fillListedArt(lines, art)
  const left = out.filter(i => i.icon === '%NOT_FOUND%').length
  console.log(`league: ${league}; ${art.length} listed pictures (poe.ninja ${exchange.length + items.length} replies, trade site ${tradeStatic.length} exchange entries)`)
  console.log(`items with art filled: ${filled.length}${filled.length ? ': ' + filled.slice(0, 30).join(' | ') + (filled.length > 30 ? ' | …' : '') : ''}`)
  console.log(`items still without art: ${left}`)
  if (process.argv.includes('--check') || !filled.length) return
  fs.writeFileSync(ITEMS, out.map(l => JSON.stringify(l)).join(eol) + eol)
  console.log('written: items.ndjson')
}

main().catch(e => { console.error(e.message); process.exit(1) })
