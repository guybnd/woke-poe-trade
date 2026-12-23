// scripts/refresh-english-data.mjs: what a refresh writes over the shipped files.
import { describe, expect, it } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import * as script from '../../../scripts/refresh-english-data.mjs'
import { buildStats } from '../../scripts/poe2-stat-build.mjs'

const { settle, moreThanDate, bodyOf } = script as any
const nd = (...rows: any[]) => rows.map(r => JSON.stringify(r)).join('\n') + '\n'
const item = (name: string, more: any = {}) => ({ name, refName: name, namespace: 'ITEM', ...more })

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
})

it('the pull request names what changed, and the game that failed', () => {
  const body = bodyOf([{ game: 'poe1', changed: true, moved: [], reports: [{ rel: 'a/items.ndjson', added: ['ITEM:Topaz Ring'], dropped: ['ITEM:`Odd`'], changed: [] }] }], [{ game: 'poe2', why: 'no reply' }], 120)
  expect(body).toContain('data version 120')
  expect(body).toContain('items.ndjson, new: 1')
  expect(body).toContain("- `ITEM:'Odd'`")
  expect(body).toContain('**PoE 2 was not refreshed:** no reply')
  expect(body).not.toContain('changed: 0')
})

it('a jewel radius line keeps which way is better, though the game files don\'t describe it', () => {
  const text = 'Notable Passive Skills in Radius also grant Hits have #% increased Critical Hit Chance against you'
  const [line] = (buildStats as any)([['explicit.stat_2135541924', text]], [], { factions: [], grantedSkills: [] })
  expect(line).toMatchObject({ ref: text, better: -1 })
})
