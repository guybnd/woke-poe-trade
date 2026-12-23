// Shared by price-poe1.golden.ts and price-poe2.golden.ts: each item's presets
// and trade request bodies, how its rows look, and what the row actions do to
// them. Everything is the app's own code, called as its windows call it.
//
// One JSON line per item. Nothing is written for undefined, null, false, an
// empty box ('') or an empty list: the Rust side leaves the same out.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import { effectScope, nextTick, reactive, ref, toRaw, type EffectScope } from 'vue'
import { parseClipboard, ItemRarity, type ParsedItem } from '@/parser'
import { isPoe2Data } from '@/assets/data'
import { createPresets } from '@/web/price-check/filters/create-presets'
import { isTopTierFilter } from '@/web/price-check/filters/create-stat-filters'
import { loadWantedMods } from '@/web/price-check/filters/wanted-mods'
import { sideOf } from '@/web/price-check/filters/affix-sides'
import { foldOf } from '@/web/price-check/filters/folds'
import { rowLabel } from '@/web/price-check/filters/row-label'
import { magicAffixClash, normalModClash } from '@/web/price-check/filters/rarity-chip'
import type { FilterOrGroup, FilterPreset, ItemFilters, StatFilter } from '@/web/price-check/filters/interfaces'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { createTradeRequest as createBulkRequest } from '@/web/price-check/trade/pathofexile-bulk'
import { toPoe2Request } from '@/web/price-check/trade/poe2-trade'
import { loadImplicitTable } from '@/web/woke/price-insight/eldritch-listing'
import { applyTickPrefs } from '@/web/woke/price-insight/tick-prefs'
import { applyMagicBase } from '@/web/woke/price-insight/magic-base'
import { mapExchange, asExchangeItem } from '@/web/woke/price-insight/map-exchange'
import { bulkHave } from '@/web/woke/price-insight/bulk-sides'
import { provideStatActions, type StatActions } from '@/web/woke/price-insight/stat-actions'
import { loadPoeKit, poeKit } from '@/web/woke/price-insight/window-style'
import { tileGroups, notePick, pickFixed } from '@/web/woke/price-insight/stat-header'
import { tierDataSoon, rowLadder } from '@/web/woke/price-insight/tier-ladder'
import { tierBound } from '@/web/woke/price-insight/pseudo-split'
import { wheelTop } from '@/web/woke/price-insight/mod-tip'
import { highRoll } from '@/web/woke/price-insight/unique-roll'
import { raisedBy } from '@/web/woke/price-insight/catalyst-filter'
import { isBlankRareSearch, ninjaFitsSearch, skipsTopMods, socketColoursOn } from '@/web/woke/price-insight/search-scope'
import { activeRollOf, activeRollPreset, applyRollPreset, applyRollToFilter, canPickRoll, canUseHighRolls, canUseRollPresets } from '@/web/woke/price-insight/roll-presets'
import { isBaseOn, toggleBase } from '@/web/woke/price-insight/base-preset'
import { applyValueChanges, estimateWorth, valueChanges } from '@/web/woke/price-insight/mod-worth'
import { DEFAULT_SEED } from '@/web/woke/price-insight/seed'
import { fixture, fixtureFiles } from '../../../../renderer/test/helpers/game-data'
import { strings } from './i18n'
import { opened, type MenuItem } from './mocks'

export type Game = 'poe1' | 'poe2'
const LEAGUES = ['Standard', 'Mirage']
const RANGE = 10

const dir = (d: string) => fixtureFiles(d, '.txt').map(f => `${d}/${f}`)
const FILES: Record<Game, () => string[]> = {
  poe1: () => [...dir('items'), ...dir('items-new-league'), ...dir('pickers/poe1'), ...dir('quest-items').filter(f => !f.includes('/poe2-')), ...dir('ninja-picks-price')],
  poe2: () => [...dir('poe2'), ...dir('pickers/poe2'), ...dir('quest-items').filter(f => f.includes('/poe2-'))]
}

// ---- what is written ----

const BOX = new Set(['min', 'max', 'weight'])
function plain (v: unknown, key = ''): unknown {
  if (v === undefined || v === null || v === false || (v === '' && BOX.has(key))) return undefined
  if (typeof v === 'number') return Number.isFinite(v) ? v : String(v)
  if (Array.isArray(v)) return v.length ? v.map(x => plain(x) ?? null) : undefined
  if (typeof v !== 'object') return v
  const out: Record<string, unknown> = {}
  for (const [k, x] of Object.entries(v)) {
    const p = plain(x, k)
    if (p !== undefined) out[k] = p
  }
  return out
}

function source (s: any): unknown {
  // A mercenary's gem: just the stats of its family.
  if (!s.stat) return { family: (s.modifier?.stats ?? s).map?.((x: any) => x.stat?.ref ?? x.ref) ?? 'none' }
  const i = s.modifier.info
  const c = s.contributes
  return [i.type, i.tier ?? null, i.generation ?? null, i.name ?? null, s.stat.stat.ref, c ? [c.value, c.min, c.max].map(n => plain(n)) : null]
}
const row = (f: StatFilter) => plain({ ...f, sources: f.sources?.map(source) })
const rowOrGroup = (s: FilterOrGroup) => s.group
  ? plain({ group: s.group, expanded: s.expanded, meta: row(s.meta), stats: s.stats.map(row) })
  : row(s)

function bodyOf (filters: ItemFilters, stats: FilterOrGroup[]): unknown {
  const body = createTradeRequest(filters, stats)
  return JSON.parse(JSON.stringify(isPoe2Data() ? toPoe2Request(body) : body))
}
const attempt = <T>(f: () => T): T | { throws: true } => { try { return f() } catch { return { throws: true } } }

// ---- one open check ----

const FiltersBlock = (await import('@/web/price-check/filters/FiltersBlock.vue')).default as any
let current: StatActions | undefined
vi.mock('@/web/woke/price-insight/stat-actions', async (original) => {
  const real = await original() as object
  return { ...real, useStatActions: () => current }
})

function build (item: ParsedItem, league: string) {
  const out = createPresets(item, {
    league, merchantOnly: true, currency: null, collapseListings: 'api', activateStockFilter: false, searchStatRange: RANGE, useEn: false
  })
  for (const p of out.presets) {
    if (p.id !== 'filters.preset_bulk') applyTickPrefs(p.stats)
  }
  applyMagicBase(item, out.presets)
  return out
}

/** The panel of one preset, open. */
class Panel {
  scope: EffectScope = effectScope()
  stats: { value: FilterOrGroup[] }
  filters: ItemFilters
  actions!: StatActions
  view: any
  constructor (public item: ParsedItem, presets: FilterPreset[], id: string) {
    const preset = presets.find(p => p.id === id)!
    this.stats = ref(preset.stats) as { value: FilterOrGroup[] }
    this.filters = reactive(preset.filters) as ItemFilters
    this.scope.run(() => {
      this.actions = provideStatActions(ref(item) as any, this.stats as any,
        () => item.rarity === ItemRarity.Normal ? 100 : RANGE, undefined, { value: this.filters })
      current = this.actions
      this.view = FiltersBlock.setup(reactive({
        presets: presets.map(p => ({ id: p.id, active: p.id === id })),
        filters: this.filters, stats: this.stats.value, item, onStrip: false, localRows: []
      }), { emit: () => {} })
    })
  }
  close () { this.scope.stop() }
  row (i: number) { return this.stats.value[i] as StatFilter }
  indexOf (f: unknown) { return this.stats.value.findIndex(s => toRaw(s) === toRaw(f as any)) }
  async menu (i: number): Promise<MenuItem[]> {
    opened.items = []
    await this.actions.menu({ clientX: 0, clientY: 0, target: null } as unknown as MouseEvent, this.row(i))
    return opened.items
  }
  counts () { return [this.view.totalSelectedMods.value, this.view.countedRows.value, this.view.allState.value] }
  /** How the list is laid out, fold rows and headings. */
  list () {
    const v = this.view
    return plain({
      counts: this.counts(),
      hidden: v.hiddenCount.value,
      slots: v.slots.value,
      rows: v.foldRows.value.map((r: any) => r.sideHead
        ? { head: r.sideHead }
        : { i: this.indexOf(r.filter), fold: r.fold, sep: v.sepBefore.value.has(r.i) }),
      chips: v.chips.value.map((c: any) => ({ ...c, filter: String(this.indexOf(c.filter)), runes: c.filter.fold === 'rune' ? v.notRunes(c) : undefined })),
      header: v.statHeader.value && this.header(v.statHeader.value),
      sources: [...v.sourcesShown.value.keys()].length
    })
  }
  header (m: any) {
    const cell = (c: any) => ({ ...c, filter: c.filter ? String(this.indexOf(c.filter)) : undefined })
    return { ...m, bigs: m.bigs.map(cell), chips: m.chips.map(cell), legend: m.legend?.map(cell), tiles: tileGroups(m).map(g => g.map(c => c.key)) }
  }
}

/** The rows after an action: a number is a row that is as it was at the start. */
function after (panel: Panel, base: string[], baseFilters: string) {
  const filters = JSON.stringify(plain(panel.filters))
  return {
    rows: panel.stats.value.map(s => {
      const json = JSON.stringify(rowOrGroup(s))
      const at = base.indexOf(json)
      return at < 0 ? JSON.parse(json) : at
    }),
    n: panel.counts(),
    ...(filters !== baseFilters ? { filters: JSON.parse(filters) } : {})
  }
}

const tick = () => new Promise(resolve => setImmediate(resolve))

const SKIP = new Set(['Mod text', 'Stash search', 'All tiers…'])

/** How a row reads: colours, marks, what can be done with it. */
async function look (p: Panel, i: number) {
  const f = p.row(i)
  const kit = poeKit.value!
  const raw = toRaw(f)
  const ranges = kit.uniqueLineRanges(f, p.item)
  const tiers = await tierDataSoon()
  const menu = f.sources.every(s => s.stat) ? await p.menu(i) : []
  const mod = (kit.PoeModText as any).setup({ text: f.text, roll: f.roll?.value, rolls: kit.rollPair(f), ranges: ranges?.ranges, top: ranges?.top }, { expose: () => {} })
  return plain({
    look: kit.poeLook(f),
    section: kit.poeSection(f),
    tier: kit.poeTier(f),
    top: kit.isTopTier(kit.poeTier(f)),
    eldritch: kit.eldritchMark(f),
    fracturedIds: kit.fracturedIds(f),
    lineTop: ranges && [ranges.top, ranges.pct],
    parts: mod.parts.value.map((x: any) => [x.text, x.placeholder ? 'roll' : x.range ? 'range' : 'text', ...(x.placeholder || x.range ? [] : [mod.elementParts(x.text).map((w: any) => w.ele ? [w.text, w.ele] : w.roll || w.range ? [w.text, w.roll ? 'roll' : 'range'] : w.text)])]),
    label: rowLabel(strings as any, f.tradeId[0], f.text, f.roll),
    side: sideOf(f),
    fold: foldOf(f),
    canSplit: p.actions.canSplit(f),
    canExclude: p.actions.canExclude(f),
    topTier: isTopTierFilter(raw, p.item),
    tierBound: f.sources.every(s => s.stat) ? tierBound(f) : null,
    ladder: tiers && f.sources.length && f.sources[0].stat ? rowLadder(tiers, p.item, f) : null,
    wheelTop: f.sources.length && f.sources[0].stat ? await wheelTop(p.item, f) : null,
    pick: canPickRoll(f),
    picked: activeRollOf(f),
    raisedBy: f.sources.every(s => s.stat) ? raisedBy(f) : null,
    menu: menu.filter(m => !m.separator && !m.switch).map(m => [m.label, m.value ?? null, m.note ?? null, m.checked ?? false])
  })
}

function scope (p: Panel) {
  const { item } = p
  const stats = p.stats.value
  const high = highRoll(stats, item)
  return plain({
    blankRare: isBlankRareSearch(item, p.filters, stats),
    ninjaFits: ninjaFitsSearch(item, stats, p.filters.corrupted?.search, socketColoursOn(p.filters), p.filters.addedMods),
    skipsTop: skipsTopMods(item, stats),
    highRoll: high && [high.pct, high.lines.map(f => p.indexOf(f))],
    magicClash: magicAffixClash(stats),
    normalClash: normalModClash(stats),
    rollPreset: activeRollPreset(stats),
    canHigh: canUseHighRolls(stats),
    canRoll: canUseRollPresets(stats)
  })
}

// Always the same "random" numbers.
function dice (seed: number) {
  let x = seed + 1
  return (n: number) => { x = (x * 1103515245 + 12345) % 2147483648; return Math.floor(x / 65536) % n }
}

const UNDO: Record<string, string> = {
  'Exclude it': 'Exclude it',
  'Fractured only': 'Fractured only',
  'Change to pseudo': 'Back to the fractured mod',
  'Remove from item': 'Put back on the item'
}

async function actionsOf (item: ParsedItem, league: string, id: string, nth: number) {
  const open = () => new Panel(item, build(item, league).presets, id)
  const first = open()
  const base = first.stats.value.map(s => JSON.stringify(rowOrGroup(s)))
  const baseFilters = JSON.stringify(plain(first.filters))
  const out: unknown[] = []
  const log = (p: Panel, what: unknown[], more: object = {}) => out.push({ do: what, ...after(p, base, baseFilters), ...more })
  const rows = first.stats.value.map((s, i) => ({ s, i })).filter(({ s }) => !s.group && s.sources.every(x => x.stat)).map(r => r.i)
  const looks = []
  for (let i = 0; i < first.stats.value.length; i++) looks.push(first.stats.value[i].group ? null : await look(first, i))
  const result = { looks, list: first.list(), scope: scope(first), actions: out }

  for (const i of rows) {
    const labels = (await first.menu(i)).filter(m => m.label && m.action && !m.switch && !SKIP.has(m.label)).map(m => m.label!)
    for (const label of labels) {
      const p = open()
      ;(await p.menu(i)).find(m => m.label === label)!.action!()
      await tick()
      log(p, ['menu', i, label])
      const undo = UNDO[label] ?? (/^(Split|Show)/.test(label) ? 'Fold back into the total' : undefined)
      if (undo) {
        const back = (await p.menu(i)).find(m => m.label === undo)
        if (back) { back.action!(); await tick(); log(p, ['menu', i, undo]) }
      }
      p.close()
    }
    if ((await first.menu(i)).some(m => m.label === 'All tiers…')) {
      const p = open()
      ;(await p.menu(i)).find(m => m.label === 'All tiers…')!.action!()
      const tiers = opened.items.filter(m => m.label)
      tiers.at(-1)!.action!()
      log(p, ['tiers', i], { tiers: plain(tiers.map(m => [m.label, m.checked ?? false])) })
      p.close()
    }
    for (const preset of ['low', 'current', 'high'] as const) {
      const p = open()
      if (canPickRoll(p.row(i))) { applyRollToFilter(p.row(i), preset); log(p, ['roll', i, preset]) }
      p.close()
    }
  }

  // The whole list: the box, the presets, Base, By value.
  let p = open()
  for (let k = 0; k < 3; k++) { p.view.toggleAll(); log(p, ['all'], { body: attempt(() => bodyOf(p.filters, p.stats.value)) }) }
  p.close()
  for (const preset of ['low', 'current', 'high'] as const) {
    p = open()
    for (const s of p.stats.value) if (!s.group && !s.hidden) s.disabled = false
    applyRollPreset(p.stats.value, preset)
    log(p, ['rolls', preset], { active: activeRollPreset(p.stats.value), body: attempt(() => bodyOf(p.filters, p.stats.value)) })
    p.close()
  }
  p = open()
  const state = toggleBase(null, item, p.filters, p.stats.value)
  log(p, ['base'], { on: isBaseOn(state!, p.filters, p.stats.value), body: attempt(() => bodyOf(p.filters, p.stats.value)) })
  toggleBase(state, item, p.filters, p.stats.value)
  log(p, ['base'])
  p.close()
  if (item.rarity === ItemRarity.Rare) {
    p = open()
    const worth = estimateWorth(p.stats.value, { seed: DEFAULT_SEED })
    applyValueChanges(p.stats.value, valueChanges(p.stats.value, worth))
    log(p, ['value'], { worth: plain([...worth.values()].map(w => [w.statRef, w.share])) })
    p.close()
  }

  // The header's tiles and the chips.
  const tiles = first.view.statHeader.value ? tileGroups(first.view.statHeader.value).flat() : []
  for (const tile of tiles) {
    if (!tile.filter) continue
    p = open()
    const c = tileGroups(p.view.statHeader.value).flat().find((x: any) => x.key === tile.key)!
    // As StatHeader.vue's click.
    if (c.filter!.disabled) { notePick(c.filter!); pickFixed(c.filter!) }
    c.filter!.disabled = !c.filter!.disabled
    await nextTick()
    log(p, ['tile', tile.key], { list: p.list() })
    p.close()
  }
  for (const [k] of (first.view.chips.value as unknown[]).entries()) {
    for (const key of ['', 'alt', 'ctrl']) {
      p = open()
      const click = () => p.view.chipClick({ ctrlKey: key === 'ctrl', altKey: key === 'alt' }, p.view.chips.value[k])
      click()
      log(p, ['chip', k, key], { list: p.list() })
      click()
      log(p, ['chip', k, key])
      p.close()
    }
  }

  // Many in a row, then the search they make.
  if (rows.length) {
    p = open()
    const roll = dice(nth)
    for (let step = 0; step < 14; step++) {
      const able = p.stats.value.map((s, i) => ({ s, i })).filter(({ s }) => !s.group && s.sources.every(x => x.stat))
      const { i } = able[roll(able.length)]
      if (roll(4) === 0) {
        p.row(i).disabled = !p.row(i).disabled
        log(p, ['tick', i])
        continue
      }
      const items = (await p.menu(i)).filter(m => m.label && m.action && !m.switch && !SKIP.has(m.label) && !(step < 12 && m.label === 'Search only this'))
      if (!items.length) continue
      const m = items[roll(items.length)]
      m.action!()
      await tick()
      log(p, ['menu', i, m.label])
    }
    log(p, ['end'], { list: p.list(), scope: scope(p), body: attempt(() => bodyOf(p.filters, p.stats.value)) })
    p.close()
  }
  first.close()
  return result
}

// ---- searches no item starts on ----

/** Every chip the other way, and everything a player can add. */
function bend (filters: ItemFilters, stats: FilterOrGroup[], how: number): void {
  const f = filters as any
  for (const v of Object.values(f)) if (v && typeof v === 'object' && !Array.isArray(v) && 'disabled' in v) (v as any).disabled = how === 1 ? false : !(v as any).disabled
  for (const v of [...(f.influences ?? []), ...Object.values(f.socketColours ?? {})] as any[]) v.disabled = !v.disabled
  if (f.searchExact.sub) f.searchExact.sub.disabled = true
  if (f.corrupted) f.corrupted.search = how === 1 ? 'corrupted' : 'any'
  if (f.rarity) f.rarity.value = how === 1 ? 'rare' : 'magic'
  if (f.foulborn) f.foulborn.only = how === 1 ? true : undefined
  f.trade.offline = how === 1
  f.trade.onlineInLeague = how === 2
  f.trade.merchantOnly = how === 3
  f.trade.listed = how === 2 ? '1week' : null
  f.trade.currency = how === 1 ? 'divine' : how === 2 ? 'chaos_divine' : null
  f.trade.collapseListings = how === 2 ? 'app' : 'api'
  f.trade.collapseMerchant = how !== 2
  const mod = (n: number, group: number | undefined, kind: string) => ({ statRef: `mod ${n}`, group, kind, tradeId: n % 2 ? [`${kind}.stat_${n}`] : [`${kind}.stat_${n}`, `${kind}.stat_${n}0`], min: n % 3 ? n : '', max: n % 4 ? '' : n * 2, weight: n % 5 ? '' : 2, disabled: n % 6 === 5 })
  if (how === 1) f.addedMods = [mod(1, undefined, 'explicit'), mod(2, 0, 'pseudo')]
  if (how === 2) {
    f.addedGroups = ['not', 'and', 'if', 'count', 'weight', 'weight2', 'count'].map((type, id) => ({ id, type, min: id === 3 ? '' : id, max: id === 5 ? 9 : '' }))
    f.addedMods = Array.from({ length: 16 }, (_, n) => mod(n + 1, n % 8, 'explicit'))
  }
  if (how === 3) f.templateNot = [{ statRef: 'a', tradeId: ['explicit.stat_1', 'explicit.stat_2'] }, { statRef: 'b', tradeId: ['explicit.stat_3'] }]
  stats.forEach((s, k) => {
    if (s.group) { s.meta.disabled = !s.meta.disabled; if (s.stats[0]) s.stats[0].disabled = !s.stats[0].disabled; return }
    s.disabled = (k + how) % 3 === 0
    if (s.roll) {
      if ((k + how) % 4 === 1) s.roll.max = s.roll.value
      if ((k + how) % 4 === 2) s.roll.min = ''
    }
    if (k % 5 === how && !s.option) s.not = true
  })
}

// ---- all of them ----

export async function writeGoldens (game: Game) {
  ;(globalThis as any).Element ??= class {}
  await loadWantedMods()
  await loadImplicitTable()
  await loadPoeKit()
  await tierDataSoon(60_000)
  const only = process.env.WOKE_ONLY
  let cases: Array<{ id: string, text: string }> = FILES[game]().map(id => ({ id, text: fixture(id) }))
  const embedded = JSON.parse(fs.readFileSync(path.join(__dirname, '../embedded-items.json'), 'utf-8')) as Record<Game, string[]>
  embedded[game].forEach((text, i) => cases.push({ id: `embedded/${i}`, text }))
  if (only) cases = cases.filter(c => c.id.includes(only))
  const { log, warn } = console
  console.log = console.warn = () => {}
  const lines: string[] = []
  const n = { items: 0, unread: 0, throws: 0, presets: 0, bodies: 0, rows: 0, actions: 0 }
  const seen = new Set<string>()
  let nth = 0
  for (const { id, text } of cases) {
    nth += 1
    const res = parseClipboard(text)
    if (res.isErr()) { n.unread += 1; continue }
    n.items += 1
    const item = res.value
    const leagues: unknown[] = []
    for (const league of LEAGUES) {
      let made
      try { made = build(item, league) } catch (e) { n.throws += 1; leagues.push({ throws: String(e) }); continue }
      const presets = made.presets.map(p => {
        n.presets += 1
        n.rows += p.stats.length
        n.bodies += 1
        return { id: p.id, filters: plain(p.filters), stats: p.stats.map(rowOrGroup), body: attempt(() => bodyOf(p.filters, p.stats)) }
      })
      const bulk = attempt(() => {
        const map = mapExchange(item)
        const as = map ? asExchangeItem(item, map.tag) : item
        if (!as.info.tradeTag) return undefined
        n.bodies += 1
        return { map: map && [map.tag, map.label], body: JSON.parse(JSON.stringify(createBulkRequest(made.presets[0].filters, as, bulkHave(item.info.refName, isPoe2Data())))) }
      })
      leagues.push({ active: made.active, presets, bulk })
    }
    const line: any = { id, text, leagues }
    if (!(leagues[0] as any).throws) {
      line.bent = []
      for (const how of [1, 2, 3]) {
        const p = build(item, 'Mirage').presets.at(-1)!
        bend(p.filters, p.stats, how)
        n.bodies += 1
        line.bent.push(attempt(() => bodyOf(p.filters, p.stats)))
      }
      // The same rows again (a fixture used by many tests) say nothing new.
      const key = JSON.stringify((leagues[0] as any).presets.map((p: any) => p.stats))
      if (!seen.has(key)) {
        seen.add(key)
        line.panels = {}
        for (const preset of build(item, 'Standard').presets) {
          const got = await actionsOf(item, 'Standard', preset.id, nth)
          n.actions += got.actions.length
          line.panels[preset.id] = got
        }
      }
    }
    lines.push(JSON.stringify(line))
  }
  console.log = log
  console.warn = warn
  const file = path.join(__dirname, only ? `only-${game}.ndjson.gz` : `price-${game}.ndjson.gz`)
  fs.writeFileSync(file, gzipSync(lines.join('\n') + '\n', { level: 9 }))
  console.log(`${game}: ${JSON.stringify(n)} -> ${file}`)
}
