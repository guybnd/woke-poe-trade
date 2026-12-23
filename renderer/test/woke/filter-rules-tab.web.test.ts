// The Rules tab of the filter editor (a filter file that isn't ours): what its
// buttons and fields write, on the reference filters of both games.
import { mountMini } from '../helpers/mini-dom'
import type { MiniNode } from '../helpers/mini-dom'
import fs from 'fs'
import zlib from 'zlib'
import path from 'path'
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'
import { nextTick, reactive, ref, shallowReactive, shallowRef } from 'vue'
import { fakeHost } from '../helpers/filter-host'
import type { FakeHost } from '../helpers/filter-host'
import { FIXTURES, loadGameData } from '../helpers/game-data'
import { neverSink } from '../helpers/neversink'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import { useLootFilter } from '@/web/woke/loot-filter/store'
import { initLootFilterWidget, normalizeLootFilterWidget } from '@/web/woke/loot-filter/widget'
import type { LootFilterWidget } from '@/web/woke/loot-filter/widget'
import FilterEditor from '@/web/woke/loot-filter/FilterEditor.vue'

const sent = vi.hoisted(() => ({
  host: null as FakeHost | null,
  toasts: [] as Array<{ text: string, undo?: () => void }>,
  menu: [] as Array<{ label?: string, action?: () => void }>,
  keys: {} as Record<'undo' | 'back' | 'forward', () => void>
}))
vi.mock('@/web/woke/shared/host', async orig => ({ ...await orig<object>(), hostRequest: (name: string, args: Record<string, unknown>) => sent.host!.request(name, args) }))
vi.mock('@/web/woke/shared/game-log', () => ({ onGameLog: () => () => {} }))
vi.mock('@/web/woke/loot-filter/build-input', () => ({ useBuildRuleInput: () => ref(null) }))
// Not on this screen, and it loads the whole price check.
vi.mock('@/web/price-check/PriceCheckWindow.vue', () => ({ default: {} }))
vi.mock('@/web/woke/loot-filter/prices', () => ({
  useFilterPrices: () => ({ lookup: shallowRef(null), lootLookup: shallowRef(null), safety: shallowRef(null), breakdown: shallowRef(null), items: shallowRef([]), league: shallowRef(null), currentLeague: shallowRef('Test'), updatedAt: shallowRef(null), wantPrices () {} })
}))
// The window's own keys (mouse back, Ctrl + Z), to press by hand.
vi.mock('@/web/woke/ui/window-keys', () => ({ useWindowKeys: (_el: unknown, keys: typeof sent.keys) => { sent.keys = keys; return { help: [] } } }))
vi.mock('@/web/woke/ui/layer', async orig => ({
  ...await orig<object>(),
  toast: (text: string, opts: { undo?: () => void } = {}) => { sent.toasts.push({ text, undo: opts.undo }) },
  openMenu: (_e: unknown, entries: typeof sent.menu) => { sent.menu = entries }
}))

beforeAll(loadGameData)
beforeEach(() => {
  vi.spyOn(console, 'warn').mockImplementation(() => {})
  sent.host = fakeHost()
  sent.toasts = []
  sent.menu = []
})
let stop = () => {}
afterEach(() => { stop(); lootGame.value = 'poe1' })

const POE2 = () => zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters/neversink2-1.0/1-REGULAR.filter.gz'))).toString('utf8')

async function opened (text: string, type: string, tier: string, openTab: { tab: 'changes' } | null = null) {
  sent.host!.files.set('A.filter', text)
  const w = { wmId: 1, wmType: 'woke-loot-filter', wmTitle: '', wmWants: 'show', wmZorder: null, wmFlags: [] } as unknown as LootFilterWidget
  initLootFilterWidget(w)
  const config = reactive(Object.assign(w, { ownBase: false, sourceName: 'A.filter', sourceOnline: false })) as LootFilterWidget
  normalizeLootFilterWidget(config)
  const store = useLootFilter(() => config)
  await store.load()
  expect(store.error.value).toBeNull()
  const props = shallowReactive({ store, config, focus: openTab ? null : { type, tier }, openTab })
  const { root, app, warnings } = mountMini(FilterEditor, props)
  stop = () => { app.unmount(); stop = () => {} }
  const rows = () => root.querySelectorAll('[data-tiers]')
  const row = (t: string) => root.querySelector(`[data-tiers~="${t}"]`)!
  const button = (label: string) => root.byText('button', label)
  const jump = async (type: string, tier: string) => { props.focus = { type, tier }; await settle() }
  // The tab may be a chunk of its own, slow to build the first time.
  if (!openTab) await vi.waitFor(() => { expect(root.byClass('side')).toHaveLength(1) }, 15_000)
  await settle()
  return { root, config, store, props, warnings, rows, row, button, jump }
}
const settle = async () => { await nextTick(); await nextTick() }
const click = async (n: MiniNode, over = {}) => { n.fire('click', over); await settle() }
const setTo = async (n: MiniNode, value: string) => { n.value = value; n.fire('change'); await settle() }
const picked = (n: MiniNode) => n.classes.includes('active')
const edits = (c: LootFilterWidget) => c.edits.map(({ id: _id, ...e }) => e)
const pickMenu = async (label: string) => { sent.menu.find(m => m.label === label)!.action!(); await settle() }
const dataTransfer = () => {
  const data = new Map<string, string>()
  return { effectAllowed: '', dropEffect: '', get types () { return [...data.keys()] }, setData: (k: string, v: string) => { data.set(k, v) }, getData: (k: string) => data.get(k) ?? '' }
}

const GAMES = [
  { game: 'poe1' as const, text: () => neverSink('1-REGULAR'), top: 't1exalted', next: 't2divine', item: 'Divine Orb' },
  { game: 'poe2' as const, text: POE2, top: 's', next: 'a', item: 'Divine Orb' }
]

describe.each(GAMES)('Rules tab, $game', ({ game, text, top, next, item }) => {
  beforeEach(() => { lootGame.value = game })

  it('a jump lands on the rule, picked and scrolled to', async () => {
    const m = await opened(text(), 'currency', next)
    expect(picked(m.row(next))).toBe(true)
    expect(m.row(next).scrolled).toBe(1)
    expect(m.row(top).scrolled).toBe(0)
    await m.jump('currency', top)
    expect(picked(m.row(top))).toBe(true)
    expect(m.row(top).scrolled).toBe(1)
    expect(m.warnings).toEqual([])
  })

  it('a jump from another tab lands on the rule too, before the tab was ever open', async () => {
    const m = await opened(text(), 'currency', next, { tab: 'changes' })
    expect(m.rows()).toHaveLength(0)
    await m.jump('currency', next)
    await vi.waitFor(() => { expect(m.row(next)).not.toBeNull() }, 15_000)
    await settle()
    expect(picked(m.row(next))).toBe(true)
    expect(m.row(next).scrolled).toBe(1)
  })

  it('mouse back undoes the newer of a jump and a folder step', async () => {
    const m = await opened(text(), 'currency', top)
    await click(m.root.byText('button', 'All'))
    sent.keys.back()
    await settle()
    // The folder step went back; the pick stayed.
    expect(m.root.byText('button', 'Currency')).toBeDefined()
    expect(picked(m.row(top))).toBe(true)
  })

  it('hides and shows a tier from its row, and undo puts it back', async () => {
    const m = await opened(text(), 'currency', top)
    const chip = () => m.row(next).all(n => n.classes.includes('shownBtn'))[0]
    expect(chip().textContent).toBe('Shown')
    await click(chip())
    expect(edits(m.config)).toEqual([{ kind: 'visibility', type: 'currency', tier: next, visibility: 'Hide' }])
    expect(chip().textContent).toBe('Hidden')
    sent.keys.undo()
    await settle()
    expect(m.config.edits).toEqual([])
    expect(chip().textContent).toBe('Shown')
  })

  it('a tier menu hides it and Reset tier takes the change back', async () => {
    const m = await opened(text(), 'currency', top)
    m.row(top).fire('contextmenu')
    await pickMenu('Hide this tier')
    expect(edits(m.config)).toEqual([{ kind: 'visibility', type: 'currency', tier: top, visibility: 'Hide' }])
    await click(m.button('Reset tier'))
    expect(m.config.edits).toEqual([])
    expect(sent.toasts.at(-1)!.text).toMatch(/is back to NeverSink's$/)
    sent.toasts.at(-1)!.undo!()
    expect(m.config.edits).toHaveLength(1)
  })

  it('moves an item by dropping it on a tier, and follows it there', async () => {
    const m = await opened(text(), 'currency', top)
    const chip = m.root.all(n => n.props.draggable != null && n.textContent.trim() === item)[0]
    const dt = dataTransfer()
    chip.fire('dragstart', { dataTransfer: dt })
    await settle()
    m.row(next).fire('dragover', { dataTransfer: dt })
    await settle()
    expect(m.row(next).classes).toContain('dropOk')
    m.row(next).fire('drop', { dataTransfer: dt })
    await settle()
    expect(edits(m.config)).toEqual([{ kind: 'move', type: 'currency', base: item, from: top, to: next }])
    expect(picked(m.row(next))).toBe(true)
    // From there its menu puts it back where it was.
    m.root.all(n => n.props.draggable != null && n.textContent.trim() === item)[0].fire('contextmenu')
    await pickMenu('Back to where it was')
    expect(m.config.edits).toEqual([])
    expect(sent.toasts.at(-1)!.text).toBe(`${item} is back where it was`)
  })

  it('picked items hide together, with one undo', async () => {
    const m = await opened(text(), 'currency', top)
    const chips = () => m.root.all(n => String(n.props.title).startsWith('Click to pick it'))
    const names = chips().slice(0, 3).map(n => n.textContent.trim())
    await click(chips()[0])
    await click(chips()[2], { shiftKey: true })
    expect(m.root.byClass('bulkBar')[0].textContent).toContain('3 picked')
    await click(m.root.querySelector('[title="Hide these"]')!)
    expect(edits(m.config).map(e => [e.kind, (e as any).base, (e as any).visibility, (e as any).tier])).toEqual(names.map(b => ['item', b, 'Hide', top]))
    expect(sent.toasts.at(-1)!.text).toBe('Hid 3 items')
    sent.toasts.at(-1)!.undo!()
    await settle()
    expect(m.config.edits).toEqual([])
    // Take off, from the same bar.
    await click(chips()[0])
    await click(m.root.querySelector('[title="Take these off this tier"]')!)
    expect(edits(m.config)).toEqual([{ kind: 'move', type: 'currency', base: names[0], from: top, to: '' }])
  })

  it('hides the whole group and shows it again', async () => {
    const m = await opened(text(), 'currency', top)
    await click(m.button('Hide whole group'))
    expect(edits(m.config)).toEqual([{ kind: 'group', type: 'currency', hidden: true }])
    await click(m.button('Show group again'))
    expect(m.config.edits).toEqual([])
  })

  it('makes, moves, copies and deletes own rules', async () => {
    const m = await opened(text(), 'currency', top)
    await click(m.button('New rule'))
    await click(m.button('New rule'))
    const names = () => m.config.rules.map(r => r.name)
    expect(names()).toHaveLength(2)
    const [a, b] = names()
    const row = (name: string) => m.root.byClass('tierRow').find(n => n.byClass('tierName')[0].textContent === name)!
    // The newest is on top and open.
    expect(picked(row(a))).toBe(true)
    row(a).fire('contextmenu')
    await pickMenu('Move down')
    expect(names()).toEqual([b, a])
    row(b).fire('contextmenu')
    await pickMenu('Duplicate')
    expect(names()).toEqual([b, a, `${b} (copy)`])
    expect(picked(row(`${b} (copy)`))).toBe(true)
    row(`${b} (copy)`).fire('contextmenu')
    await pickMenu('Remove')
    expect(names()).toEqual([b, a])
    expect(picked(row(b))).toBe(true)
    sent.toasts.at(-1)!.undo!()
    expect(names()).toHaveLength(3)
  })

  it('a stack size typed in a gold row is saved, and typing the old one is no change', async () => {
    const m = await opened(text(), 'gold', 'stack1')
    const input = () => m.root.byClass('stackInput')[0]
    const was = String(input().value)
    input().value = '7777'
    input().fire('input')
    await settle()
    expect(m.config.edits).toEqual([])
    await setTo(input(), '7777')
    expect(edits(m.config)).toMatchObject([{ kind: 'stack', type: 'gold', size: 7777 }])
    await setTo(input(), was)
    expect(m.config.edits).toEqual([])
    // Left empty: back to what it was.
    await setTo(input(), '')
    expect(m.config.edits).toEqual([])
    expect(String(input().value)).toBe(was)
  })
})

// One rule of each kind the side panel treats differently, in each game.
const KINDS = [
  {
    game: 'poe1' as const,
    text: () => neverSink('1-REGULAR'),
    number: ['jewels->cluster', 'highlarge'],
    onlyHides: ['hidelayer', 'corruptedrares'],
    band: ['gear->tiered', 't4r1'],
    byClass: ['rareblendid', 'wringsblend'],
    ladder: ['influenced->all', 't1exotic'],
    range: ['socketslinks', '5linksleveling', 'Area level'],
    twin: ['jewels->clustereco', 'n12_i75_t1']
  },
  {
    game: 'poe2' as const,
    text: POE2,
    number: ['exotic->exceptional', 'overqual1q1'],
    onlyHides: ['endgame->conditionalhiders->crafting', 'arhider'],
    band: ['endgame->normalcraft->economy', 'group2t2'],
    byClass: ['endgame->salvagable', 'quality2flask'],
    ladder: ['gold', 'stack3'],
    range: ['rr', 't1_other', 'Item level'],
    twin: ['endgame->normalcraft->any', 't3ideallevel']
  }
]

describe.each(KINDS)('kinds of rule on the Rules tab, $game', (k) => {
  beforeEach(() => { lootGame.value = k.game })
  const at = async ([type, tier]: string[]) => {
    const m = await opened(k.text(), type, tier)
    return { ...m, type, tier, side: () => m.root.byClass('side')[0] }
  }

  it('sets a number, says how it compares, and stops checking it', async () => {
    const m = await at(k.number)
    const field = () => m.side().byClass('numberField')[0]
    const input = () => field().all(n => n.tag === 'input')[0]
    const was = Number(input().value)
    await setTo(input(), String(was - 1))
    const [edit] = edits(m.config) as any[]
    expect(edit).toMatchObject({ kind: 'number', type: m.type, tier: m.tier, value: was - 1 })
    await setTo(input(), String(was))
    expect(m.config.edits).toEqual([])
    // Nonsense goes back to what it was.
    await setTo(input(), '')
    expect(input().value).toBe(String(was))
    expect(m.config.edits).toEqual([])
    const to = edit.bound === 'max' ? 'min' : 'max'
    await setTo(field().all(n => n.tag === 'select')[0], to)
    expect(edits(m.config).map((e: any) => [e.key, e.bound, e.value])).toEqual([[edit.key, edit.bound, null], [edit.key, to, was]])
    expect(sent.toasts.at(-1)!.text).toMatch(new RegExp(`: at ${to === 'max' ? 'most' : 'least'} ${was}$`))
    sent.toasts.at(-1)!.undo!()
    await settle()
    expect(m.config.edits).toEqual([])
    await click(field().all(n => n.tag === 'button')[0])
    expect(edits(m.config)).toMatchObject([{ key: edit.key, bound: edit.bound, value: null }])
  })

  it('a rule that only hides is a switch', async () => {
    const m = await at(k.onlyHides)
    const toggle = () => m.side().all(n => n.props.role === 'switch')[0]
    const was = toggle().props['aria-checked']
    await click(toggle())
    expect(edits(m.config)).toEqual([{ kind: 'visibility', type: m.type, tier: m.tier, visibility: 'Hide', on: !was }])
    expect(toggle().props['aria-checked']).toBe(!was)
    await click(toggle())
    expect(m.config.edits).toEqual([])
  })

  it('a band changes as one, and one tier of it alone once picked', async () => {
    const m = await at(k.band)
    const tiers = m.root.all(n => n.classes.includes('active') && n.props['data-tiers'])[0].props['data-tiers'].split(' ')
    expect(tiers.length).toBeGreaterThan(1)
    const hide = async () => { await click(m.side().byText('button', 'Hide')) }
    await hide()
    expect(edits(m.config)).toEqual(tiers.map((tier: string) => ({ kind: 'visibility', type: m.type, tier, visibility: 'Hide' })))
    sent.keys.undo()
    await settle()
    expect(m.config.edits).toEqual([])
    await click(m.side().byClass('bulkNote')[0].all(n => n.classes.includes('w-chip'))[1])
    await hide()
    expect(edits(m.config)).toEqual([{ kind: 'visibility', type: m.type, tier: tiers[1], visibility: 'Hide' }])
  })

  it('a rule by class lists its bases, each hidden on its own', async () => {
    const m = await at(k.byClass)
    const chips = () => m.side().all(n => /^(Click to hide just this one|Hidden by you)/.test(n.props.title ?? ''))
    expect(chips().length).toBeGreaterThan(1)
    const base = chips()[0].textContent.trim()
    await click(chips()[0])
    expect(edits(m.config)).toMatchObject([{ kind: 'item', type: m.type, tier: m.tier, base, visibility: 'Hide' }])
    expect(chips()[0].props.title).toMatch(/^Hidden by you/)
    await click(chips()[0])
    expect(m.config.edits).toEqual([])
    expect(sent.toasts.map(t => t.text)).toEqual([`Hid ${base}`, `${base} back to this rule`])
  })

  it('"Show from" hides everything below in one step', async () => {
    const m = await at(k.ladder)
    const select = () => m.root.querySelector('[aria-label="Lowest tier to show"]')!
    await setTo(select(), '0')
    expect(edits(m.config).length).toBeGreaterThan(0)
    expect(select().props.value).toBe('0')
    await setTo(select(), '-1')
    expect(m.root.byClass('ladderRow').filter(n => !n.classes.includes('off') && !n.classes.includes('hiddenRow'))).toEqual([])
    sent.keys.undo()
    sent.keys.undo()
    await settle()
    expect(m.config.edits).toEqual([])
  })

  it('a hidden tier names the rule that still shows its items, with a way there and back', async () => {
    const m = await at(k.twin)
    const link = m.side().all(n => n.tag === 'button' && /· \d+ items?$/.test(n.textContent.trim()))[0]
    const others = () => m.root.all(n => n.classes.includes('active') && n.props['data-tiers']).map(n => n.props['data-tiers'])
    const before = others()
    await click(link)
    expect(others()).not.toEqual(before)
    expect(m.root.querySelector('[data-back-link]')).not.toBeNull()
    sent.keys.back()
    await settle()
    expect(others()).toEqual(before)
    expect(m.root.querySelector('[data-back-link]')).toBeNull()
    await click(m.side().all(n => n.tag === 'button' && /^Hide th(at tier|ose tiers) too$/.test(n.textContent.trim()))[0])
    expect(edits(m.config).every((e: any) => e.kind === 'visibility' && e.visibility === 'Hide' && e.tier !== m.tier)).toBe(true)
    expect(m.root.textContent).not.toContain('Still showing')
  })

  it('a range keeps its ends in order and has one of each', async () => {
    const m = await at(k.range)
    const name = k.range[2]
    const field = (bound: string) => m.side().byClass('numberField').find(n => {
      const s = n.all(x => x.tag === 'select')[0]
      return s.props['aria-label'] === `${name}: how it compares` && s.props.value === bound
    })!
    const input = (bound: string) => field(bound).all(n => n.tag === 'input')[0]
    const [lo, hi] = [Number(input('min').value), Number(input('max').value)]
    expect(lo).toBeLessThan(hi)
    await setTo(input('min'), String(hi + 1))
    expect(sent.toasts.at(-1)!.text).toBe(`${name} can't start above ${hi}, where this rule stops`)
    expect(Number(input('min').value)).toBe(hi)
    sent.keys.undo()
    await settle()
    await setTo(input('max'), String(lo - 1))
    expect(sent.toasts.at(-1)!.text).toBe(`${name} can't stop below ${lo}, where this rule starts`)
    sent.keys.undo()
    await settle()
    expect(m.config.edits).toEqual([])
    await setTo(field('min').all(n => n.tag === 'select')[0], 'max')
    expect(sent.toasts.at(-1)!.text).toBe(`${name} already has an "at most" here: change or remove that one`)
    expect(m.config.edits).toEqual([])
    await setTo(field('min').all(n => n.tag === 'select')[0], 'exact')
    expect(sent.toasts.at(-1)!.text).toBe(`${name}: exactly ${lo}, in place of the range`)
  })
})
