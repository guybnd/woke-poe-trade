// What today's rules make of readings: real ones off the test screenshots,
// the same with letters misread, and odd prices. Read by crates/over/tests.
import fs from 'fs'
import path from 'path'
import { brotliCompressSync, brotliDecompressSync } from 'zlib'
import { ALL_ESSENCES, matchEssence, parseMonolith, rateMonolith, shortEssenceName } from '../../../../renderer/src/web/woke/essence-scan/essences'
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
  fs.writeFileSync(here('rules.json.br'), brotliCompressSync(JSON.stringify({ essence })))
  expect(labels.length).toBeGreaterThan(400)
})
