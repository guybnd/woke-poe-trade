// What the on-screen reads say in a test (`marks read`, `marks say`, `marks tooltip`:
// crates/over), what today's app made of the same pictures (goldens/screen), and the
// internet's answers for them. For reads.mjs and looks.mjs.
import fs from 'node:fs'
import path from 'node:path'
import zlib from 'node:zlib'

let today = null
/** What today's app read off a picture. */
export function golden (ctx, scene) {
  today ??= new Map(JSON.parse(zlib.brotliDecompressSync(fs.readFileSync(path.join(ctx.native, 'goldens/screen/today.json.br')))).scenes.map(s => [s.name, s.is]))
  const is = today.get(scene)
  if (!is) throw new Error(`goldens/screen has no "${scene}"`)
  return is
}
export const picture = (ctx, name) => path.join(ctx.repo, 'testing/fixtures/screens', `${name}.png`)
export const truth = (ctx, name) => JSON.parse(fs.readFileSync(path.join(ctx.repo, 'testing/fixtures/screens', `${name}.json`), 'utf8'))

/** `{ kind: "read" | "say" | "tooltip", of, is, at }` of a line of the app's, or null. `at`: seconds since the start. */
export function heard (line) {
  const m = /^\s*(\d+\.\d+)?\s*app: marks (read|say|tooltip) (.*)$/.exec(line)
  if (!m) return null
  const cut = m[2] === 'read' ? m[3].indexOf(' ') : -1
  try { return { kind: m[2], of: m[3].slice(0, Math.max(cut, 0)), is: JSON.parse(m[3].slice(cut + 1)), at: Number(m[1]) } } catch { return null }
}
/** Something is drawn. */
export const drawn = say => !!say && !!(say.essence?.card || say.essence?.pins?.length || say.expedition || say.trees?.build || say.trees?.atlas)

/** A tier's price: a higher one is never cheaper, or the app takes them for fake. */
export const PRICES = { Weeping: 1, Wailing: 2, Screaming: 3 }
const RINGS = [['Original Sin', 90], ['Blackflame', 180], ["Ming's Heart", 5]]
const KINDS = ['Anger', 'Doubt', 'Woe', 'Spite', 'Hatred', 'Greed', 'Envy', 'Misery', 'Rage', 'Scorn', 'Dread']
/** The variables for a start whose internet is files of its own: no site is ever asked. */
export function saved (ctx, kept) {
  const web = path.join(kept, 'web'), fixtures = path.join(ctx.repo, 'testing/fixtures'), put = (file, what) => { const f = path.join(web, 'http', file); fs.mkdirSync(path.dirname(f), { recursive: true }); fs.writeFileSync(f, JSON.stringify(what)) }
  fs.cpSync(path.join(fixtures, 'http'), path.join(web, 'http'), { recursive: true })
  const dense = 'poe.ninja/poe1/api/economy/current/dense/overviews.json', graph = [0, 0, 0, 0, 0, 0, 0]
  const all = JSON.parse(fs.readFileSync(path.join(web, 'http', dense), 'utf8')), rows = type => all.itemOverviews.find(o => o.type === type).lines
  rows('Essence').push(...KINDS.flatMap(k => Object.entries(PRICES).map(([tier, chaos]) => ({ name: `${tier} Essence of ${k}`, chaos, graph }))))
  rows('UniqueAccessory').push(...RINGS.map(([name, chaos]) => ({ name, variant: 'Amethyst Ring', chaos, graph })))
  put(dense, all)
  const currency = JSON.parse(fs.readFileSync(path.join(fixtures, 'poe2-ninja/Currency.json'), 'utf8')), per = currency.core.rates.chaos
  put('poe.ninja/poe2/api/economy/exchange/current/overview.json', currency)
  put('poe.ninja/poe2/api/economy/stash/current/item/overview.json', { core: { ...currency.core, items: [] }, lines: RINGS.map(([name, chaos]) => ({ name, baseType: 'Amethyst Ring', primaryValue: chaos / per, listingCount: 40 })) })
  fs.mkdirSync(path.join(web, 'native'), { recursive: true })
  fs.writeFileSync(path.join(web, 'native/leagues-poe2.json'), JSON.stringify({ result: [{ id: 'Standard', realm: 'poe2', text: 'Standard' }] }))
  // The rings' real pictures, by the addresses the app's data has for them.
  const dir = path.join(fixtures, 'unid-art'), { icons } = JSON.parse(fs.readFileSync(path.join(dir, 'shots.json'), 'utf8')), art = {}
  for (const [game, folder] of [['poe1', ''], ['poe2', 'poe2/']]) {
    for (const l of fs.readFileSync(path.join(ctx.repo, 'renderer/public/data', folder, 'en/items.ndjson'), 'utf8').split('\n')) {
      if (!l.includes('"base":"Amethyst Ring"')) continue
      const { refName, icon } = JSON.parse(l), file = icons[game].find(i => i.name === refName)?.file
      if (file && icon.startsWith('https://web.poecdn.com')) art[icon.slice('https://web.poecdn.com'.length)] = path.join(dir, file)
    }
  }
  fs.writeFileSync(path.join(kept, 'art.json'), JSON.stringify(art))
  return { WOKE_SAVED_WEB: web, WOKE_SAVED_ART: path.join(kept, 'art.json') }
}

/** One table for all the reads of a run, to hold against today's app's `reads.md` (tools/reads). */
export function time (ctx, game, what, cells) {
  const file = path.join(ctx.results, 'read-times.md')
  if (!fs.existsSync(file)) fs.writeFileSync(file, '# How long the on-screen reads took\n\nThe first is the first since its app started, unless it says otherwise.\n\n| Game | Read | First, ms | Again, ms | Marks off while read again, ms |\n|---|---|---|---|---|\n')
  fs.appendFileSync(file, `| PoE ${game} | ${what} | ${[0, 1, 2].map(i => cells[i] ?? '').join(' | ')} |\n`)
}
