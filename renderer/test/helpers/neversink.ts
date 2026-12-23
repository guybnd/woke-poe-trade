// NeverSink's real filters, every strictness level, for the loot filter tests.
import fs from 'fs'
import path from 'path'
import zlib from 'zlib'
import { FIXTURES } from './game-data'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import { settleDoc } from '@/web/woke/loot-filter/match'
import type { FilterDoc } from '@/web/woke/loot-filter/parse'

export const LEVELS = ['0-SOFT', '1-REGULAR', '2-SEMI-STRICT', '3-STRICT', '4-VERY-STRICT', '5-UBER-STRICT', '6-UBER-PLUS-STRICT'] as const
export type Level = typeof LEVELS[number]

const DIR = path.join(FIXTURES, 'filters/neversink')
const cache = new Map<string, string>()

function gz (name: string): string {
  let text = cache.get(name)
  if (text == null) {
    text = zlib.gunzipSync(fs.readFileSync(path.join(DIR, `${name}.filter.gz`))).toString('utf8')
    cache.set(name, text)
  }
  return text
}

export function neverSink (level: Level = '1-REGULAR'): string {
  return gz(level)
}

// The parsed filter, parsed once and shared by a file's tests: only for
// reading and walking items, never for a test that edits it (parseFilterCopy
// is for those).
const docs = new Map<Level, FilterDoc>()
export function neverSinkDoc (level: Level = '1-REGULAR'): FilterDoc {
  let doc = docs.get(level)
  if (!doc) docs.set(level, doc = settleDoc(parseFilter(neverSink(level))))
  return doc
}

// A styled copy, which differs from the default in its actions.
export function neverSinkStyled (): string {
  return gz('VAAL-3-STRICT')
}

// Every .filter under WOKE_NEVERSINK_DIR (a NeverSink-Filter checkout), for a
// one-off run over all styles or a newer version. Empty without the variable.
export function extraFilters (): Array<{ name: string, text: string }> {
  const root = process.env.WOKE_NEVERSINK_DIR
  if (!root) return []
  const out: Array<{ name: string, text: string }> = []
  const walk = (dir: string) => {
    for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
      const full = path.join(dir, e.name)
      if (e.isDirectory() && e.name !== '.git') walk(full)
      else if (e.isFile() && e.name.endsWith('.filter')) out.push({ name: path.relative(root, full), text: fs.readFileSync(full, 'utf8') })
    }
  }
  walk(root)
  return out
}

// The newest NeverSink release (8.21.2, testing/fixtures/filters/neversink-latest):
// the yardstick the strictness corpus compares with (Guy 2026-12-02: "use
// NeverSink's up to date models"). Refresh the files when NeverSink releases.
const LATEST = path.join(FIXTURES, 'filters/neversink-latest')
export function neverSinkLatest (level: Level): string {
  const key = `latest:${level}`
  let text = cache.get(key)
  if (text == null) {
    text = zlib.gunzipSync(fs.readFileSync(path.join(LATEST, `${level}.filter.gz`))).toString('utf8')
    cache.set(key, text)
  }
  return text
}
