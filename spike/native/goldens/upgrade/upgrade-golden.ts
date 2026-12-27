/* eslint-disable @typescript-eslint/no-explicit-any */
// Shared by both games. A case is a release's own settings (releases.ndjson.gz)
// with a few changes, each a path and what is put there, so that the same file
// is made again in Rust. All made up.
import fs from 'fs'
import os from 'os'
import path from 'path'
import { gunzipSync, gzipSync } from 'zlib'
import { vi } from 'vitest'
import { stubPage } from '../../../../renderer/test/helpers/mount-setup'
import { ConfigStore } from '../../../../main/src/host-files/ConfigStore'

type Game = 'poe1' | 'poe2'
type Op = { at: Array<string | number>, to?: unknown }
const here = __dirname
const NOW = Date.UTC(2026, 11, 25)
const copy = <T>(v: T): T => JSON.parse(JSON.stringify(v))
let seed = 11
const rnd = () => {
  seed = (seed + 0x6D2B79F5) | 0
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296
}
const one = <T>(list: readonly T[]): T => list[Math.floor(rnd() * list.length)]
const maybe = (p: number) => rnd() < p

// '+' at the end adds to a list. No `to` takes it out.
function change (config: any, ops: Op[]) {
  for (const { at, to } of ops) {
    let v = config
    for (const k of at.slice(0, -1)) v = v[k]
    const last = at[at.length - 1]
    if (last === '+') v.push(copy(to))
    else if (to === undefined) { if (Array.isArray(v)) v.splice(last as number, 1); else delete v[last] }
    else v[last] = copy(to)
  }
  return config
}

// Today's code with the game known before the settings, or after: it asks for
// both at once at a start.
async function today (game: Game, known: boolean) {
  vi.resetModules()
  const sent: any[] = []
  const { activeGame, hideForGame } = await import('@/web/woke/game')
  const { lootGame } = await import('@/web/woke/loot-filter/loot-game')
  activeGame.value = game
  lootGame.value = game
  if (known) hideForGame(game)
  const { Host } = await import('@/web/background/IPC')
  const C = await import('@/web/Config')
  let text: string | null = null
  Object.assign(Host, { onEvent () {}, sendEvent: (e: any) => { if (e.name === 'CLIENT->MAIN::save-config') sent.push(e.payload) }, getConfig: async () => text })
  return {
    C,
    sent,
    async read (contents: string | null) {
      text = contents
      sent.length = 0
      Host.configNotice.value = null
      await C.initConfig()
      return { config: copy(C.AppConfig()) as any, notice: Host.configNotice.value, temporary: sent.some(s => s.isTemporary) }
    }
  }
}

// Only what differs from the file: a window that is the same is its place there.
function short (before: any, after: any) {
  const had = (Array.isArray(before.widgets) ? before.widgets : []).map((w: any) => JSON.stringify(w))
  const top = Object.fromEntries(Object.entries(after).filter(([k, v]) => k !== 'widgets' && JSON.stringify(v) !== JSON.stringify(before[k])))
  const gone = Object.keys(before).filter(k => !(k in after))
  return { top, gone, windows: after.widgets.map((w: any) => { const i = had.indexOf(JSON.stringify(w)); return i < 0 ? w : i }) }
}

export async function writeGoldens (game: Game) {
  seed = game === 'poe1' ? 11 : 12
  vi.useFakeTimers({ now: NOW, toFake: ['Date'] })
  stubPage()
  ;(globalThis as any).window.location = { hash: '' }
  vi.spyOn(console, 'warn').mockImplementation(() => {})
  const late = await today(game, true)
  const fresh = copy(late.C.defaultConfig()) as any

  // ---- the windows a file lacks ----
  const old = copy(fresh)
  const LATER = ['woke-map-check', 'woke-session-analytics', 'woke-stacked-decks', 'woke-poe-re', 'woke-megalo', 'woke-forbidden', 'woke-scrying', 'woke-watchers-eye', 'woke-craft']
  const found = fresh.widgets.map((w: any) => w.wmType)
  for (const t of [...LATER, 'woke-search']) if (!found.includes(t)) throw new Error(`${t} isn't a window any more: fix upgrade.rs too`)
  const SEEDED = ['woke-search', 'woke-loot-filter', 'woke-essence-scan', 'woke-runeshape-scan', 'woke-regex-library']
  old.widgets = old.widgets.filter((w: any) => !LATER.includes(w.wmType) && !SEEDED.includes(w.wmType))
  old.widgets.push({ wmId: 700, wmType: 'stash-search', wmTitle: '', entries: [{ name: 'mine', text: 'mine', hotkey: null }] })
  const { config: filled } = await late.read(JSON.stringify(old))
  const start = (type: string) => { const w = filled.widgets.find((w: any) => w.wmType === type); return w && { ...w, wmId: 0 } }
  const { seedEssenceScanWidget } = await import('@/web/woke/essence-scan/widget')
  const { seedRuneshapeScanWidget } = await import('@/web/woke/runeshape/widget')
  const library = start('woke-regex-library')
  library.entries.pop()
  const craft = start('woke-craft')
  delete craft.keysCV
  craft.hotkey = 'Alt + C'
  const order = filled.widgets.map((w: any) => w.wmType).filter((t: string) => LATER.includes(t))
  const starts = {
    singles: order.map((t: string) => t === 'woke-craft' ? craft : t === 'woke-stacked-decks' ? { ...start(t), seenUntil: 0 } : start(t)),
    search: start('woke-search'),
    filter: start('woke-loot-filter'),
    essence: seedEssenceScanWidget(0),
    runeshape: seedRuneshapeScanWidget(0),
    library
  }
  fs.writeFileSync(path.resolve(here, `../../crates/settings/data/start-${game}.json`), JSON.stringify(starts, null, 1) + '\n')

  // ---- the files ----
  const releases = gunzipSync(fs.readFileSync(path.join(here, 'releases.ndjson.gz'))).toString().trim().split('\n').map(l => JSON.parse(l))
  const seen = new Set<string>()
  const seeds: number[] = []
  releases.forEach((r, i) => { const t = JSON.stringify(r.config); if (!seen.has(t)) { seen.add(t); seeds.push(i) } })
  const cases: Array<{ kind: string, seed: number, ops: Op[] }> = releases.map((_, i) => ({ kind: 'release', seed: i, ops: [] }))

  const KEYS = ['Alt + F', 'Shift + Alt + F', 'Alt + Shift + F', 'Ctrl + Alt + F', 'Alt + C', 'Alt + V', 'Alt + Q', 'Alt + U', 'Ctrl + Alt + G', 'Ctrl + Space', 'Alt + BracketRight', 'Alt + BracketLeft', 'Ctrl + D', 'F6', null]
  const OLD_MODS = ['Monsters reflect #% of Physical Damage', 'Monsters reflect #% of Elemental Damage']
  const MODS = [...OLD_MODS, 'Rare Monsters have Physical Thorns reflecting # Physical Damage', '#% of Melee Physical Damage taken reflected to Attacker', 'Rare Monsters have Elemental Thorns reflecting # Elemental Damage', 'Players have #% less Area of Effect']
  const IDS = ['farming', 'boss-runs', 'megalo', 'forbidden', 'stacked-decks', 'scrying', 'watchers-eye', 'session-analytics', 'session-story', 'death-recap', 'loot-filter', 'essence-scan', 'runeshape-scan', 'market', 'apt-item-info', 'something-new']
  const APT = ['"Pack Size: +3"', 'Reflect', '"Cannot Leech Life"', '"Cannot Leech Mana"', 'Currency', '"Divination Card"', 'Fossil', '"Map Tier"', '"Map Device" "Rarity: Normal"', 'Tane Laboratory']
  const some = <T>(list: readonly T[], p: number) => list.filter(() => maybe(p))
  const window = (wmId: number, wmType: string, more = {}) => ({ wmId, wmType, wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: [], ...more })
  // Settings somebody has used for a while, over a few versions.
  const used = (config: any): Op[] => {
    const ops: Op[] = []
    const put = (...at: Array<string | number>) => ({ to: (to: unknown) => { ops.push({ at, to }); change(config, [{ at, to }]) }, out: () => { ops.push({ at }); change(config, [{ at }]) } })
    const next = () => Math.max(0, ...config.widgets.map((w: any) => w.wmId)) + 1
    const add = (type: string, more = {}) => { if (config.widgets.some((w: any) => w.wmType === type) && maybe(0.7)) return; put('widgets', '+').to(window(next(), type, more)) }
    const drop = (type: string) => { const i = config.widgets.findIndex((w: any) => w.wmType === type); if (i >= 0) put('widgets', i).out() }
    if (maybe(0.3)) put('ofANewerKind').to({ kept: [1, 'two'] })
    if (maybe(0.4)) put('woke').to({ setupDone: true, version: one([undefined, 1, 2, 3, 4, 5]), off: some(IDS, 0.3), later: { kept: true } })
    else if (maybe(0.3)) put('woke').out()
    else if (config.woke && maybe(0.5)) { put('woke', 'off').to(some(IDS, 0.3)); if (maybe(0.6)) put('woke', 'version').to(one([1, 2, 3, 4, 5, 6])) }
    if (config.woke) for (const f of ['lootFilterSeeded', 'lootOnByDefault', 'essenceScanSeeded', 'runeshapeScanSeeded']) if (maybe(0.4)) put('woke', f).to(maybe(0.5))
    if (config.woke && maybe(0.5)) put('woke', 'dock').to({ x: 50, y: 92, hidden: some(IDS, 0.3).concat(maybe(0.5) ? ['session-story', 'death-recap'] : []), ...(maybe(0.6) ? { noPeek: some(IDS, 0.4) } : {}), ...(maybe(0.6) ? { dismissed: Object.fromEntries(some(IDS, 0.4).map(i => [i, Math.floor(rnd() * 1000)])) } : {}) })
    for (const t of some(['woke-map-check', 'woke-session-analytics', 'woke-stacked-decks', 'woke-poe-re', 'woke-megalo', 'woke-forbidden', 'woke-scrying', 'woke-watchers-eye', 'woke-craft', 'woke-search', 'woke-loot-filter', 'woke-essence-scan', 'woke-runeshape-scan', 'woke-regex-library', 'delve-grid'], 0.35)) drop(t)
    for (const t of some(['timer', 'image-strip', 'image-strip', 'timer'], 0.3)) put('widgets', '+').to(window(next(), t, { toggleKey: 'Alt + 1' }))
    for (const t of some(['woke-map-scan', 'woke-drop-counter', 'woke-farming', 'woke-league-invest', 'woke-wealthy-exile'], 0.25)) add(t, { hotkey: one(KEYS), closeKey: 'Alt + Z', hotkeyTwo: 'Alt + X', Key: 'Alt + Y', monkeys: 'Alt + S', keyed: 'Alt + D' })
    if (maybe(0.35)) add('woke-session-story', { skipAreas: one([undefined, [], ['Aspirant’s Trial']]), historySkipped: one([undefined, true, false]), closeKey: 'Alt + Z' })
    if (maybe(0.35)) add('woke-death-recap', { closeKey: 'Alt + J' })
    const all = (type: string, fn: (i: number, w: any) => void) => { config.widgets.forEach((w: any, i: number) => { if (w.wmType === type) fn(i, w) }) }
    all('woke-session-analytics', i => { if (maybe(0.4)) put('widgets', i, 'wmTitle').to(one(['Session analytics', 'Mine'])); if (maybe(0.2)) put('widgets', i, 'skipAreas').to(['Hideout']) })
    all('delve-grid', i => { if (maybe(0.5)) put('widgets', i, 'toggleKey').to('Alt + H') })
    all('menu', i => {
      const ids = config.widgets.map((w: any) => w.wmId)
      if (maybe(0.7)) put('widgets', i, 'pinned').to(some(ids, 0.4).sort(() => rnd() - 0.5).concat(maybe(0.3) ? [999] : []))
      if (maybe(0.5)) put('widgets', i, 'labels').to(Object.fromEntries(some(ids, 0.4).map(id => [id as string, 'Named'])))
    })
    all('price-check', i => {
      if (maybe(0.3)) put('widgets', i, 'merchantOnly').to(one([undefined, false])); if (maybe(0.3)) put('widgets', i, 'defaultCurrency').to(one([undefined, 'chaos']))
      if (maybe(0.4)) { put('widgets', i, 'hotkeyHold').to(one(['Ctrl', 'Alt', null])); put('widgets', i, 'hotkey').to(one(['D', 'F', 'C', 'Space', 'V', 'Q', null])) }
    })
    all('item-check', i => { if (maybe(0.5)) put('widgets', i, 'craftOfExileKey').to(one(['Alt + C', 'C + Alt', 'Ctrl + J', null])); if (maybe(0.4)) put('widgets', i, 'bookmarksKey').to(one([undefined, 'Alt + B'])); if (maybe(0.4)) put('widgets', i, 'bookmarks').to(one([undefined, [{ name: 'a' }]])) })
    all('woke-craft', i => { if (maybe(0.7)) { put('widgets', i, 'hotkey').to(one(['Alt + V', 'Alt + C', 'Alt + X', null])); put('widgets', i, 'keysCV').to(one([undefined, undefined, true])) } })
    all('woke-megalo', i => { if (maybe(0.5)) put('widgets', i, 'wmFlags').to(['invisible-on-blur', 'menu::skip']) })
    if (maybe(0.4)) add('woke-net-worth', { runHotkey: 'Alt + F', hotkey: one(KEYS) })
    if (maybe(0.4)) add('woke-scarab-flip', {})
    all('woke-scarab-flip', i => { if (maybe(0.7)) { put('widgets', i, 'family').to(one(['sell-for', 'scarabs'])); put('widgets', i, 'sellSort').to('x'); put('widgets', i, 'stashHotkey').to(one(KEYS)); put('widgets', i, 'stashTotals').to(true) } })
    if (maybe(0.5)) add('woke-map-mods', {})
    all('woke-map-mods', i => {
      if (maybe(0.5)) { put('widgets', i, 'scanHotkey').to(one(KEYS)); put('widgets', i, 'scanRollHotkey').to(one(KEYS)); put('widgets', i, 'scanAlertOnPass').to(true) }
      if (maybe(0.7)) put('widgets', i, 'profiles').to([1, 2].map(id => ({ id, name: `p${id}`, mins: {}, highlight: 'good', ...(maybe(0.9) ? { ratings: Object.fromEntries(some(MODS, 0.5).map(m => [m, one(['deadly', 'warn', 'good', 'ok'])])) } : {}) })))
    })
    for (let n = 0; n < 2; n++) if (maybe(0.35)) put('widgets', '+').to(window(next(), 'stash-search', { wmTitle: one(['', ' Maps ', 'Mine']), entries: some(APT, 0.4).concat(['mine', ' mine ', '"tity: \\+80"', '"!eflec"', '']).map((text, id) => ({ id, name: one(['', 'Named', undefined]), text, hotkey: one([null, undefined, 'Alt + 3']) })) }))
    if (maybe(0.4)) add('woke-regex-library', { enableHotkeys: true, entries: [] })
    all('woke-regex-library', i => { if (maybe(0.7)) put('widgets', i, 'entries').to(['"tity: \\+([89]\\d|\\d{3})%"', '"tity: .8"', '"tity: 8"', 'mine', 'x'].map((text, k) => ({ id: k * 3 + 1, name: one(['Quantity 80%+', 'Mine']), text, category: one(['Maps', 'Maps', 'Other']), tags: [], notes: one(['Item Quantity of 80% or more.', '']), hotkey: one(KEYS) }))) })
    all('woke-loot-filter', i => {
      if (maybe(0.5)) put('widgets', i, 'presets').to(one([undefined, null, {}, { currency: { on: false, kept: 1 } }, { weights: null, other: { on: false } }]))
      if (maybe(0.5)) put('widgets', i, 'profiles').to([{ id: 1, name: 'One' }, { id: 2, name: 'Two', data: one([{}, { presets: { currency: { on: false } } }, null]) }])
      if (maybe(0.4)) put('widgets', i, 'byGame').to({ poe2: { presets: { currency: { on: false } } } })
    })
    for (const k of some(['logKeys', 'accountName', 'animations'], 0.3)) if (k in config) put(k).out()
    if (maybe(0.3)) { put('language').to(one(['ru', 'cmn-Hant', 'ko'])); put('realm').to('pc-garena'); put('useIntlSite').to(true) }
    if (maybe(0.5)) put('commands').to([{ text: '/hideout', hotkey: one(KEYS), send: true }, { text: 'Alt + F', hotkey: one(KEYS), send: false }])
    if (maybe(0.3)) config.widgets.forEach((_: any, i: number) => { if (maybe(0.4)) put('widgets', i, 'wmZorder').to(one([1, 799, 800, 801, 950, 1200, 1200.5, null])) })
    return ops
  }
  for (let i = 0; i < 900; i++) {
    const at = one(seeds)
    cases.push({ kind: 'used', seed: at, ops: copy(used(copy(releases[at].config))) })
  }
  // Something else where the file had its settings.
  const ODD = [undefined, null, '', 'Alt + F', '12', 0, 5, -1, 1e300, true, false, [], {}, [null], [[]], [{}], { a: 1 }]
  for (let i = 0; i < 1500; i++) {
    const at = one(seeds)
    const config = copy(releases[at].config)
    const ops = maybe(0.6) ? copy(used(config)) : []
    for (let n = one([1, 1, 2, 3]); n > 0; n--) {
      const where: Array<string | number> = []
      let v = maybe(0.3) ? config : maybe(0.4) && config.woke ? (where.push('woke'), config.woke) : (() => { const k = Math.floor(rnd() * config.widgets?.length); where.push('widgets', k); return config.widgets?.[k] })()
      if (!v || typeof v !== 'object') break
      for (;;) {
        const keys = Object.keys(v)
        if (!keys.length) break
        const k = one(keys)
        where.push(Array.isArray(v) ? Number(k) : k)
        if (typeof v[k] !== 'object' || v[k] === null || maybe(0.4)) break
        v = v[k]
      }
      if (where.length < 1 || (where[0] === 'widgets' && where.length === 2 && !maybe(0.3))) continue
      const op = { at: where, to: one(ODD) }
      change(config, [op])
      ops.push(copy(op))
      if (!Array.isArray(config.widgets)) break
    }
    cases.push({ kind: 'damaged', seed: at, ops })
  }
  for (const [kind, to] of [['newer', 19], ['newer', 18.5], ['newer', '19'], ['newer', 1000], ['older', 17], ['older', 1], ['older', 0], ['older', null], ['older', '17'], ['unsaid', undefined], ['unsaid', 'x']] as const) {
    for (let i = 0; i < 8; i++) {
      const at = one(seeds)
      const ops = i ? copy(used(copy(releases[at].config))) : []
      cases.push({ kind, seed: at, ops: [...ops, copy({ at: ['configVersion'], to })] })
    }
  }

  const answers = async (page: Awaited<ReturnType<typeof today>>) => {
    const out: any[] = []
    for (const c of cases) out.push(await page.read(JSON.stringify(change(copy(releases[c.seed].config), c.ops))).catch(e => ({ stopped: String(e) })))
    return out
  }
  const lates = await answers(late)
  const early = await today(game, false)
  const earlies = await answers(early)
  const isDefault = JSON.stringify(fresh)
  const lines = cases.map((c, i) => {
    const a = lates[i]
    const b = earlies[i]
    if (a.stopped) return JSON.stringify({ ...c, stopped: a.stopped })
    const before = change(copy(releases[c.seed].config), c.ops)
    const after = JSON.stringify(a.config) === isDefault ? 'new' : short(before, a.config)
    // Off only because the game was known first.
    const off = (x: any) => [x.config?.woke?.off].flat().filter(id => id === 'stacked-decks').length
    const timing = off(a) > off(b)
    return JSON.stringify({ ...c, after, notice: a.notice ?? undefined, temporary: a.temporary || undefined, timing: timing || undefined })
  })
  lines.unshift(JSON.stringify({ new: fresh, now: NOW }))
  fs.writeFileSync(path.join(here, `upgrade-${game}.ndjson.gz`), gzipSync(lines.join('\n') + '\n', { level: 9 }))
  await files(game, late, fresh)
  const count = (f: (l: any) => boolean) => lines.slice(1).map(l => JSON.parse(l)).filter(f).length
  console.log(game, cases.length, 'files;', count(l => l.after === 'new'), 'as a new player,', count(l => l.notice === 'newer'), 'newer,', count(l => l.stopped), 'stopped the page,', count(l => l.timing), 'by timing')
}

// Whole files as main reads them, damaged ones too, with and without a good
// copy: main's own ConfigStore, then the page.
async function files (game: Game, page: Awaited<ReturnType<typeof today>>, fresh: any) {
  const small = copy(fresh)
  small.widgets = small.widgets.filter((w: any) => ['menu', 'price-check', 'item-check', 'settings', 'woke-craft'].includes(w.wmType))
  small.accountName = 'Made up'
  small.fontSize = 19
  const text = JSON.stringify(small)
  const having = (more: object) => JSON.stringify({ ...small, ...more })
  const good = having({ fontSize: 21 })
  const texts: Record<string, string> = {
    good: text, empty: '', spaces: ' \n', brace: '{', nothing: 'null', number: '5', word: '"settings"', list: '[]', object: '{}', 'no windows': '{"configVersion":18}', 'windows not a list': having({ widgets: {} }), 'no window at all': having({ widgets: [] }),
    'an empty window': having({ widgets: [null] }), 'cut in the middle': text.slice(0, text.length >> 1), 'cut at the end': text.slice(0, -1), 'cut at the start': text.slice(1), 'more behind it': text + '}', zeros: '\0'.repeat(400), 'zeros at the end': text.slice(0, 300) + '\0'.repeat(300),
    'a mark in front': '\ufeff' + text, 'half an emoji': having({ accountName: 'x\ud83d' }), 'the other half': having({ accountName: '\ude00x' }), 'a whole emoji': having({ accountName: '😀' }), 'a number too big': text.replace('"fontSize":19', '"fontSize":1e999'), 'said twice': text.replace('"fontSize":19', '"fontSize":19,"fontSize":20'),
    older: having({ configVersion: 12 }), newer: having({ configVersion: 19, what: { is: ['new'] } }), unsaid: having({ configVersion: undefined }), 'without the price check': having({ widgets: small.widgets.filter((w: any) => w.wmType !== 'price-check') }), 'switches damaged': having({ woke: 'on' }), 'indented': JSON.stringify(small, null, 2)
  }
  const out: string[] = []
  for (const [name, contents] of [...Object.entries(texts), ['missing', null] as const]) {
    for (const [beside, backup] of [['none', null], ['good', good], ['damaged', '{'], ['older', having({ configVersion: 12 })]] as const) {
      const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-upgrade-'))
      process.env.WOKE_FAKE_USER_DATA = dir
      const at = path.join(dir, 'apt-data')
      fs.mkdirSync(at)
      if (contents !== null) fs.writeFileSync(path.join(at, 'config.json'), contents)
      if (backup !== null) fs.writeFileSync(path.join(at, 'config.backup.json'), backup)
      let save: (p: any) => void = () => {}
      const store = new ConfigStore({ onEventAnyClient: (_: string, fn: any) => { save = fn }, sendEventTo () {} } as never)
      const a = await page.read(await store.load())
      for (const s of page.sent) save(s)
      await store.flushed()
      const left = Object.fromEntries(fs.readdirSync(at).map(f => [f.replace(/\d{6,}/, 'N'), fs.readFileSync(path.join(at, f), 'utf8')]))
      out.push(JSON.stringify({ name, beside, contents, backup, after: a.config, notice: a.notice ?? store.notice ?? undefined, left: Object.fromEntries(Object.entries(left).filter(([f]) => f !== 'config.json.tmp')) }))
      fs.rmSync(dir, { recursive: true, force: true })
    }
  }
  fs.writeFileSync(path.join(here, `files-${game}.ndjson.gz`), gzipSync(out.join('\n') + '\n', { level: 9 }))
  console.log(game, out.length, 'whole files')
}
