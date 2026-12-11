import fs from 'fs'
import path from 'path'
import { describe, expect, it, vi } from 'vitest'

// Every Loot section row shows art (WOKEPOET-771). The item data is the real
// one, looked up the way the app does (by kind and English name), so a card,
// gem or unique looked up as a base shows up here as missing art.
const pub = path.join(__dirname, '../../public')
const rows = fs.readFileSync(path.join(pub, 'data/en/items.ndjson'), 'utf8')
  .split('\n').filter(Boolean).map(l => JSON.parse(l) as { refName: string, namespace: string, icon?: string })
const byRef = new Map<string, typeof rows>()
for (const r of rows) { const k = `${r.namespace}:${r.refName}`; byRef.set(k, [...(byRef.get(k) ?? []), r]) }
vi.mock('@/assets/data', () => ({ ITEM_BY_REF: (ns: string, name: string) => byRef.get(`${ns}:${name}`), isPoe2Data: () => false }))
/* eslint-disable import/first */
import { ALL_CATEGORIES } from '@/web/woke/loot-filter/currency-weights'
import { LEVELLING_ICONS, SECTION_ICONS, sectionIcon } from '@/web/woke/loot-filter/section-icons'
import { artByName } from '@/web/woke/ui/game-icons'
/* eslint-enable import/first */

const src = (f: string) => fs.readFileSync(path.join(__dirname, '../../src/web/woke/loot-filter', f), 'utf8')

describe('Loot section icons', () => {
  it('every section row has art', () => {
    const missing = ALL_CATEGORIES.filter(c => {
      const i = sectionIcon(c)
      if (i.src) return i.src.startsWith('/') && !i.src.startsWith('//') ? !fs.existsSync(path.join(pub, i.src)) : false
      return !SECTION_ICONS[c.id]?.fa
    })
    expect(missing.map(c => c.id)).toEqual([])
  })
  it('the section header draws sectionIcon', () => {
    expect(src('CurrencyTab.vue')).toMatch(/<WIcon :src="sectionIcon\(g\.cat\)\.src/)
  })
  it('only names real sections', () => {
    const ids = new Set(ALL_CATEGORIES.map(c => c.id))
    expect(Object.keys(SECTION_ICONS).filter(id => !ids.has(id))).toEqual([])
  })
  it('the Levelling headings have art', () => {
    expect(Object.values(LEVELLING_ICONS).filter(n => !artByName(n))).toEqual([])
  })
  it('the page rail art resolves', () => {
    const rail = [...src('LootTab.vue').matchAll(/art: '([^']+)', ns: '(\w+)'/g)]
    expect(rail.length).toBeGreaterThan(5)
    expect(rail.filter(([, name, ns]) => !byRef.get(`${ns}:${name}`)?.[0]?.icon).map(m => m[1])).toEqual([])
    expect(fs.existsSync(path.join(pub, 'images/gold.png'))).toBe(true)
  })
})
