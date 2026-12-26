// scripts/refresh-english-data.mjs: what a refresh writes over the shipped files.
import { describe, expect, it } from 'vitest'
import fs, { readFileSync } from 'node:fs'
import os from 'node:os'
import { join } from 'node:path'
import * as script from '../../../scripts/refresh-english-data.mjs'
import { buildStats } from '../../scripts/poe2-stat-build.mjs'
import { finishSources, rebuiltItems } from '../../scripts/refresh-poe2-data.mjs'
import { readSnapshot, shortGroups } from '../../../scripts/poe2-trade-sync.mjs'

const { settle, moreThanDate, bodyOf, newClashes, filesIn, differ, putFolder } = script as any
const nd = (...rows: any[]) => rows.map(r => JSON.stringify(r)).join('\n') + '\n'
const item = (name: string, more: any = {}) => ({ name, refName: name, namespace: 'ITEM', ...more })

describe('a folder of pictures', () => {
  it('a list checked out with Windows line endings is no change', () => {
    const list = (text: string) => new Map([['art/files.json', Buffer.from(text)]])
    expect(differ(list('["a"]\r\n'), list('["a"]\n'))).toEqual([])
    expect(differ(list('["a"]\r\n'), list('["b"]\n'))).toEqual(['art/files.json'])
  })
  it('names what a run added, took or changed, and a failed run puts it all back', () => {
    const root = fs.mkdtempSync(join(os.tmpdir(), 'woke-pictures-'))
    try {
      fs.mkdirSync(join(root, 'art/a'), { recursive: true })
      for (const n of ['kept', 'gone', 'other']) fs.writeFileSync(join(root, `art/a/${n}.png`), n)
      const had = filesIn('art', root)
      expect(differ(had, filesIn('art', root))).toEqual([])
      fs.rmSync(join(root, 'art/a/gone.png'))
      fs.writeFileSync(join(root, 'art/a/other.png'), 'new look')
      fs.mkdirSync(join(root, 'art/b'))
      fs.writeFileSync(join(root, 'art/b/new.png'), 'new')
      expect(differ(had, filesIn('art', root))).toEqual(['art/a/gone.png', 'art/a/other.png', 'art/b/new.png'])
      putFolder('art', had, root)
      expect(differ(had, filesIn('art', root))).toEqual([])
    } finally { fs.rmSync(root, { recursive: true, force: true }) }
  })
})

describe('settle', () => {
  const a = item('Iron Ring', { tags: ['ring', 'low'] })
  const b = item('Gold Ring')
  const c = item('Ruby Ring')

  it('leaves the file alone when lines or lists only moved', () => {
    const old = nd(a, b, c)
    const res = settle(old, nd(c, { ...a, tags: ['low', 'ring'] }, b))
    expect(res).toEqual({ text: old, added: [], dropped: [], changed: [] })
  })
  it('puts a changed line in its old place and a new one after its neighbour', () => {
    const res = settle(nd(a, b, c), nd(c, item('Topaz Ring'), { ...b, icon: 'x' }, a))
    expect(res.text).toBe(nd(a, { ...b, icon: 'x' }, c, item('Topaz Ring')))
    expect(res).toMatchObject({ added: ['ITEM:Topaz Ring'], changed: ['ITEM:Gold Ring'], dropped: [] })
  })
  it('names a dropped line, and keeps a new first line first', () => {
    const res = settle(nd(a, b), nd(item('Agate Ring'), b))
    expect(res).toEqual({ text: nd(item('Agate Ring'), b), added: ['ITEM:Agate Ring'], dropped: ['ITEM:Iron Ring'], changed: [] })
  })
  it('tells lines with one name apart: uniques by base, repeats by content', () => {
    const boots = (h: number) => item('Two-Toned Boots', { h })
    const heart = (base: string, more = {}) => ({ name: 'Heart', refName: 'Heart', namespace: 'UNIQUE', unique: { base }, ...more })
    const old = nd(boots(1), boots(2), heart('Vest'), heart('Plate'))
    const res = settle(old, nd(heart('Plate', { icon: 'x' }), heart('Vest'), boots(3), boots(2)))
    expect(res.text).toBe(nd(boots(3), boots(2), heart('Vest'), heart('Plate', { icon: 'x' })))
    expect(res).toMatchObject({ added: [], dropped: [], changed: ['UNIQUE:Heart (Plate)', 'ITEM:Two-Toned Boots'] })
  })
  it('puts a second line for a name beside its first, wherever the rebuilt file has it', () => {
    const heart = (base: string) => ({ name: 'Heart', refName: 'Heart', namespace: 'UNIQUE', unique: { base } })
    expect(settle(nd(heart('Vest'), a, b), nd(a, b, heart('Vest'), heart('Plate'))).text).toBe(nd(heart('Vest'), heart('Plate'), a, b))
    expect(settle(nd(heart('Vest'), a, b), nd(heart('Vest'), a, b, heart('Plate'))).text).toBe(nd(heart('Vest'), heart('Plate'), a, b))
  })
  it('ignores shuffled trade ids, not a new first wording', () => {
    const stat = (ids: string[], words: string[]) => ({ ref: 'Life', better: 1, matchers: words.map(string => ({ string })), trade: { ids: { explicit: ids } } })
    const old = nd(stat(['e.1', 'e.2'], ['# Life', '# to Life']))
    expect(settle(old, nd(stat(['e.2', 'e.1'], ['# Life', '# to Life']))).changed).toEqual([])
    expect(settle(old, nd(stat(['e.1', 'e.2'], ['# to Life', '# Life']))).changed).toEqual(['Life'])
  })
  it.each(['en', 'poe2/en'])('gives every shipped %s line back after a shuffle', (dir) => {
    for (const name of ['items', 'stats']) {
      const old = readFileSync(join(__dirname, '../../public/data', dir, `${name}.ndjson`), 'utf8').replace(/\r\n/g, '\n')
      const lines = old.trimEnd().split('\n')
      const res = settle(old, [...lines.slice(500), ...lines.slice(0, 500)].join('\n') + '\n')
      expect(res.text === old).toBe(true)
      expect([res.added, res.dropped, res.changed]).toEqual([[], [], []])
    }
  })
})

it('a new date alone is no change', () => {
  expect(moreThanDate('made 2026-12-20, 5 rows', 'made 2026-12-23, 5 rows\r\n'.trimEnd())).toBe(false)
  expect(moreThanDate('made 2026-12-20, 5 rows', 'made 2026-12-23, 6 rows')).toBe(true)
  const groups = (made: string, ...g: Array<[string, string[]]>) => JSON.stringify({ made, groups: g.map(([id, names]) => ({ id, names })) })
  expect(moreThanDate(groups('2026-12-20', ['A', ['x', 'y']], ['B', ['z']]), groups('2026-12-23', ['B', ['z']], ['A', ['y', 'x']]))).toBe(false)
  expect(moreThanDate(groups('2026-12-20', ['A', ['x', 'y']]), groups('2026-12-20', ['A', ['x']]))).toBe(true)
  expect(moreThanDate('[\n["a",1],\n["b",2]\n]\n', '[\n["b",2],\n["a",1]\n]\n')).toBe(false)
  // Lines, not one JSON document.
  expect(moreThanDate('{"a":1}\n{"b":1}\n', '{"a":1}\n{"b":2}\n')).toBe(true)
})

it('the pull request names what changed, and the game that failed', () => {
  const body = bodyOf([{ game: 'poe1', changed: true, moved: [], reports: [{ rel: 'a/items.ndjson', added: ['ITEM:Topaz Ring'], dropped: ['ITEM:`Odd`'], changed: [] }] }], [{ game: 'poe2', why: 'no reply' }], 120)
  expect(body).toContain('data version 120')
  expect(body).toContain('items.ndjson, new: 1')
  expect(body).toContain("- `ITEM:'Odd'`")
  expect(body).toContain('**PoE 2 was not refreshed:** no reply')
  expect(body).not.toContain('changed: 0')
  const more = bodyOf([{ game: 'poe1', changed: true, moved: [], skipped: ['Odd Boots: two bases share the name'], reports: [{ rel: 'a/stats.ndjson', added: [], dropped: [], changed: ['Life'], clashes: ['trade id on two stats: e.1'] }] }], [], 121, ['poe2'])
  expect(more).toContain('stats.ndjson, new clashes to look at: 1')
  expect(more).toContain('PoE 1, not placed: needs a line by hand: 1')
  expect(more).toContain("**PoE 2's changes here are from an earlier run**")
})

it('names only the clashes a refresh brings', () => {
  const stat = (ref: string, string: string, id: string) => ({ ref, matchers: [{ string }], trade: { ids: { explicit: [id] } } })
  const old = nd(stat('A', '# Life', 'e.1'), stat('B', '# Life', 'e.2'))
  expect(newClashes(old, old)).toEqual([])
  expect(newClashes(old, nd(stat('A', '# Life', 'e.1'), stat('B', '# Life', 'e.2'), stat('C', '# Mana', 'e.2'), { ref: 'D', matchers: [] })))
    .toEqual(['trade id on two stats: e.2', 'no wording: D'])
  // A group's stats share a wording on purpose.
  expect(newClashes(old, nd({ resolve: {}, stats: [stat('E', '# Ward', 'e.3'), stat('F', '# Ward', 'e.4')] }))).toEqual([])
})

it('a trade list that lost a group, or a tenth of one, is not trusted', () => {
  const rows = (n: number, id: string) => Array.from({ length: n }, (_, i) => [`${id}.stat_${i}`, 'x'])
  const saved = { stats: [...rows(100, 'explicit'), ...rows(20, 'fractured')], items: rows(20, 'gem').map(r => ['gem', null, r[0], null]), static: [['Currency', 'a', 'A']] }
  expect(shortGroups(saved, saved)).toEqual([])
  expect(shortGroups({ ...saved, stats: rows(91, 'explicit') }, saved)).toEqual(['stats "fractured": 0, 20 before'])
  expect(shortGroups({ ...saved, items: saved.items.slice(3), static: [] }, saved)).toEqual(['items "gem": 17, 20 before'])
})

it('an item new on the trade site\'s live list is not marked gone', () => {
  const ring = { name: 'Brand New Ring', refName: 'Brand New Ring', namespace: 'ITEM', icon: '', tags: [], w: 1, h: 1 }
  const gem = { name: 'Brand New Gem', refName: 'Brand New Gem', namespace: 'GEM', icon: '', tags: [], w: 1, h: 1 }
  const saved = readSnapshot() as { items: any[], static: any[] }
  const live = { items: [...saved.items, ['accessory', null, ring.name, null], ['gem', null, gem.name, null]], static: saved.static }
  const line = (src: any, name: string) => (rebuiltItems([ring, gem] as any, [], src) as any[]).find(i => i.name === name)
  expect(line(finishSources(live), ring.name).gone).toBeUndefined()
  expect(line(finishSources(live), gem.name).gone).toBeUndefined()
  expect(line(finishSources(), ring.name).gone).toBe(true)
})

it('a jewel radius line keeps which way is better, though the game files don\'t describe it', () => {
  const text = 'Notable Passive Skills in Radius also grant Hits have #% increased Critical Hit Chance against you'
  const [line] = (buildStats as any)([['explicit.stat_2135541924', text]], [], { factions: [], grantedSkills: [] })
  expect(line).toMatchObject({ ref: text, better: -1 })
})
