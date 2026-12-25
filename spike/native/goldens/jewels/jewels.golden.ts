// What today's Jewel searcher and Forbidden pairs window work out, in both games: a line
// for each question, [what, what was asked, the answer]. The seeds' answers are sums of the
// whole answer: WOKE_JEWELS_FULL=<folder> writes the answers there, and the Rust test (with
// it set too) then shows where the two differ. It also says how long each scan took.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import * as Data from '@/assets/data'
import { ITEMS_ITERATOR, STAT_BY_REF_V2, STATS_ITERATOR } from '@/assets/data'
import { CLASSES, cheapest, classOf, ascendancyShown, forbiddenNotables, groupsFor, jewelQuery, jewelText } from '@/web/woke/forbidden/notables'
import { TAG_ORDER, TIERS, affinityRef, groupByTag, paleQuery, paleSummary, searchAffinities, tagCounts as paleCounts, type AffinityFile } from '@/web/woke/megalo/pale/affinities'
import { ALLOCATES_REF, ALLOCATES_STAT, poe2MegaloQuery, poe2NotablePool, type TreeNodeLike } from '@/web/woke/megalo/poe2/pool'
import { POE2_DEFENCE_LINE, POE2_MINION_LINE, POE2_TAGS, POE2_TAG_BY_ID } from '@/web/woke/megalo/poe2/tags'
import { POOLS, POOL_FILES, rareMods, searchWords, shownMods, textMatches, type JewelEmotionFile, type JewelModFile } from '@/web/woke/megalo/rare/pool'
import { bestTotal, mustMatch, noJewelFits, onlyJewel, rareQuery, searchBase } from '@/web/woke/megalo/rare/query'
import { RARE_TAGS, tagArtUrl, tagLook, tagsFromBuild, tagsOf } from '@/web/woke/megalo/rare/tags'
import { rareStat } from '@/web/woke/megalo/rare/trade'
import { POE1_TAG_SET, buildTags, defaultOn, megaloQuery, notablePool, scoreNotables, suggestedMinWeight, tagWeights, type Notable, type TagSet } from '@/web/woke/megalo/score'
import { TAGS } from '@/web/woke/megalo/tags'
import { JEWELS, JEWEL_IDS, Timeless, type TimelessFile } from '@/web/woke/megalo/timeless/engine'
import { rank, rolledLines, scan, statOptions, type Hit } from '@/web/woke/megalo/timeless/find'
import { pricesFrom, readSeed, seedQuery, seedsPerSearch } from '@/web/woke/megalo/timeless/query'

const DATA = path.resolve(__dirname, '../../../../renderer/public/data')
const FULL = process.env.WOKE_JEWELS_FULL
const json = <T>(f: string) => JSON.parse(fs.readFileSync(path.join(DATA, f), 'utf-8')) as T

let seed = 20261225
function random () {
  seed = (seed + 0x6D2B79F5) | 0
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296
}
const below = (n: number) => Math.floor(random() * n)
const one = <T>(of: readonly T[]): T => of[below(of.length)]
const some = <T>(of: readonly T[], n: number): T[] => { const left = [...of]; return Array.from({ length: Math.min(n, left.length) }, () => left.splice(below(left.length), 1)[0]) }
const chance = (p: number) => random() < p
/** FNV-1a, twice. */
function sum (text: string): string {
  let a = 0x811c9dc5
  let b = 0x01234567
  for (const c of Buffer.from(text, 'utf-8')) { a = Math.imul(a ^ c, 0x01000193); b = Math.imul(b ^ c, 0x01000193) }
  return (a >>> 0).toString(16) + '.' + (b >>> 0).toString(16)
}

class Out {
  lines: string[] = []
  full: string[] = []
  say (what: string, asked: unknown, answer: unknown) { this.lines.push(JSON.stringify([what, asked, answer])) }
  /** A long answer, as its sum. */
  long (what: string, asked: unknown, answer: unknown) { const t = JSON.stringify(answer); this.full.push(t); this.say(what, asked, sum(t)) }
  write (name: string) {
    fs.writeFileSync(path.join(__dirname, `${name}.ndjson.gz`), gzipSync(this.lines.join('\n') + '\n', { level: 9 }))
    if (FULL) { fs.mkdirSync(FULL, { recursive: true }); fs.writeFileSync(path.join(FULL, `${name}.txt`), this.full.join('\n') + '\n') }
    console.log(`${name}: ${this.lines.length} answers`)
  }
}

const maxDivs = [null, null, 0, 1, 2.5, 40]
/** Megalomaniac: its pool, scores and searches. */
function megalo (o: Out, pool: Notable[], unknown: number, id: (n: Notable) => { statId: string, option?: number }, set: TagSet) {
  o.say('pool', null, [unknown, pool.map(n => [n.name, n.stats])])
  o.say('tags', null, scoreNotables(pool, new Map(), set).map(r => r.tags))
  const ids = set.list.map(t => t.id)
  for (let i = 0; i < 80; i++) {
    const found = some(ids, below(9))
    const main = some(found, below(4))
    if (i % 4 === 0) { for (const l of [found, main]) if (!l.includes('Minions')) l.push('Minions') }
    const edits = { add: some([...ids, 'Gone'], below(4)), drop: some(found, below(2)) }
    const order = (l: string[]) => ids.filter(x => l.includes(x))
    const f = { found: order(found), main: order(main) }
    const w = tagWeights(f, edits, set)
    const rows = scoreNotables(pool, w, set)
    const on = defaultOn(rows)
    o.say('score', [f.found, f.main, edits], [[...w].sort(([a], [b]) => a < b ? -1 : 1), sum(JSON.stringify(rows.map(r => [r.name, r.matched, r.weak, r.weight]))), rows.slice(0, 5).map(r => [r.name, r.matched, r.weak, r.weight]), [...on], suggestedMinWeight(rows.filter(r => on.has(r.name)).map(r => r.weight))])
  }
  for (let i = 0; i < 60; i++) {
    const picks = some(pool, i < 50 ? below(14) : 45).map(n => ({ n: n.name, weight: below(21) * 5, must: chance(0.15) }))
    const rule = { mode: one(['count', 'weight'] as const), need: 1 + below(3), minWeight: below(200), maxDiv: one(maxDivs) }
    const asked = picks.map(p => ({ ...id(pool.find(n => n.name === p.n)!), weight: p.weight, must: p.must }))
    o.say('megalo', [picks.map(p => [p.n, p.weight, p.must]), rule], set === POE1_TAG_SET ? megaloQuery(asked, rule) : poe2MegaloQuery(asked, rule))
  }
}
/** Rare jewels. */
function rare (o: Out, game: 'poe1' | 'poe2', jewels: ReadonlySet<number> | null) {
  const file = json<JewelModFile>(POOL_FILES[game])
  const emotions = game === 'poe2' ? json<JewelEmotionFile>('poe2/emotions.json') : null
  for (const alt of [false, true]) {
    const pool = POOLS[game][alt ? 'alt' : 'jewels']
    const mods = rareMods(file, pool, emotions)
    o.say('rare', alt, mods.map(m => [m.key, m.gen, m.text, m.lo, m.hi, m.tags, m.kinds.map(k => pool.cols.findIndex(c => c.kind === k)), m.source, m.emotions ?? [], rareStat(m.text, m.source, jewels)]))
    if (!alt && emotions) o.say('rare-without-emotions', alt, rareMods(file, pool).map(m => m.key))
    for (let i = 0; i < 60; i++) {
      // Mostly mods of one jewel, else they'd never fit together.
      const from = chance(0.7) ? mods.filter(m => m.kinds.includes(one(pool.cols).kind)) : mods
      const on = some(from, i < 55 ? below(7) : 34).map(m => ({ m, min: chance(0.4) && m.hi != null ? m.hi : null, weight: one([1, 2, 5, 0.5, 12]), must: chance(0.25) }))
      const rule = { mode: one(['count', 'weight'] as const), need: below(5), minWeight: one([null, 0, 40, 12.5]), maxDiv: one(maxDivs) }
      const picks = on.flatMap(p => { const s = rareStat(p.m.text, p.m.source, jewels); return s ? [{ statId: s.id, flip: s.flip, min: p.min, weight: p.weight, must: p.must }] : [] })
      const ticked = on.map(p => p.m)
      const must = mustMatch(on, rule.mode, rule.need).map(p => p.m)
      const type = searchBase(ticked, pool)
      o.say('rare-search', [alt, on.map(p => [mods.indexOf(p.m), p.min, p.weight, p.must]), rule],
        [rareQuery(picks, { ...rule, category: pool.category, type }), onlyJewel(ticked, pool)?.base ?? null, noJewelFits(must, pool), bestTotal(on.map(p => ({ ...p.m, weight: p.weight, must: p.must })), pool)])
    }
    for (const q of ['', 'fire', 'crit  chance', 'MAX life', 'zzz', 'energy shield']) for (const tags of [[], some(RARE_TAGS.map(t => t.id), 2)]) {
      const w = searchWords(q)
      o.say('rare-shown', [alt, q, tags], (w.length ? mods.filter(m => textMatches(m.text, w)) : shownMods(mods, tags)).map(m => mods.indexOf(m)))
    }
  }
}
function tags (o: Out, game: 'poe1' | 'poe2', texts: string[], names: string[]) {
  o.say('rare-tags', null, texts.map(t => [t, tagsOf(t)]))
  const all = [...new Set([...names, ...RARE_TAGS.map(t => t.id), ...TAG_ORDER, 'Other', 'Quarterstaves', 'Hexes', 'Something new'])]
  o.say('looks', null, all.map(n => { const l = tagLook(n); return [n, l.id, l.colour, tagArtUrl(n, game)] }))
  for (let i = 0; i < 20; i++) { const b = some(names, below(8)); o.say('from-build', b, tagsFromBuild(b)) }
}

it('PoE 1', async () => {
  await Data.init()
  const o = new Out()
  const tree = json<{ nodes: Array<[number, number, number, string, string, string[], number[], string, number, number, number, string?]>, clusters: { named: Record<string, { stats: string[], key?: number }> } }>('tree/passive-tree.json')
  const all = notablePool(tree.clusters.named)
  const stat = (n: string) => { const s = STAT_BY_REF_V2(`1 Added Passive Skill is ${n}`); return s && 'trade' in s ? s.trade.ids.explicit?.[0] : undefined }
  const pool = all.filter(n => stat(n.name))
  megalo(o, pool, all.length - pool.length, n => ({ statId: stat(n.name)! }), POE1_TAG_SET)
  const gems = [...ITEMS_ITERATOR('"namespace":"GEM')].map(g => g.refName)
  expect(gems.length).toBeGreaterThan(300)
  for (let i = 0; i < 300; i++) {
    const mainGems = some(gems, below(7))
    const n = (p: number, to: number) => chance(p) ? below(to) : undefined
    const stats = { Life: chance(0.1) ? 1 : n(0.8, 6000), EnergyShield: n(0.6, 6000), MinionTotalDPS: n(0.3, 1000), TotalDPS: n(0.8, 1000), CombinedDPS: n(0.5, 1000), TotalDotDPS: n(0.4, 1500) }
    const src = { mainGems, gems: [...mainGems, ...some(gems, below(16))], stats: Object.fromEntries(Object.entries(stats).filter(([, v]) => v != null)) }
    o.say('build', src, buildTags(src))
  }
  rare(o, 'poe1', null)
  tags(o, 'poe1', pool.flatMap(n => n.stats), TAGS.map(t => t.id))

  // Forbidden pairs.
  const nodes = new Map(tree.nodes.map(n => [n[0], { name: n[4], stats: n[5], ...(n[11] ? { asc: n[11] } : {}) }]))
  const pairs = forbiddenNotables(STATS_ITERATOR('matching modifier on Forbidden'), id => nodes.get(id))
  o.say('pairs', null, pairs.map(n => [n.name, n.node, n.cls, n.group, n.stats, jewelQuery(n, 'flame', 'securable'), jewelQuery(n, 'flesh', 'any')]))
  o.say('pair-text', null, pairs.slice(0, 5).map(n => [jewelText(n, 'flame'), jewelText(n, 'flesh')]))
  const names = [...new Set([...tree.nodes.flatMap(n => n[11] ? [n[11]] : []), ...CLASSES, 'Warden', 'Raider', 'Nobody', ''])]
  o.say('classes', null, names.map(n => [n, classOf(n), ascendancyShown(n)]))
  for (const c of CLASSES) for (const a of [null, ...new Set(pairs.filter(p => p.cls === c).map(p => p.group))]) o.say('groups', [c, a], groupsFor(pairs, c, a).map(g => [g.group, g.mine, g.rows.map(r => r.node)]))
  for (const l of [[], [[3, 'chaos'], [1, 'divine']], [[2, 'divine'], [0, 'chaos'], [5, 'exalted']], [[5, 'mirror']]] as Array<Array<[number, string]>>) o.say('cheapest', l, cheapest(l.map(([priceAmount, priceCurrency]) => ({ priceAmount, priceCurrency })), l.length + 3, 180.5))

  // Timeless jewels.
  const f = json<TimelessFile>('tree/timeless.json')
  const t = new Timeless(f)
  const ids = f.nodes.map(n => n[0])
  const starts = new Map(tree.nodes.filter(n => n[3] === 'start').map(n => [n[0], new Set(n[6])]))
  for (const n of tree.nodes) for (const to of n[6]) starts.get(to)?.add(n[0])
  const slots = tree.nodes.filter(n => n[3] === 'jewel' && n[0] < 0x10000 && f.nodes.some(m => m[0] === n[0]))
  const ring = (s: typeof slots[number]) => tree.nodes.filter(n => n[0] < 0x10000 && Math.hypot(n[1] - s[1], n[2] - s[2]) < 1800).map(n => n[0])
  const hits = (h: Hit[]) => h.map(x => [x.want, x.node, Math.round(x.part * 1e9) / 1e9, x.lines])
  for (const jewel of JEWEL_IDS) {
    const { min, max, step } = JEWELS[jewel]
    const count = (max - min) / step + 1
    const options = statOptions(t, jewel)
    o.say('options', jewel, options.map(x => [x.key, x.name, x.lines, x.types, x.icon ?? null]))
    // 4,000 passives and seeds of each.
    const asked = Array.from({ length: 4000 }, () => [one(ids), min + below(count) * step] as [number, number])
    o.long('made', [jewel, asked.map(a => a.join(' ')).join(',')], asked.map(([node, s]) => { const r = t.result(jewel, node, s); return r && [r.skill && [r.skill.row.name, r.skill.rolls, rolledLines(r.skill)], r.adds.map(a => [a.rolls, rolledLines(a)])] }))
    if (JEWELS[jewel].spreads) for (const s of some(slots, 4)) { const seeds = Array.from({ length: 200 }, () => min + below(count) * step); o.long('spread', [s[0], seeds], seeds.map(n => t.spread(s[0], n))) }
    for (let i = 0; i < 4; i++) {
      const slot = one(slots)
      const asc = JEWELS[jewel].path ? one(f.asc!.filter(a => a[3].length))[0] : null
      const near = JEWELS[jewel].spreads ? ids : JEWELS[jewel].path ? [...some(ring(slot), 25), ...f.asc!.find(a => a[0] === asc)![3]] : ring(slot)
      const scope = i % 2 ? some(near, Math.ceil(near.length / 4)) : near
      const wants = some(options, 1 + below(5)).map((x, k) => ({ key: x.key, weight: one([10, 5, 1, 3.5]), must: i === 3 && k === 0 }))
      const from = performance.now()
      const found = (await scan(t, { jewel, socket: slot[0], nodes: scope, keys: wants.map(w => w.key), ascendancy: asc }))!
      const took = performance.now() - from
      const own = i % 2 ? null : min + below(count) * step
      const keep = i === 2 ? (n: number) => n % 3 === 0 : () => true
      const r = rank(jewel, found, wants, own, keep)
      console.log(`${jewel} at ${slot[0]}, ${scope.length} passives, ${wants.length} wants: ${took.toFixed(0)} ms, ${r.seeds.length} seeds`)
      o.long('scan', [jewel, slot[0], scope, asc, wants, own, i === 2, Math.round(took)], [r.seeds.map(s => [s.seed, s.score, s.hits.length]), r.seeds.slice(0, 60).map(s => hits(s.hits)), r.mine && [r.mine.rank, r.mine.seed.score, hits(r.mine.seed.hits)]])
    }
    const kaom = ['kaom', 'rakiata', 'kiloava']
    for (const c of [kaom.slice(0, 1), kaom]) { const seeds = Array.from({ length: seedsPerSearch(c) }, () => min + below(count) * step); const m = one(maxDivs); o.say('seeds', [jewel, c, seeds, m], seedQuery({ jewel, conquerors: c, seeds, maxDiv: m })) }
    for (const line of [`Commanded leadership over ${min + 40 * step} warriors under Kaom`, `Bathed in the blood of ${max} [sacrificed|sacrificed souls]`, `Carved to glorify ${max + step} new faithful`, `Remembrancing [x|${min}] songworthy deeds`, 'No number', `${min + 1}`]) o.say('seed', [jewel, line], readSeed(['Something else', line], jewel))
  }
  for (const all of [true, false]) o.say('prices', all, [...pricesFrom([1, 2, 3], [{ seed: 2, amount: 5, currency: 'chaos' }, { seed: null, amount: 7, currency: 'chaos' }, { seed: 2, amount: 9, currency: 'divine' }], all)])
  // The way from a socket to the start, through a build's passives.
  const linked = new Map(ids.map(id => [id, f.nodes.find(n => n[0] === id)![3]]))
  for (let i = 0; i < 300; i++) {
    const slot = one(slots)[0]
    const asc = one(f.asc!)
    // Grown from the class's start until it holds the socket, or gives up.
    const taken = new Set<number>(chance(0.8) ? [asc[1]] : [])
    const next = [...starts.get(asc[1]) ?? []]
    for (let k = 0; next.length && k < 700 && !(taken.has(slot) && k > 200); k++) { const id = next.splice(chance(0.6) ? 0 : below(next.length), 1)[0]; if (taken.has(id) || starts.has(id)) continue; taken.add(id); next.push(...linked.get(id) ?? []) }
    if (chance(0.7)) taken.add(asc[2])
    const start = chance(0.5) ? asc[1] : undefined
    o.say('way', [slot, [...taken], start ?? null, t.ascendancy(taken)], t.path(slot, taken, starts, start))
  }
  o.say('starts', null, [...starts].map(([id, by]) => [id, [...by]]))
  for (const a of f.asc!) o.say('picks', a[0], [t.hasPicks(a[0]), t.startOf(a[0]), Array.from({ length: 60 }, (_, i) => t.ascendancyPick(a[0], 100 + i * 131))])
  o.write('jewels-poe1')
})

it('PoE 2', async () => {
  Data.useGameData('poe2')
  await Data.init()
  const o = new Out()
  const set: TagSet = { list: POE2_TAGS, byId: POE2_TAG_BY_ID, minion: POE2_MINION_LINE, defence: POE2_DEFENCE_LINE, minionBuildAt: 2 }
  const tree = json<{ nodes: TreeNodeLike[] }>('poe2/passive-tree.json')
  const stat = STAT_BY_REF_V2(ALLOCATES_REF)
  const options = new Set<number>()
  for (const m of stat && 'matchers' in stat ? stat.matchers : []) if (typeof m.value === 'number' && !m.noExplicit) options.add(m.value)
  const { pool, hash, unknown } = poe2NotablePool(tree.nodes, options)
  megalo(o, pool, unknown, n => ({ statId: ALLOCATES_STAT, option: hash.get(n.name)! }), set)
  // As explicit-pools.ts reads them.
  const kinds = json<{ kinds: Record<string, { cls: string, ids: number[] }> }>('poe2/explicit-pools.json').kinds
  const jewels = new Set(Object.values(kinds).filter(k => k.cls === 'Jewel').flatMap(k => k.ids))
  rare(o, 'poe2', jewels)
  tags(o, 'poe2', pool.flatMap(n => n.stats), POE2_TAGS.map(t => t.id))

  // Pale Sovereign's Demand.
  const { list } = json<AffinityFile>('poe2/affinities.json')
  const id = (tier: string, name: string) => { const s = STAT_BY_REF_V2(affinityRef(tier as 'Lesser', name)); return s && 'trade' in s ? s.trade.ids.explicit?.[0] ?? null : null }
  o.say('pale-stats', null, list.map(a => [a.tier, a.name, id(a.tier, a.name)]))
  o.say('pale-counts', null, TAG_ORDER.filter(t => paleCounts(list).get(t)).map(t => [t, paleCounts(list).get(t)]))
  for (const q of ['', 'crushing', 'max life', 'FIRE dam', 'zzz']) for (const picked of [[], ['Attack'], some(TAG_ORDER, 5), [...TAG_ORDER]]) {
    const s = searchAffinities(list, q)
    const g = q ? groupByTag(s.list, s.tags) : groupByTag(list, picked)
    o.say('pale-groups', [q, picked], g.map(x => [x.tag, x.rows.map(r => [r.name, TIERS.map(t => r.tiers[t]?.lines ?? null)])]))
  }
  for (let i = 0; i < 80; i++) {
    const picks = some(list, below(7)).map(a => ({ tier: a.tier, name: a.name, statId: id(a.tier, a.name)! })).filter(p => p.statId)
    const mode = one(['tier', 'any'] as const)
    const need = below(5)
    const maxDiv = one(maxDivs)
    o.say('pale', [picks.map(p => [p.tier, p.name, p.statId]), mode, need, maxDiv], [paleQuery(picks, { mode, need, maxDiv }), paleSummary(picks, mode, need)])
  }
  o.write('jewels-poe2')
})
