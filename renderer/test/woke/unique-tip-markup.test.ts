// Every shipped unique's tooltip, both games: the game's words, never its markup.
import fs from 'fs'
import path from 'path'
import { describe, expect, it } from 'vitest'
import { buildTip, uniqueTip } from '@/web/woke/ui/tooltip/tip-content'
import type { TipModel, TipPack, TipUnique } from '@/web/woke/ui/tooltip/tip-content'

const read = (f: string) => JSON.parse(fs.readFileSync(path.join(__dirname, '../../public/data', f), 'utf8'))
const pack: TipPack = { 'uniques': read('tips/uniques.json'), 'unique-extras': read('tips/unique-extras.json'), 'bases': read('tips/bases.json') }
const text = (m: TipModel | null) => m?.sections.flatMap(s => s.map(l => l.map(p => p.text).join(''))) ?? []
const tip = (name: string) => text(buildTip(pack, { name, kind: 'unique' }))
// "[Key|word]", "<tag>{", "<<sign>>", a brace, or a bare "[Word]". "<Random Keystone>" is the data's own wording.
const MARKUP = /\[|\]|\||<\w+>\{|<<|>>|[{}]/
// Brackets the game itself writes, in flavour text.
const OWN = ['[RESTRICTED]', '[DNT]']
const marked = (lines: string[]) => lines.filter(l => MARKUP.test(OWN.reduce((t, w) => t.replace(w, ''), l)))

describe('unique tooltips show no markup', () => {
  it('PoE 1: every unique, in every variant', () => {
    const all = { ...pack['unique-extras'], ...pack.uniques } as Record<string, TipUnique>
    const bad = Object.entries(all).flatMap(([name, u]) => u.v.flatMap(v => marked(text(uniqueTip(name, { ...u, v: [v] }, pack.bases?.[u.b]))).map(l => `${name}: ${l}`)))
    expect(Object.keys(all).length).toBeGreaterThan(1500)
    expect(bad).toEqual([])
  })
  it('PoE 2: every unique', async () => {
    const { poe2UniqueTip } = await import('@/web/woke/ui/tooltip/poe2/tip')
    const all = read('poe2/uniques.json').uniques as Record<string, Parameters<typeof poe2UniqueTip>[1]>
    const bad = Object.entries(all).flatMap(([name, u]) => marked(text(poe2UniqueTip(name, u))).map(l => `${name}: ${l}`))
    expect(Object.keys(all).length).toBeGreaterThan(400)
    expect(bad).toEqual([])
  })
  it('the words themselves stay', () => {
    expect(tip('The Searing Touch')).toContain('Voracious Flame')
    expect(tip("Dread Captain's Cutlass").some(l => l.endsWith('Cannot gain Intangibility'))).toBe(true)
    expect(tip('Replica Bated Breath').some(l => l.includes('[RESTRICTED]'))).toBe(true)
    const hand = tip("Architect's Hand")
    expect(hand.at(-1)).toBe('This item can be transformed on the Altar of Sacrifice along with Vial of Dominance')
    // The blank line above it.
    expect(hand.at(-2)).toBe('')
  })
  it('a Harbinger map, whose flavour is only signs, has no flavour section', () => {
    expect(buildTip(pack, { name: 'The Beachhead', kind: 'unique' })?.sections).toEqual([])
  })
})
