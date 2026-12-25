// Random plans on GGG's own atlas tree through today's Atlas strategies: the tree as it's read,
// paths and refunds, links of every site, totals, colours, costs with made-up prices, guides,
// strategy codes, regex folders and what lit lines of a screenshot make.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import * as T from '@/web/woke/atlas/tree'
import * as A from '@/web/woke/atlas/atlas-tree'
import * as S from '@/web/woke/atlas/strategies'
import { planColours } from '@/web/woke/atlas/mechanic-colours'
import { planMarks } from '@/web/woke/atlas/plan-marks'
import { rewritePlannerLinks } from '@/web/woke/atlas/planner-link'
import { rewriteHypostasisLinks } from '@/web/woke/atlas/hypostasis'
import { atlasTotals, filterTotals } from '@/web/woke/atlas/totals'
import * as L from '@/web/woke/atlas/loadout'
import { parseGuideText } from '@/web/woke/atlas/guide'
import { readStrategyCode, strategyCode } from '@/web/woke/atlas/strategy-code'
import { readShots, ringNodes, ringProbes, shotLines } from '@/web/woke/atlas/shot-import'
import { lineProbes } from '@/web/woke/pob-builds/tree-overlay'
import { threadCounts } from '@/web/woke/atlas/thread-art'

let seed = 91
const rnd = () => {
  seed = (seed + 0x6D2B79F5) | 0
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296
}
const some = (n: number) => Math.floor(rnd() * n)
const one = <X>(list: readonly X[]): X => list[some(list.length)]
const said = <X>(f: () => X): X | { error: string } => { try { return f() } catch (e) { return { error: (e as Error).message } } }
const copy = <X>(v: X): X => JSON.parse(JSON.stringify(v))
const B64 = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_'
const read = (p: string) => JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../../..', p), 'utf8'))
const url64 = (b: number[]) => Buffer.from(b).toString('base64url')

const TREES = ['renderer/public/spare-tree/data.json', 'testing/fixtures/atlas-tree-export.json']

/** Any passives that join the start, in an order they could be taken. */
function plan (m: A.AtlasTreeModel, n: number): number[] {
  const taken = new Set<number>()
  const all = [...m.nodes.values()].filter(x => x.kind !== 'mastery' && x.id !== m.start).map(x => x.id)
  while (taken.size < n) for (const id of A.pathTo(m, taken, one(all)).reverse()) if (taken.size < n) taken.add(id)
  return [...taken]
}
/** The two sites' own short codes, as they write them. */
function planner (m: A.AtlasTreeModel, want: Set<number>, picks: Record<number, number>, skip: number[]): string {
  const bits: number[] = []
  const seen = new Set([m.start]); const order = [m.start]
  for (let i = 0; i < order.length; i++) {
    for (const id of [...(m.links.get(order[i]) ?? [])].sort((a, b) => a - b)) {
      if (seen.has(id) || skip.includes(id)) continue
      seen.add(id); bits.push(want.has(id) ? 1 : 0)
      if (want.has(id)) order.push(id)
    }
  }
  for (const id of order) { const v = m.variants.get(id); if (v) { const x = Math.max(0, v.findIndex(o => o.effect === picks[id])); bits.push(x >> 2 & 1, x >> 1 & 1, x & 1) } }
  const out = [0xa1]
  for (let i = 0; i < bits.length; i += 8) out.push(Array.from({ length: 8 }, (_, k) => bits[i + k] ?? 0).reduce((a, b) => a * 2 + b, 0))
  while (out.length > 2 && out[out.length - 1] === 0) out.pop()
  return url64(out)
}
function hypostasis (m: A.AtlasTreeModel, want: Set<number>, picks: Record<number, number>): string {
  const bits: number[] = []; const items: Array<[number, number | undefined]> = []
  const seen = new Set([m.start]); const order = [m.start]
  for (let i = 0; i < order.length; i++) {
    for (const id of [...(m.links.get(order[i]) ?? [])].sort((a, b) => a - b)) {
      if (seen.has(id)) continue
      seen.add(id); bits.push(want.has(id) ? 1 : 0)
      if (!want.has(id)) continue
      const v = m.variants.get(id); const x = v ? v.findIndex(o => o.effect === picks[id]) + 1 : 0
      if (v) for (let b = Math.ceil(Math.log2(v.length + 1)) - 1; b >= 0; b--) bits.push(x >> b & 1)
      items.push([id, x ? x - 1 : undefined]); order.push(id)
    }
  }
  const s = items.sort((a, b) => a[0] - b[0]).map(([id, c]) => c === undefined ? String(id) : `${id}:${c}`).join(',')
  let h = 0x811c9dc5
  for (const c of s) h = Math.imul(h ^ c.charCodeAt(0), 0x01000193)
  h = ((h >>> 24) ^ h) & 0xffffff
  let out = [18, 12, 6, 0].map(b => B64[(h >>> b) & 63]).join('')
  for (let i = 0; i < bits.length; i += 6) out += B64[Array.from({ length: 6 }, (_, k) => bits[i + k] ?? 0).reduce((a, b) => a * 2 + b, 0)]
  return out
}
/** poeatlasplanner's and poeplanner's, by their own rules. */
function poeAtlasPlanner (nodes: number[], picks: Record<number, number>, countFirst: boolean, tail: boolean): string {
  const b = [2]; const text = (s: string) => b.push(s.length, ...Buffer.from(s)); const num = (n: number) => { while (n > 127) { b.push(n & 127 | 128); n >>= 7 } b.push(n) }
  text('3.30.0'); text('3.30.0-r1')
  const ids = [...nodes].sort((x, y) => x - y)
  if (countFirst) { num(ids.length); num(150) } else { num(150); num(ids.length) }
  let was = 0
  for (const id of ids) { num(id - was); was = id }
  if (tail) { const p = ids.map((id, i) => [i, picks[id]]).filter(x => x[1] != null); num(p.length); for (const [i, e] of p) { num(i); num(e) } }
  return url64(b)
}
const poePlanner = (nodes: number[]) => { const two = (n: number) => [n & 255, n >> 8]; return url64([...two(3), ...two(30), 0, ...two(nodes.length), ...nodes.flatMap(two), 0, 0]) }

const TYPES = ['Breach', 'ritual', 'Legion', 'Abyss']
const ITEMS = [['Currency', 'Chaos Orb', 1], ['Currency', 'Vaal Orb', 1.5], ['Currency', 'Orb of Alchemy', 0.2], ['Scarab', 'Breach Scarab', 3], ['Scarab', 'Breach Scarab of Splintering', 9], ['Fragment', 'Sacrifice at Dusk', 2], ['Wombgift', 'Ancient Wombgift', 5, '40'], ['Wombgift', 'Ancient Wombgift', 7, '75'], ['Wombgift', 'Ancient Wombgift', 11, '84'], ['Thread', 'Breach Thread', 4], ['Oil', 'Clear Oil', 0.5], ['UniqueArmour', 'Tabula Rasa', 10], ['Essence', 'Deafening Essence of Greed', 2.5]]
  .map(([kind, name, chaos, variant]) => ({ type: kind, name, chaos, ...(variant ? { variant } : {}) })) as any[]
const LINES = ['4x Vaal Orb', 'Orb of Alchemy x2', '2 Chaos Orbs', 'Breach Scarab', '- 1x breach scarab', '• 3 × Ancient Wombgift', '100x Vaal Orb', '0 Vaal Orb', '', '  ', 'scarab', 'Greed', '12', 'x3', 'Nothing at all', '2x Tabula Rasa', 'Tabula', 'Clear Oils X4', 'Élan', 'a; 2 Vaal Orb;b']
const GUIDE = ['Best farming strategy:', '# Title #', '3x Breach Threads', 'Ritual Thread x12', 'Legion Threads', 'breach thread', '9 Abyss Thread', 'Blight Thread', '1x Breach Scarab', '* 4x Sacrifice at Dusk', '5 omens on the map device', 'Use Chisel and Alch', 'scour then vaal orb', '"!reflect|regen"', '"a" "b"', 'https://example.com/guide', 'This is a long line that is not a title since it goes on for more than sixty letters', 'Tree: https://www.pathofexile.com/fullscreen-atlas-skill-tree/AAAABgAAAgABAAIA.', 'My tree is here https://poeplanner.com/atlas-tree/AwAeAAAAAA== and some more words', '', '8 mod corrupted maps', '8-mod maps', '3 Cool things here', '3 cool things']
const BITS = ['', ' ', 'https://', 'www.', 'pathofexile.com/', 'atlas-skill-tree/', 'poeplanner.com/', 'atlas-tree/', 'a/6ROH', 'poeatlasplanner.com/', '#p=', '?x=1', '#', 'AAAABgAAAgABAAIA', '.', ',', 'AAAABAAA', '%20', '/', '=', 'AgYzLjMwLjA']
const strategy = (id: number) => ({
  id, name: one(['', 'Juice', 'Breach/rush', 'a\\b', 'Juice (2)', ' x ']), folder: one(['', 'A', 'A/B', ' A / B ', 'AB', 'A\\C']), league: one(['', 'Mirage']), tags: one([[], ['a', 'b']]), treeUrl: one(['', 'https://x']),
  threads: one([[], [{ type: 'Breach', count: 8 }], [{ type: 'Breach', count: 2 }, { type: 'Ritual', count: 3 }, { type: 'Breach', count: 1 }]]), scarabs: one(['', '1x Vaal Orb\nBreach Scarab']), device: one(['', 'Kirac']), regex: one(['', '"x"']), notes: one(['', 'Élan'])
}) as S.AtlasStrategy

it('writes the atlas goldens', () => {
  const out: unknown[] = []
  for (const file of TREES) {
    const json = read(file)
    for (const url of ['', T.DEFAULT_ATLAS_DATA_URL, 'https://x.test/y/DATA.json?v=3']) {
      const m = A.readAtlasTree(json, url)
      out.push({
        kind: 'model', file, url, start: m.start, points: m.points, mechanics: m.mechanics, groups: m.art.groups, sheets: Object.fromEntries(Object.entries(m.art.sprites).map(([k, s]: any) => [k, [s.url, Object.keys(s.coords).length]])), icons: [...m.mechanicArt.keys()].sort(),
        ...(url ? {} : { nodes: [...m.nodes.values()], links: [...m.links], variants: [...m.variants], mechanicOf: [...m.mechanicOf] })
      })
    }
    const m = A.readAtlasTree(json)
    const data = T.parseAtlasData(json)
    const ids = [...m.nodes.keys()]
    const pickSome = (nodes: number[]) => Object.fromEntries(nodes.filter(id => m.variants.has(id) && rnd() < 0.8).map(id => [id, one(m.variants.get(id)!).effect]))
    for (let n = 0; n < 60; n++) {
      const nodes = plan(m, one([1, 5, 30, 90, 150]))
      const picks = pickSome(nodes)
      const taken = new Set(nodes); const want = one(ids); const gone = one(nodes)
      const link = A.encodeAtlasTree(nodes, picks)
      const threads = Array.from({ length: some(4) }, () => ({ type: one(TYPES), count: 1 + some(11) }))
      const totals = atlasTotals(m, nodes, picks)
      out.push({
        kind: 'plan', file, nodes, picks, want, path: A.pathTo(m, taken, want), gone, refund: A.refundSet(m, taken, gone), link, threads, warnings: L.treeWarnings(m, taken, threads), counts: threadCounts(threads),
        totals, filters: ['breach', ' MAP', 'zzz'].map(q => [q, filterTotals(totals, q)]), colours: [...planColours(nodes.map(id => m.mechanicOf.get(id) ?? ''))], marks: planMarks(nodes, id => m.nodes.get(id)),
        overview: (o => ({ ...o, groups: o.groups.map(g => [g.mechanic, g.nodes.map(x => x.id)]) }))(T.overview({ version: 6, nodes: [...nodes, 1], masteries: [] }, data))
      })
      const lines = n < 4 ? shotLines(m) : []
      if (lines.length) {
        const rings = ringNodes(m)
        if (n === 0) { const near = (v: number) => Math.round(v * 100) / 100; out.push({ kind: 'look', file, lines: lines.map((l, i) => [l.a, l.b, lineProbes(lines, m.nodes)[i].map(near)]), rings: rings.map((id, i) => [id, ringProbes(m, rings)[i].map(near)]) }) }
        for (let k = 0; k < 8; k++) {
          const lit = Array.from({ length: 1 + some(2) }, () => lines.map(l => (taken.has(l.a) || l.a === m.start) && (taken.has(l.b) || l.b === m.start) && rnd() < [1, 0.9, 0.6, 0][k % 4] || rnd() < 0.002))
          const glow = lit.map(() => rings.map(id => taken.has(id) && rnd() < 0.8 || rnd() < 0.02))
          const now = readShots(m, lines, lit, rings, glow)
          out.push({ kind: 'shots', file, lit: lit.map(l => lines.filter((_, i) => l[i]).map(x => [x.a, x.b])), rings: glow.map(l => rings.filter((_, i) => l[i])), now })
        }
      }
      const code = one([planner(m, taken, picks, []), planner(m, taken, picks, [27261, 53484]), nodes.map(id => rnd() < 0.3 ? `${id}.${some(9)}` : id).join(','), url64([0xa1, ...Array.from({ length: 30 }, () => some(256))]), Buffer.from(link.split('/').pop()!).toString(), '', '-'])
      const hyp = one([`t=${hypostasis(m, taken, picks)}`, `s=${nodes.map(id => rnd() < 0.3 ? `${id}:${some(9)}` : id).join(',')}`, `t=${hypostasis(m, taken, picks).slice(0, -2)}`, 'x=1'])
      for (const text of [`Look (https://atlas-blush-beta.vercel.app/#${code}), nice.`, `https://hypostasis.faith/atlas/${one(['', 'data.html', 'index.html?x=1', 'ruthless.html', 'other.html'])}#${hyp}.`]) {
        out.push({ kind: 'sites', file, text, now: said(() => rewritePlannerLinks(rewriteHypostasisLinks(text, m), m)), none: said(() => rewritePlannerLinks(rewriteHypostasisLinks(text, null), null)) })
      }
      for (const text of [link, `https://poeatlasplanner.com/#p=${poeAtlasPlanner(nodes, picks, rnd() < 0.5, rnd() < 0.7)}`, `https://poeplanner.com/atlas-tree/${poePlanner(nodes)}`, `https://poeplanner.com/${poePlanner(nodes)}`]) {
        const cut = rnd() < 0.3 ? text.slice(0, -1 - some(6)) : text
        out.push({ kind: 'link', text: cut, now: said(() => T.decodeTree(cut)), code: T.extractTreeCode(cut) })
      }
    }
  }
  for (let n = 0; n < 1500; n++) {
    const text = Array.from({ length: 1 + some(7) }, () => one(BITS)).join('')
    out.push({ kind: 'link', text, now: said(() => T.decodeTree(text)), code: T.extractTreeCode(text) })
  }
  for (let n = 0; n < 500; n++) {
    const text = Array.from({ length: some(5) }, () => one(LINES)).join(one(['\n', ';']))
    const threads = Array.from({ length: some(3) }, () => ({ type: one(TYPES), count: 1 + some(8) }))
    const lines = L.parseCostLines(text)
    out.push({ kind: 'costs', text, threads, lines, items: L.priceLines(lines, ITEMS).map(l => l.item && ITEMS.indexOf(l.item as any)), cost: L.strategyMapCost({ scarabs: text, threads }, ITEMS) })
  }
  out.push({ kind: 'items', items: ITEMS })
  for (let n = 0; n < 500; n++) { const text = Array.from({ length: some(9) }, () => one(GUIDE)).join(one(['\n', '\r\n'])); out.push({ kind: 'guide', text, now: parseGuideText(text) }) }
  for (let n = 0; n < 300; n++) {
    const all = Array.from({ length: 1 + some(5) }, (_, i) => strategy(i + 1)); const base = one(['', 'A', 'A/B'])
    const code = strategyCode(all.map(s => ({ ...s, regexes: rnd() < 0.5 ? [{ name: 'r', text: '"y"' }, { name: '', text: '' }] : [] })), base)
    const claimed = copy(all).map(s => rnd() < 0.3 ? { ...s, regexFolder: one(['Atlas strategies/Juice', 'Atlas strategies/A/Juice', 'Atlas strategies/Untitled (2)']) } : s); const was = copy(claimed)
    S.claimRegexFolders(claimed)
    out.push({ kind: 'code', all, base, code, now: said(() => readStrategyCode(code)), exported: S.exportStrategies(all), was, claimed: claimed.map(s => s.regexFolder), folders: S.allFolders(all, ['Z/Y']), found: ['juice', 'BREACH', 'élan', 'a b', 'vaal'].map(q => [q, all.filter(s => S.strategyMatches(s, q)).map(s => s.id)]) })
  }
  const odd = (v: unknown) => 'woke-atlas:' + Buffer.from(JSON.stringify(v)).toString('base64')
  for (const code of ['woke-atlas:', 'woke-atlas:###', ' woke-atlas:e30= ', odd([]), odd({ strategies: 3 }), odd({ strategies: [null, 3, { name: 4, threads: [{ type: 'X', count: '3' }, { type: 'Y', count: 'q' }, { count: 2 }, { type: 'Z', count: 99 }, { type: 'W', count: 2.5 }, { type: 'V', count: -4 }], tags: ['a', 3], regexes: [null, { text: 'q' }, { name: 'z' }] }] })]) out.push({ kind: 'odd', code, now: said(() => readStrategyCode(code)) })
  fs.writeFileSync(path.join(__dirname, 'atlas.ndjson.gz'), gzipSync(out.map(o => JSON.stringify(o)).join('\n'), { level: 9 }))
})
