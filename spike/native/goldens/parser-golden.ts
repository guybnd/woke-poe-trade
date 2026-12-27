// Shared by parser-poe1.golden.ts and parser-poe2.golden.ts: which item texts
// each game's goldens hold, and how they are written.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import { parseClipboard } from '@/parser'
import { fixture, fixtureFiles } from '../../../renderer/test/helpers/game-data'

export type Game = 'poe1' | 'poe2'
const HERE = __dirname

const FILES: Record<Game, () => string[]> = {
  poe1: () => [...dir('items'), ...dir('items-new-league'), ...dir('pickers/poe1'), ...dir('quest-items').filter(f => !f.includes('/poe2-')), ...dir('ninja-picks-price')],
  poe2: () => [...dir('poe2'), ...dir('pickers/poe2'), ...dir('quest-items').filter(f => f.includes('/poe2-'))]
}
const dir = (d: string) => fixtureFiles(d, '.txt').map(f => `${d}/${f}`)

export function writeGoldens (game: Game) {
  const cases: Array<{ id: string, text: string }> = FILES[game]().map(id => ({ id, text: fixture(id) }))
  // Item texts written inside the renderer's tests (capture.mjs).
  const embedded = JSON.parse(fs.readFileSync(path.join(HERE, 'embedded-items.json'), 'utf-8')) as Record<Game, string[]>
  embedded[game].forEach((text, i) => cases.push({ id: `embedded/${i}`, text }))
  save(game, cases, path.join(HERE, `parser-${game}.ndjson.gz`))
  // Local only: more texts to compare, as ndjson lines of [game, text],
  // each read as both games (a PoE 1 copy in PoE 2 is a check too).
  if (process.env.WOKE_EXTRA) {
    const extra = fs.readFileSync(process.env.WOKE_EXTRA, 'utf-8').split('\n').filter(Boolean).map(l => JSON.parse(l) as [Game, string])
    save(game, extra.map(([, text], i) => ({ id: `extra/${i}`, text })), `${process.env.WOKE_EXTRA}.${game}.gz`)
  }
}

// One JSON line per item. The game data's own records (stats, base types)
// repeat a lot, so each is written once, on the first line, and stands in the
// items as { "$": its index }.
function save (game: Game, cases: Array<{ id: string, text: string }>, file: string) {
  const log = console.log
  console.log = () => {} // the parser logs every error it catches
  const table: string[] = []
  const known = new Map<string, number>()
  const shorten = (value: unknown): unknown => {
    if (Array.isArray(value)) return value.map(shorten)
    if (value === null || typeof value !== 'object') return value
    if (('ref' in value && 'matchers' in value) || ('refName' in value && 'namespace' in value)) {
      const json = JSON.stringify(value)
      if (!known.has(json)) known.set(json, table.push(json) - 1)
      return { $: known.get(json) }
    }
    return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, shorten(v)]))
  }
  let errors = 0
  const lines = cases.map(({ id, text }) => {
    const res = parseClipboard(text)
    if (res.isErr()) errors += 1
    return JSON.stringify(res.isOk() ? { id, text, item: shorten(res.value) } : { id, text, error: res.error })
  })
  console.log = log
  fs.writeFileSync(file, gzipSync([`[${table.join(',')}]`, ...lines].join('\n') + '\n', { level: 9 }))
  console.log(`${game}: ${lines.length} items, ${errors} errors -> ${file}`)
}
