// Every unique the app knows should show its mods in the item tooltip:
// PoE 1 from tips/uniques.json (poe.ninja), PoE 2 from poe2/uniques.json
// (poe2wiki). A data rebuild that drops entries, or a new league's uniques
// never fetched, shows up here as uniques with only a name in the tooltip.
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { describe, it, expect } from 'vitest'
import { uniqueTip } from '@/web/woke/ui/tooltip/tip-content'
import type { TipLine } from '@/web/woke/ui/tooltip/tip-content'
import { applyFixes, keepInGame } from '../../scripts/build-poe2-wiki-data.mjs'
import { mergeUniques } from '../../scripts/build-tip-data.mjs'
import { fillFromWiki, modLines } from '../../scripts/build-poe1-wiki-uniques.mjs'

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
    // Left: uniques the wiki has no page for yet, or no mods. A new
    // name here: rebuild with `npm run poe2-refresh -- --only wiki` first.
    expect(gaps.sort()).toEqual(["Aerisvane's Wings", 'Anoint in Blood', 'Infernoclasp', 'Kingsguard', 'The Dancing Mirage'])
  })

  it('PoE 1: in-game uniques have poe.ninja mods', () => {
    const tips = JSON.parse(readFileSync(join(DATA, 'tips/uniques.json'), 'utf8')) as Record<string, { v: Array<{ i?: string[], e?: string[], m?: string[] }> }>
    expect(tips['Headhunter']?.v[0].e?.length).toBeGreaterThan(0)
    const gaps = missing(uniqueNames('en/items.ndjson'), n => !!tips[n]?.v.some(r => r.i?.length || r.e?.length || r.m?.length))
    // Left: uniques with no mod lines anywhere (Vaal Aspects, contracts, Curios,
    // Harbinger pieces, Tabula Rasa): poe.ninja, then the wiki (build-poe1-wiki-uniques.mjs).
    expect(gaps.length, gaps.join(', ')).toBeLessThanOrEqual(32)
    for (const n of ['Split Personality', "Atziri's Reign", 'Cortex', 'The Wellhook', 'Arbitrary Tenets']) expect(tips[n]?.v[0].e?.length, n).toBeGreaterThan(0)
  })

  it('a wiki rebuild keeps an in-game unique the wiki renamed', () => {
    const built: Record<string, unknown> = { 'Horns of Brynden': { base: 'Rusted Greathelm' } }
    const previous = { 'Horns of Bynden': { base: 'Rusted Greathelm' }, 'Long Gone': { base: 'Leather Vest' } }
    const kept = keepInGame(built, previous, new Set(['Horns of Bynden', 'Horns of Brynden']))
    expect(kept).toEqual(['Horns of Bynden'])
    expect(Object.keys(built)).toEqual(['Horns of Brynden', 'Horns of Bynden'])
  })

  it('a wiki rebuild keeps the corrected stats while the wiki has the old ones', () => {
    const fixes = JSON.parse(readFileSync(join(__dirname, '../../scripts/data/poe2-unique-fixes.json'), 'utf8')).uniques as Record<string, { was: object, now: object }>
    const shipped = JSON.parse(readFileSync(join(DATA, 'poe2/uniques.json'), 'utf8')).uniques as Record<string, object>
    const name = 'Rathpith Globe'
    const built: Record<string, any> = { [name]: { ...shipped[name], ...fixes[name].was }, 'Sable Edge': { base: 'Covetous Blade', explicit: ['new on the wiki'] } }
    expect(applyFixes(built, { [name]: fixes[name], 'Sable Edge': fixes['Sable Edge'] })).toEqual(['Sable Edge'])
    expect(built[name]).toEqual(shipped[name])
    expect(built[name].explicit).toContain('Non-Channelling Skills deal 7% increased Spell Damage per 100 maximum Life')
    expect(built['Sable Edge'].explicit).toEqual(['new on the wiki'])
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

  it('the PoE 1 wiki fill takes only name-only uniques, in the game\'s own lines', () => {
    expect(modLines("This [[Jewel]]&#039;s Socket has 25% increased effect between&lt;br&gt;it and your Class&#039; starting location&lt;br&gt;Has 6 Linked Sockets (Hidden)&lt;br&gt;&#60;Random Keystone&#62;"))
      .toEqual(["This Jewel's Socket has 25% increased effect between it and your Class' starting location", '<Random Keystone>'])
    const tips: Record<string, any> = {
      Priced: { b: 'Gold Ring', v: [{ e: ['from poe.ninja'] }] },
      Bare: { b: 'Crimson Jewel', f: 'old flavour', v: [{}] }
    }
    const row = (name: string, explicit: string) => ({ 'name': name, 'base item': 'Minor Idol', 'required level': '1', 'explicit stat text': explicit, 'flavour text': 'wiki flavour', 'is in game': '1' })
    const filled = fillFromWiki(tips, [row('Priced', 'wiki text'), row('Bare', 'a mod'), row('New', 'another mod'), row('Unknown', 'x'), row('Aspect', '')], new Set(['Priced', 'Bare', 'New', 'Aspect']))
    expect(filled).toEqual(['Bare', 'New'])
    expect(tips.Priced.v[0].e).toEqual(['from poe.ninja'])
    expect(tips.Bare).toEqual({ b: 'Crimson Jewel', f: 'old flavour', v: [{ e: ['a mod'] }] })
    // Hidden-only rows keep what they take away from the base.
    const robe: Record<string, any> = { Tabula: { b: 'Simple Robe', v: [{}] } }
    fillFromWiki(robe, [{ 'name': 'Tabula', 'base item': 'Simple Robe', 'explicit stat text': 'Has no Attribute Requirements or Energy Shield (Hidden)&lt;br&gt;Has 6 Linked White Sockets (Hidden)', 'is in game': '1' }], new Set(['Tabula']))
    expect(robe.Tabula).toEqual({ b: 'Simple Robe', h: ['Has no Attribute Requirements or Energy Shield', 'Has 6 Linked White Sockets'], v: [{}] })
    expect(tips.New).toEqual({ b: 'Minor Idol', f: 'wiki flavour', v: [{ e: ['another mod'] }] })
    expect(tips.Unknown).toBeUndefined()
    expect(tips.Aspect).toBeUndefined()
  })

  it('the PoE 1 wiki fill skips removed items, keeps a level and implicit-only rows, and reads the random-mod table', () => {
    const tips: Record<string, any> = {}
    const rows = [
      { 'name': 'Removed', 'base item': 'Gold Ring', 'explicit stat text': 'old mod', 'is in game': '0' },
      { 'name': 'Levelled', 'base item': 'Ruby Amulet', 'required level': '28', 'implicit stat text': '+(20-30)% to [[Fire Resistance]]', 'is in game': '1' },
      { 'name': 'Table', 'base item': 'Simple Robe', 'explicit stat text': '+2 to Level of Socketed Gems&lt;br&gt;&lt;table class=&quot;random-modifier-stats&quot;&gt;&lt;tr&gt;&lt;th&gt;&amp;#60;Random Keystone&amp;#62;&lt;/th&gt;&lt;/tr&gt;&lt;tr&gt;&lt;td&gt;Iron Reflexes&lt;/td&gt;&lt;/tr&gt;&lt;/table&gt;', 'is in game': '1' }
    ]
    expect(fillFromWiki(tips, rows, new Set(['Removed', 'Levelled', 'Table']))).toEqual(['Levelled', 'Table'])
    expect(tips.Levelled).toEqual({ b: 'Ruby Amulet', v: [{ l: 28, i: ['+(20-30)% to Fire Resistance'] }] })
    expect(tips.Table.v[0].e).toEqual(['+2 to Level of Socketed Gems', '<Random Keystone>'])
  })

  it('Skin of the Lords and Tabula Rasa show no Energy Shield or requirements from their base (PoE 1)', () => {
    const tips = JSON.parse(readFileSync(join(DATA, 'tips/uniques.json'), 'utf8'))
    const bases = JSON.parse(readFileSync(join(DATA, 'tips/bases.json'), 'utf8'))
    const text = (lines: TipLine[][]) => lines.flat().map(l => l.map(p => p.text).join(''))
    for (const name of ['Skin of the Lords', 'Tabula Rasa']) {
      const lines = text(uniqueTip(name, tips[name], bases['Simple Robe']).sections)
      expect(lines.some(l => /Energy Shield: /.test(l)), name).toBe(false)
      expect(lines.some(l => l.startsWith('Requires')), name).toBe(false)
      expect(lines.some(l => /6 Linked/.test(l)), name).toBe(true)
    }
    expect(text(uniqueTip('Skin of the Lords', tips['Skin of the Lords'], bases['Simple Robe']).sections)).toContain('+2 to Level of Socketed Gems')
    // Another Simple Robe unique still gets the base's stats.
    const plainRobe = text(uniqueTip('x', { b: 'Simple Robe', v: [{ e: ['+10 to maximum Life'] }] }, bases['Simple Robe']).sections)
    expect(plainRobe.some(l => /Energy Shield: /.test(l))).toBe(true)
    expect(plainRobe.some(l => l.startsWith('Requires'))).toBe(true)
  })
})
