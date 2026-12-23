/* eslint-disable @typescript-eslint/no-explicit-any -- a stand-in page and the component's own setup state */
// Two kept tooltips compared: opening a number's breakdown in one lights
// nothing, as the line itself didn't change.
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { mountSetup, settle, stubPage } from '../helpers/mount-setup'

// The few selectors a compare uses.
class El {
  parent: El | null = null
  attrs: Record<string, string> = {}
  kids: Array<El | string>
  constructor (public tag: string, attrs: Record<string, string>, ...kids: Array<El | string>) {
    this.attrs = { ...attrs }
    this.kids = kids
    for (const k of kids) if (k instanceof El) k.parent = this
  }

  get textContent (): string { return this.kids.map(k => k instanceof El ? k.textContent : k).join('') }
  private is (one: string): boolean {
    const attr = /^\[([\w-]+)(?:="(.*)")?\]$/.exec(one)
    if (attr) return attr[1] in this.attrs && (attr[2] == null || this.attrs[attr[1]] === attr[2])
    if (one === 'section div') return this.tag === 'div' && !!this.parent?.closest('section')
    if (one === 'section > span') return this.tag === 'span' && this.parent?.tag === 'section'
    if (!/^\w+$/.test(one)) throw new Error(`selector not known here: ${one}`)
    return this.tag === one
  }

  matches (sel: string) { return sel.split(',').some(s => this.is(s.trim())) }
  closest (sel: string): El | null { return this.matches(sel) ? this : this.parent?.closest(sel) ?? null }
  querySelectorAll (sel: string): El[] { return this.kids.flatMap(k => k instanceof El ? [...k.matches(sel) ? [k] : [], ...k.querySelectorAll(sel)] : []) }
  querySelector (sel: string) { return this.querySelectorAll(sel)[0] ?? null }
  setAttribute (k: string, v: string) { this.attrs[k] = v }
  removeAttribute (k: string) { Reflect.deleteProperty(this.attrs, k) }
}
const el = (tag: string, attrs: Record<string, string>, ...kids: Array<El | string>) => new El(tag, attrs, ...kids)
const tooltip = (armour: string, life: string, open: boolean) => el('div', {},
  el('section', {}, el('div', {}, el('span', {}, 'Armour: '), el('span', {}, armour), ...open ? [el('div', { 'data-tip-breakdown': '' }, el('div', {}, 'Base182'), el('div', {}, `Total${armour}`))] : [])),
  el('section', {}, el('div', {}, life)))
const lit = (t: El) => t.querySelectorAll('[data-tip-diff]').map(d => d.textContent)

afterAll(() => { vi.unstubAllGlobals() })
describe.each(['poe1', 'poe2'] as const)('%s: a compared pair', (game) => {
  let GameTooltip: any
  beforeAll(async () => {
    stubPage()
    Data.useGameData(game)
    await Data.init('en')
    const C = await import('@/web/Config')
    await import('@/web/background/Prices')
    C.updateConfig(C.defaultConfig())
    GameTooltip = (await import('@/web/woke/ui/tooltip/GameTooltip.vue')).default
  }, 60_000)

  /** The tooltip `mine` marks its lines against `other`. */
  async function mark (mine: El, other: El) {
    const entry = { content: { kind: 'item', item: { name: 'A', base: 'B', rarity: 'RARE', implicits: [], mods: [] } }, anchor: { left: 0, top: 0, right: 0, bottom: 0 }, zoom: 1 }
    vi.stubGlobal('document', { querySelector: () => other, addEventListener: () => {}, removeEventListener: () => {} })
    const { state, unmount } = mountSetup(GameTooltip, { parked: { id: 1, pair: 2, entry, at: { left: 0, top: 0 }, fit: 1 } })
    await settle()
    state.el = mine
    state.markDiff()
    unmount()
    return lit(mine)
  }

  it('a breakdown open on either side lights no line the two share', async () => {
    const [open, shut] = [() => tooltip('832', '+80 to maximum Life', true), () => tooltip('832', '+80 to maximum Life', false)]
    expect(await mark(shut(), open())).toEqual([])
    expect(await mark(open(), shut())).toEqual([])
  })
  it('lines that differ still light, the one broken down too', async () => {
    expect(await mark(tooltip('832', '+80 to maximum Life', false), tooltip('700', '+91 to maximum Life', true))).toEqual(['Armour: 832', '+80 to maximum Life'])
    expect(await mark(tooltip('832', '+80 to maximum Life', true), tooltip('700', '+80 to maximum Life', false))).toEqual(['Armour: 832Base182Total832'])
  })
})
