// What today's rules make of readings: real ones off the test screenshots,
// the same with letters misread, and odd prices. Read by crates/over/tests.
import fs from 'fs'
import path from 'path'
import { brotliCompressSync, brotliDecompressSync } from 'zlib'
import { ALL_ESSENCES, matchEssence, parseMonolith, rateMonolith, shortEssenceName } from '../../../../renderer/src/web/woke/essence-scan/essences'
import { bestPriceOf, parseRewardText, rewardOf, runeFromTooltip, RUNES, scoreRows, setCombinations } from '../../../../renderer/src/web/woke/runeshape/runes'
import { matchRumour, matchRumourMap, rateRumourLines, RUMOURS } from '../../../../renderer/src/web/woke/runeshape/rumours'
import { formatSigned, formatChaos } from '../../../../renderer/src/web/woke/ui/format'

const here = (f: string) => path.join(__dirname, f)
let seed = 7
const rand = (n: number) => { seed = (seed * 1103515245 + 12345) % 2147483648; return Math.floor(seed / 65536) % n }
const STRAYS = 'abcdefghijklmnopqrstuvwxyz  |.,0123456789İéK'
/** A line as a bad read gives it. */
function misread (s: string, times: number): string {
  for (; times > 0; times--) {
    const at = rand(s.length + 1)
    const c = STRAYS[rand(STRAYS.length)]
    s = [s.slice(0, at) + c + s.slice(at), s.slice(0, at) + s.slice(at + 1), s.slice(0, at) + c + s.slice(at + 1), c + c + ' ' + s, s + ' ' + c + c + c][rand(5)]
  }
  return s
}

it('saves what today makes of them', () => {
  const read = JSON.parse(brotliDecompressSync(fs.readFileSync(here('../screen/today.json.br'))).toString())
  const real: string[][] = []
  const texts = (v: unknown): void => {
    if (Array.isArray(v)) { if (v.length && v.every(x => typeof x === 'string')) real.push(v as string[]); else v.forEach(texts) } else if (v && typeof v === 'object') Object.values(v).forEach(texts)
  }
  for (const s of read.scenes) if (s.ask !== 'art') texts(s.is)
  const names = ALL_ESSENCES.map(e => e.name)
  const lines = [...new Set([...real.flat(), ...names, ...names.flatMap(n => [1, 2, 3, 4, 5, 6].map(t => misread(n, t)))])]
  const essence = {
    lines: lines.map(l => [l, matchEssence(l)?.name ?? null]),
    short: ALL_ESSENCES.map(e => [e.name, shortEssenceName(e)]),
    rated: [] as unknown[]
  }
  const labels = real.filter(l => parseMonolith(l))
  for (let i = 0; i < 400; i++) labels.push([...Array(1 + rand(5)).keys()].map(() => misread(names[rand(names.length)], rand(3))).concat(rand(5) ? [] : ['Corrupted']))
  labels.forEach((label, i) => {
    // Every third with some prices missing.
    const prices = Object.fromEntries(names.filter(() => i % 3 || rand(4)).map(n => [n, rand(3) ? rand(900) / 10 : rand(40000) / 100]))
    const flags = i % 4 ? ['Misery', 'Envy', 'Dread', 'Scorn'] : i % 8 ? [] : ['zeal', 'Insanity', 'Greed']
    const m = parseMonolith(label)
    const divine = i % 5 ? 180.4 : null
    const r = m && rateMonolith(m, flags, n => prices[n] ?? null, 1.3)
    essence.rated.push({ label, prices, flags, divine, rated: r, gain: r?.estimate ? formatSigned(r.estimate.bestGain, c => formatChaos(c, divine)) : null })
  })
  const table = JSON.parse(fs.readFileSync(here('../../../../renderer/public/data/runeshape-combinations.json'), 'utf8'))
  setCombinations(table)
  const panels = read.scenes.map((s: any) => s.is?.data).filter(Boolean)
  const combos = panels.filter((d: any) => d.kind === 'combos')
  const rewards: string[] = [...new Set<string>([...combos.flatMap((d: any) => d.rows.map((r: any) => r.text)), ...table.combinations.flatMap(([n, , q]: [string, number, number]) => [n, `${q || 1}x ${n}`, `${n} x${q}`, `Reward: ${n}`, n.slice(3, -2)]),
    'lOx Chaos Orb', 'x Chaos Orb', '1O× Divine Orb', 'i x Chaos Orb', '1234x Chaos Orb', 'Divine Orb x1O', 'level 19', 'Uncut Skill Gem level 195', '(Level 7) Thing (Level 8)', 'a:', ':b', '', '   ', 'ancient rune OF blades', 'xx'])]
  rewards.push(...rewards.flatMap(t => [1, 2, 3].map(n => misread(t, n))))
  const settings = [{}, { arcane: 5, tidal: 0.5, earth: 3 }].flatMap(weights => [[], ['arcane', 'tidal', 'moon', 'stone'], RUNES.map(r => r.id)].map(carried => ({ weights, carried, glyphs: [] as Array<[string, number, string]> })))
  const flip = (hash: string, n: number) => { let h = BigInt('0x' + hash); for (; n > 0; n--) h ^= 1n << BigInt(rand(64)); return h.toString(16).padStart(16, '0') }
  const scored = []
  for (const d of combos) {
    for (const set of settings) {
      for (let i = 0; i < 12; i++) {
        const rows = d.rows.map((r: any) => ({ ...r, text: i ? misread(rand(3) ? r.text : rewards[rand(rewards.length)], rand(4)) : r.text, keys: r.keys.map((k: any) => ({ ...k, hash: flip(k.hash, i ? rand(12) : 0) })) }))
        const some = rows.flatMap((r: any) => r.keys)
        const s = i % 4 === 3 && some.length ? { ...set, glyphs: [[some[0].hash, some[0].hue, 'bait'], ['zz', 1, 'moon']], carried: [...set.carried, `glyph:${some[some.length - 1].hash}`] } : set
        scored.push({ rows, set: s, is: scoreRows(rows, s as never).map(r => ({ score: r.score, best: r.best, keys: r.keys.map(k => ({ runeId: k.runeId, carryId: k.carryId, weight: k.weight, mark: k.mark, topPick: k.topPick })) })) })
      }
    }
  }
  const tips: string[][] = RUNES.flatMap(r => [0, 1, 2, 3].map(n => [misread('Some helm', n), misread(r.name, n), misread(n % 2 ? 'Runes gain: ' + r.effect : r.effect, n), 'ab ' + misread(r.name, 1)]))
  tips.push(...real, ['Iron Rune'], ['Storm Rune'], ['x gain', 'the gain'], [])
  const said = RUMOURS.flatMap(r => [r.name, ...r.aliases, r.map]).concat(real.flat())
  const talk = [...new Set([...said, ...said.flatMap(t => [1, 2, 4, 7].map(n => misread(t, n)))])]
  const lists = [...Array(80).keys()].map(() => [...Array(1 + rand(6)).keys()].map(() => talk[rand(talk.length)]))
  const prices = [...Array(60).keys()].map(i => [...Array(rand(6)).keys()].map(() => rand(4) ? (i % 2 ? rand(5) : 100 + rand(100) / 100) : null))
  const rune = {
    rewards: rewards.map(t => [t, parseRewardText(t), rewardOf(t)]), scored,
    tips: tips.map(t => [t, runeFromTooltip(t)?.id ?? null]),
    talk: talk.map(t => [t, matchRumour(t)?.rumour.id ?? null, matchRumourMap(t)?.rumour.id ?? null]),
    lists: lists.map(l => [l, rateRumourLines(l).findIndex(r => r.best)]),
    prices: prices.map(p => [p, bestPriceOf(p)])
  }
  fs.writeFileSync(here('rules.json.br'), brotliCompressSync(JSON.stringify({ essence, rune })))
  expect(labels.length).toBeGreaterThan(400)
})
