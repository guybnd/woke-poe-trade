// Every unique the app knows should show its mods in the item tooltip:
// PoE 1 from tips/uniques.json (poe.ninja), PoE 2 from poe2/uniques.json
// (poe2wiki). A data rebuild that drops entries, or a new league's uniques
// never fetched, shows up here as uniques with only a name in the tooltip.
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { describe, it, expect } from 'vitest'
import { keepInGame } from '../../scripts/build-poe2-wiki-data.mjs'
import { mergeUniques } from '../../scripts/build-tip-data.mjs'

const DATA = join(__dirname, '../../public/data')
const uniqueNames = (file: string) => readFileSync(join(DATA, file), 'utf8').split('\n').filter(Boolean)
  .map(l => JSON.parse(l) as { name: string, namespace: string })
  .filter(i => i.namespace === 'UNIQUE' && i.name !== 'INCOMPLETE').map(i => i.name) // INCOMPLETE: the game's unnamed placeholders
  .filter((n, i, all) => all.indexOf(n) === i)
// A name with an entry but no mod lines still shows an empty tooltip: count it missing.
const missing = (names: string[], hasMods: (n: string) => boolean) => names.filter(n => !hasMods(n))

describe('unique tooltip coverage', () => {
  it('PoE 2: in-game uniques have wiki mods (the 0.5 amulets included)', () => {
    const wiki = JSON.parse(readFileSync(join(DATA, 'poe2/uniques.json'), 'utf8')).uniques as Record<string, { explicit?: string[] }>
    for (const n of ['Fellflight', 'Bonemeld', 'Dreadroar', "Hinekora's Will", 'Nighthowl', 'Reins of the Lord']) {
      expect(wiki[n]?.explicit?.length, n).toBeGreaterThan(0)
    }
    const names = uniqueNames('poe2/en/items.ndjson')
    const gaps = missing(names, n => !!(wiki[n]?.explicit?.length || (wiki[n] as { implicit?: string[] } | undefined)?.implicit?.length))
    // Left: uniques the wiki has no page for yet.
    expect(gaps.length, gaps.join(', ')).toBeLessThanOrEqual(5)
  })

  it('PoE 1: in-game uniques have poe.ninja mods', () => {
    const tips = JSON.parse(readFileSync(join(DATA, 'tips/uniques.json'), 'utf8')) as Record<string, { v: Array<{ i?: string[], e?: string[], m?: string[] }> }>
    expect(tips['Headhunter']?.v[0].e?.length).toBeGreaterThan(0)
    const gaps = missing(uniqueNames('en/items.ndjson'), n => !!tips[n]?.v.some(r => r.i?.length || r.e?.length || r.m?.length))
    // Left: 26 Covens idols and contracts poe.ninja doesn't list, and 61 old
    // entries poe.ninja gives no mod lines for (Atziri's Reign, Ambition...).
    expect(gaps.length, gaps.join(', ')).toBeLessThanOrEqual(87)
  })

  it('a wiki rebuild keeps an in-game unique the wiki renamed', () => {
    const built: Record<string, unknown> = { 'Horns of Brynden': { base: 'Rusted Greathelm' } }
    const previous = { 'Horns of Bynden': { base: 'Rusted Greathelm' }, 'Long Gone': { base: 'Leather Vest' } }
    const kept = keepInGame(built, previous, new Set(['Horns of Bynden', 'Horns of Brynden']))
    expect(kept).toEqual(['Horns of Bynden'])
    expect(Object.keys(built)).toEqual(['Horns of Brynden', 'Horns of Bynden'])
  })

  it('a PoE 1 top-up (--add-only) keeps every old entry and adds only uniques with mods', () => {
    const fresh: Record<string, any> = {
      Old: { b: 'Gold Ring', v: [{ e: ['narrowed range'] }] },
      New: { b: 'Minor Idol', v: [{ e: ['a mod'] }] },
      Empty: { b: 'Vaal Mask', v: [{}] }
    }
    const previous = { Old: { b: 'Gold Ring', v: [{ e: ['full range', 'second line'] }] }, Gone: { b: 'Leather Vest', v: [{ e: ['x'] }] } }
    mergeUniques(fresh, previous, new Set(['Old', 'New', 'Empty']), { addOnly: true })
    expect(fresh.Old.v[0].e).toEqual(['full range', 'second line'])
    expect(fresh.New).toBeTruthy()
    expect(fresh.Empty).toBeUndefined()
    const full: Record<string, any> = { Old: { b: 'Gold Ring', v: [{ e: ['new text'] }] } }
    mergeUniques(full, previous, new Set(['Old', 'Gone']))
    expect(full.Old.v[0].e).toEqual(['new text']) // a full rebuild takes poe.ninja's text
    expect(full.Gone).toBeTruthy() // but keeps an in-game unique poe.ninja doesn't list
  })
})
