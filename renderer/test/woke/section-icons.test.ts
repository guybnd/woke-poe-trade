import fs from 'fs'
import path from 'path'
import { describe, expect, it } from 'vitest'
import { ALL_CATEGORIES } from '@/web/woke/loot-filter/currency-weights'
import { LEVELLING_ICONS, SECTION_ICONS } from '@/web/woke/loot-filter/section-icons'

// Every Loot section row shows art (WOKEPOET-771): the item it names has an
// icon in the data under some kind (base, unique, gem, card), or the image
// ships in public/, or it names a glyph on purpose.
const pub = path.join(__dirname, '../../public')
const withIcon = new Set(fs.readFileSync(path.join(pub, 'data/en/items.ndjson'), 'utf8')
  .split('\n').filter(Boolean).map(l => JSON.parse(l) as { refName: string, icon?: string })
  .filter(x => x.icon).map(x => x.refName))

function drawn (id: string, art: string): boolean {
  const i = SECTION_ICONS[id]
  if (i?.src) return fs.existsSync(path.join(pub, i.src))
  if (i?.fa) return true
  return withIcon.has(i?.item ?? art)
}

describe('Loot section icons', () => {
  it('every section row has art', () => {
    expect(ALL_CATEGORIES.filter(c => !drawn(c.id, c.art)).map(c => c.id)).toEqual([])
  })
  it('only names real sections', () => {
    const ids = new Set(ALL_CATEGORIES.map(c => c.id))
    expect(Object.keys(SECTION_ICONS).filter(id => !ids.has(id))).toEqual([])
  })
  it('the Levelling headings have art', () => {
    expect(Object.values(LEVELLING_ICONS).filter(n => !withIcon.has(n))).toEqual([])
  })
})
