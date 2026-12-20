// PoE 2's League mechanics rail and dock icon: each mechanic's `art` is a PoE 2
// item with real art (PoE 1's stand-ins, Ritual Splinter and the rest, aren't
// in PoE 2's data).
import fs from 'fs'
import path from 'path'
import { describe, expect, it } from 'vitest'
import { POE2_MECHANICS } from '@/web/woke/mechanics/poe2/mechanics'

describe('PoE 2 rail art', () => {
  const lines = fs.readFileSync(path.join(__dirname, '../../../public/data/poe2/en/items.ndjson'), 'utf8').split('\n')
  const icon = (name: string) => {
    const line = lines.find(l => l.includes(`"name":${JSON.stringify(name)}`))
    return line ? (JSON.parse(line) as { icon?: string }).icon : undefined
  }

  it('every PoE 2 mechanic has an item with real art', () => {
    for (const m of POE2_MECHANICS) {
      expect(m.art, m.id).toBeTruthy()
      const src = icon(m.art!)
      expect(src, `${m.id}: ${m.art}`).toMatch(/^https:\/\/web\.poecdn\.com\//)
    }
  })
})
