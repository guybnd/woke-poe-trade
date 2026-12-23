// The check before a filter is written (validate.ts) knows PoE 2's lines: the
// game refuses a whole filter over one bad line. The reference PoE 2 filter's
// real files pass it, after the 1.0 name pass.
import fs from 'fs'
import path from 'path'
import zlib from 'zlib'
import { describe, expect, it } from 'vitest'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import { validateFilter } from '@/web/woke/loot-filter/validate'
import { keepGameNames, readFilterNames } from '@/web/woke/loot-filter/poe2/filter-names'

describe("NeverSink's real PoE 2 files pass the check after the 1.0 name pass", () => {
  const DIR = path.join(__dirname, '../../../../testing/fixtures/filters/neversink2')
  const names = readFilterNames(JSON.parse(fs.readFileSync(path.join(__dirname, '../../../public/data/poe2/filter-names.json'), 'utf8')))
  for (const f of fs.readdirSync(DIR).filter(n => n.endsWith('.gz')).sort()) {
    it(f, () => {
      const doc = parseFilter(zlib.gunzipSync(fs.readFileSync(path.join(DIR, f))).toString('utf8'))
      expect(keepGameNames(doc, names)).toBeGreaterThan(0)
      expect(validateFilter(doc).map(p => p.message)).toEqual([])
    })
  }
})
