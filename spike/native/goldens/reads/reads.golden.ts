// What today's code makes of the Viscera table, the soul core table and made-up
// poe.ninja prices. Read by crates/reads/tests.
import fs from 'fs'
import path from 'path'
import { brotliCompressSync, brotliDecompressSync } from 'zlib'
import { findRow, findVariants, splitJsonBlob } from '../../../../renderer/src/web/background/price-blob'
import { levelTier, levelTierLabel, pickPriceRow, searchViscera, tierItemName, visceraHere, visceraItemText } from '../../../../renderer/src/web/woke/wickerman/viscera'
import type { VisceraTable } from '../../../../renderer/src/web/woke/wickerman/viscera'
import { CORES, coreResult, rankSkills, readImbuedLines } from '../../../../renderer/src/web/woke/soul-cores/imbue'
import type { SoulCoreData } from '../../../../renderer/src/web/woke/soul-cores/imbue'
import { cleanLevel20 } from '../../../../renderer/src/web/woke/soul-cores/clean-price'
import { listVersions, type NinjaGemRow } from '../../../../renderer/src/web/woke/gem-versions/versions'
import { carriedSlot } from '../../../../renderer/src/web/woke/runeshape/solver-view'
import { rewardOf, RUNES, scoreRows, setCombinations } from '../../../../renderer/src/web/woke/runeshape/runes'
import { ALL_ESSENCES, parseMonolith, rateMonolith } from '../../../../renderer/src/web/woke/essence-scan/essences'

const pub = (f: string) => JSON.parse(fs.readFileSync(path.join(__dirname, '../../../../renderer/public/data', f), 'utf8'))
let seed = 11
const rand = (n: number) => { seed = (seed * 1103515245 + 12345) % 2147483648; return Math.floor(seed / 65536) % n }
const graph = [0, 1, 2, 2, 3, 4, 5]

it('saves what today makes of them', () => {
  const t = pub('league/viscera.json') as VisceraTable
  const d = pub('soul-cores.json') as SoulCoreData
  const shape = (s: string) => s.split('\n')[0].replace(/\(-?\d+(?:\.\d+)?--?\d+(?:\.\d+)?\)|\d+(?:\.\d+)?/g, '#')

  // poe.ninja's prices: some versions without a row, some with another effect's row only.
  const viscera = new Map<string, any>()
  for (const v of t.viscera) {
    v.tiers.forEach((tier, i) => {
      if (rand(5) === 0) return
      const name = tierItemName(v, i)
      const variant = rand(6) ? shape(tier.text) : 'Something else entirely'
      viscera.set(`${name}|${variant}`, { name, variant, chaos: 1 + rand(4000) / 10, graph })
    })
  }
  const skills = Object.keys(d.skills)
  const gems = skills.flatMap(name => [['20/20', 0], ['20', 0], ['20/10', 0], ['21/20c', 0], ['20/20c', 0], ['1/20', 0]]
    .filter(() => rand(3)).map(([variant]) => ({ name, variant, chaos: 1 + rand(3000) / 10, graph })))
  const feed = {
    currencyOverviews: [{ type: 'Currency', lines: [{ name: 'Divine Orb', chaos: 180, graph }, ...CORES.slice(0, 3).map((c, i) => ({ name: c.name, chaos: 20 + i * 15, graph }))] }],
    itemOverviews: [{ type: 'Viscera', lines: [...viscera.values()] }, { type: 'SkillGem', lines: gems }]
  }
  const db = splitJsonBlob(JSON.stringify(feed))

  const bits = [...new Set(t.viscera.flatMap(v => [v.name, v.name.slice(2, 9), v.name.split(' ').reverse().join(' '), v.act?.boss ?? '', v.act?.zone ?? '', ...v.maps.flatMap(m => [m.boss, m.map]), ...v.tiers.map(x => x.text.split(' ').slice(-2).join(' '))]))]
  const queries = ['', 'ab', '  head ', 'QUEEN', 'life regen', '%%%', '...', ...bits.filter(() => rand(3) === 0)]
  const zones = [...new Set(t.viscera.flatMap(v => [v.act?.zone ?? '', ...v.maps.map(m => m.map), ...v.maps.map(m => m.map.replace(/\s*\(.*/, ''))]))]
  const wick = {
    search: queries.map(q => [q, searchViscera(t, q, 9999).map(h => [h.v.name, h.rank, h.why ?? null])]),
    here: zones.flatMap(z => [null, 1, 3, 6, 10].map(act => [z, act, visceraHere(t, z, act).map(h => [h.v.name, h.boss, h.unsure])])),
    tiers: t.viscera.map(v => [v.name, [null, 1, 67, 68, 77, 78, 86].map(l => levelTier(v, l)), v.tiers.map((x, i) => [tierItemName(v, i), pickPriceRow(findVariants(db, 'ITEM', tierItemName(v, i)), x.text)?.chaos ?? null])]),
    labels: [null, 1, 67, 68, 77, 78, 86].map(l => [l, levelTierLabel(l)])
  }

  const lines = skills.flatMap(name => d.skills[name].s.filter(() => rand(3)).map(i => ({ name, variant: d.supports[i].name.replace(rand(2) ? / Support$/ : /$^/, ''), chaosValue: rand(9000) / 10, listingCount: rand(12) })))
  const prices = readImbuedLines(lines)
  const corePrices = Object.fromEntries(CORES.map(c => [c.id, findRow(db, { ns: 'ITEM', name: c.name, variant: undefined })?.info.chaos ?? null]))
  const clean = (skill: string) => {
    const rows = findVariants(db, 'GEM', skill) as unknown as NinjaGemRow[]
    return rows.length ? cleanLevel20(listVersions(rows, [], { vaal: false, level: 20, quality: 20, corrupted: false }), 20) : null
  }
  const soul = {
    lines,
    ranked: CORES.map(c => rankSkills({ data: d, prices, corePrices }, c.id, clean).map(r => [r.skill, r.colour, r.clean, r.result.cost, r.result.good, r.result.bad, r.result.badChance, r.result.average, r.result.profit, r.result.profitChance])),
    rolls: skills.filter(() => rand(12) === 0).map(skill => [skill, CORES.map(c => coreResult({ skill, data: d, prices, corePrices, cleanGem: clean(skill) ?? 0 }, c)?.outcomes.map(o => [o.support, o.colour, o.bad, o.chance, o.chaos]) ?? null)])
  }
  const runes = [...RUNES.map(r => r.id), 'glyph-nobody'].map(id => carriedSlot(id))
  // What the windows list of the screenshots today's reader was tried on. `unnamed` is in WidgetRuneshapeScan.vue alone.
  const read = JSON.parse(brotliDecompressSync(fs.readFileSync(path.join(__dirname, '../screen/today.json.br'))).toString())
  const priced = Object.fromEntries(ALL_ESSENCES.map((e, i) => [e.name, 1 + (i * 37 % 101)]))
  const monoliths = (lines: string[]) => {
    const m = parseMonolith(lines)
    const r = m && rateMonolith(m, ['Misery', 'Envy', 'Dread', 'Scorn'], n => priced[n] ?? null, 1)
    return r && [r.rows.map(x => x.essence.type).join(' · '), r.verdict, r.totalChaos]
  }
  setCombinations(pub('runeshape-combinations.json'))
  const unnamed = (rows: any[]) => {
    const seen = new Set<string>()
    return scoreRows(rows, { weights: {}, carried: [], glyphs: [] } as never).flatMap(row => row.keys.filter(k => !k.runeId && !seen.has(k.carryId) && seen.add(k.carryId))
      .map(k => [k.carryId, `${(rewardOf(row.text)?.name ?? row.text.trim()) || 'A row'}, rune ${k.cellIndex + 1} of ${k.cellCount}`]))
  }
  const screens = {
    prices: priced,
    one: read.scenes.filter((s: any) => s.ask === 'essence' && s.is?.lines).map((s: any) => [s.name, s.is.lines, monoliths(s.is.lines)]),
    all: read.scenes.filter((s: any) => s.ask === 'labels').map((s: any) => [s.name, s.is, s.is.map((l: any) => monoliths(l.lines))]),
    runes: read.scenes.filter((s: any) => s.is?.data?.kind === 'combos').map((s: any) => [s.name, s.is.data.rows, unnamed(s.is.data.rows)])
  }
  expect(screens.one.length).toBeGreaterThan(9)
  expect(wick.search.length).toBeGreaterThan(50)
  expect(visceraItemText(t.viscera[0], 0)).toContain('Viscera')
  fs.writeFileSync(path.join(__dirname, 'reads.json.br'), brotliCompressSync(JSON.stringify({ feed, wick, soul, runes, screens })))
})
