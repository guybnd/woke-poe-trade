// data/<game>.json ships with the native app: Settings' pages and the names and
// lists on them. controls-<game>.ndjson.gz: every control on today's pages, and
// what a click or a typed value changes in the settings.
import fs from 'fs'
import path from 'path'
import { gzipSync, gunzipSync } from 'zlib'
import { AppConfig, defaultConfig, updateConfig, type Config } from '@/web/Config'
import { registry } from '@/web/overlay/widget-registry'
import { activeGame, hideForGame } from '@/web/woke/game'
import { useGameData } from '@/assets/data'
import { MODULES, MODULE_GROUPS, PRESETS, activePreset, applyPreset, ensureWokeConfig, isHiddenByGame } from '@/web/woke/modules'
import { toolGames } from '@/web/woke/game-profile'
import { PAGES, descriptionOf, labelsOf, nameOf, pageInGame } from '@/web/woke/settings/pages'
import { hotkeyFields, hotkeyUses, liftGroups } from '@/web/woke/settings/hotkey-fields'
import { hotkeyHelp } from '@/web/woke/settings/hotkey-help'
import { creditGroups } from '@/web/woke/settings/credits'
import { SEARCH_GROUPS } from '@/web/woke/search/groups'
import { POE2_SEARCH_GROUPS } from '@/web/woke/search/poe2/group-list'
import { DOCK_ORDER, DOCK_PEEKS, dockListName } from '@/web/woke/dock/dock'
import { APP_ICONS } from '@/web/woke/ui/app-icon'
import { APP_COLOR_PRESETS } from '@/web/woke/ui/frame-colors'
import { WOKE_LOOKS } from '@/web/woke/ui/ui-art'
import { mechanicIcon, moduleIcon } from '@/web/woke/ui/game-icons'
import { gameMechanics } from '@/web/woke/mechanics/data'
import { GUIDE_GROUPS, KIND_LABEL } from '@/web/woke/mechanics/guide'
import { gameGuide, useGameMechanics } from '@/web/woke/mechanics/poe2-set'
import { npcMechanics } from '@/web/woke/mechanics/zone'
import { DIVISIONS, MEMBERS, REWARDS, slotKey } from '@/web/woke/mechanics/betrayal'
import { RUNES } from '@/web/woke/runeshape/runes'
import { ESSENCE_TYPES, MEDS } from '@/web/woke/essence-scan/essences'
import { APP_PATRONS, ITEM_BY_TRANSLATED } from '@/assets/data'
import { wokeSettingsFor } from '@/web/woke/editors'
import { MiniNode, mountMini } from '../../../../renderer/test/helpers/mini-dom'
import { newCampaignWidget, migrateCampaign } from '@/web/woke/campaign/widget'
import { newMechanicsWidget } from '@/web/woke/mechanics/widget'
import { initEssenceScanWidget, normalizeEssenceScanWidget } from '@/web/woke/essence-scan/widget'
import { initRuneshapeScanWidget, normalizeRuneshapeScanWidget } from '@/web/woke/runeshape/widget'
import { initMapModsWidget, normalizeMapModsWidget } from '@/web/woke/map-mods/widget'
import { initLootFilterWidget, normalizeLootFilterWidget } from '@/web/woke/loot-filter/widget'
import { mechanicsAnchor, popupAnchor } from '@/web/woke/ui/window-anchor'
import { BOSSES } from '@/web/woke/boss-runs/bosses'
import { starterEntries } from '@/web/woke/regex-library/widget'
import { DEFAULT_REPLIES } from '@/web/woke/trade/widget'
import { initSoulCores } from '@/web/woke/soul-cores/widget'
import { initDisenchant } from '@/web/woke/disenchant/widget'
import { initStackedDecks } from '@/web/woke/stacked-decks/deck'
import { initAnalyticsWidget } from '@/web/woke/analytics/widget'
import { enableNetWorth } from '@/web/woke/net-worth/enable'
import { personalOn } from '@/web/woke/personal'
import { averageWeight } from '@/web/woke/scarab-flip/calc'
import { FAMILIES, flipRecipe, shortName } from '@/web/woke/scarab-flip/families'
import { ITEMS_ITERATOR } from '@/assets/data'
import { loadCampaignGame } from '@/web/woke/campaign/campaign-game'
import { POE2_STARTERS } from '@/web/woke/regex-library/poe2/starters'
import { settle } from '../../../../renderer/test/helpers/mount-setup'

const here = __dirname
const copy = <T>(v: T): T => JSON.parse(JSON.stringify(v))

// v-model listens by itself: heard as the template's own handlers are.
MiniNode.prototype.addEventListener = function (this: MiniNode, e: string, f: any) { const k = `on${e[0].toUpperCase()}${e.slice(1)}`; this.props[k] = [this.props[k], f].flat().filter(Boolean) } as any

Object.assign(MiniNode.prototype, { getRootNode () { return { activeElement: null } }, select () {}, options: undefined })
Object.defineProperty(MiniNode.prototype, 'textContent', { get () { return this.tag === '#text' ? this.text : this.children.map((c: any) => c.textContent).join('') }, set (v) { this.text = v } })
Object.assign(globalThis, { Document: class {}, ShadowRoot: class {}, open () {} })
;(document as any).head = new MiniNode('head')
Object.assign(MiniNode.prototype, { appendChild (c: any) { return c }, remove () {} })

const stored = new Map<string, string>()
globalThis.localStorage = { getItem: (k: string) => stored.get(k) ?? null, setItem: (k: string, v: string) => { stored.set(k, String(v)) }, removeItem: (k: string) => { stored.delete(k) }, clear () { stored.clear() }, key: () => null, length: 0 } as any

// What a tool's window puts in a bare entry (its `fillTool(props.config, w => { … })`), or its own maker does.
function firstOf (names: Record<string, any>) {
  const at = path.resolve(here, '../../../../renderer/src/web/woke')
  const out: Record<string, (w: any) => void> = {}
  const read = (file: string, type: string) => {
    const m = /fillTool\(props\.config, w => \{\n([\s\S]*?)\n\}\)\)/.exec(fs.readFileSync(path.join(at, file), 'utf-8'))
    if (!m) throw new Error(`no first settings in ${file}`)
    const f = new Function('w', ...Object.keys(names), m[1])
    out[type] = w => f(w, ...Object.values(names))
  }
  for (const [file, type] of Object.entries({
    'campaign/WidgetRunTimer.vue': 'woke-run-timer', 'lab-gems/WidgetLabGems.vue': 'woke-lab-gems', 'soul-cores/SoulCoresPanel.vue': 'woke-soul-cores', 'boss-runs/WidgetBossRuns.vue': 'woke-boss-runs',
    'lab/WidgetLab.vue': 'woke-lab', 'stacked-decks/WidgetStackedDecks.vue': 'woke-stacked-decks', 'atlas/WidgetAtlas.vue': 'woke-atlas-strategies', 'disenchant/DisenchantPanel.vue': 'woke-disenchant',
    'regex-library/WidgetRegexLibrary.vue': 'woke-regex-library', 'net-worth/WidgetNetWorth.vue': 'woke-net-worth', 'scarab-flip/WidgetScarabFlip.vue': 'woke-scarab-flip', 'wickerman/WidgetWickerman.vue': 'woke-wickerman',
    'trade/WidgetTrade.vue': 'woke-trade', 'trade-searches/WidgetTradeSearches.vue': 'woke-trade-searches', 'pob-builds/WidgetPobBuilds.vue': 'woke-pob-builds', 'challenges/WidgetChallenges.vue': 'woke-challenges',
    'analytics/WidgetSessionAnalytics.vue': 'woke-session-analytics', 'market/WidgetMarketTracker.vue': 'woke-market-tracker'
  })) read(file, type)
  const fill = (make: (w: any) => any) => (w: any) => { const d = make(w); for (const k of Object.keys(d ?? {})) if (!['wmId', 'wmType', 'wmWants', 'wmZorder'].includes(k)) w[k] = d[k] }
  return {
    ...out,
    'woke-campaign': fill(w => newCampaignWidget(w.wmId)),
    'woke-mechanics': fill(w => newMechanicsWidget(w.wmId, mechanicsAnchor())),
    'woke-essence-scan': (w: any) => { initEssenceScanWidget(w); normalizeEssenceScanWidget(w) },
    'woke-runeshape-scan': (w: any) => { initRuneshapeScanWidget(w); normalizeRuneshapeScanWidget(w) },
    'woke-map-mods': (w: any) => { initMapModsWidget(w); normalizeMapModsWidget(w) },
    'woke-loot-filter': (w: any) => { initLootFilterWidget(w); normalizeLootFilterWidget(w) }
  } as Record<string, (w: any) => void>
}

// What changed, as "widgets.9.replies.busy": [before, after].
function diff (a: any, b: any, at = '', out: Record<string, [any, any]> = {}) {
  if (JSON.stringify(a) === JSON.stringify(b)) return out
  const o = (v: any) => v && typeof v === 'object'
  if (o(a) && o(b) && Array.isArray(a) === Array.isArray(b) && (!Array.isArray(a) || a.length === b.length)) {
    for (const k of new Set([...Object.keys(a), ...Object.keys(b)])) diff(a[k], b[k], at ? `${at}.${k}` : k, out)
  } else out[at] = [a ?? null, b ?? null]
  return out
}

/** What the flips can give, with the weights they come with. */
function flips () {
  const names = [...ITEMS_ITERATOR('"namespace":"ITEM"')].map(i => i.name)
  return FAMILIES.filter(f => f.methods.some(m => m.id !== 'upgrade')).map(f => ({
    id: f.id, name: f.label, noun: f.noun, source: f.sourceShort ?? 'Listed',
    items: weighed(f, names)
  }))
}
/** As families.ts familyWeights, with none of the player's own. */
function weighed (f: typeof FAMILIES[number], names: string[]) {
  const recipe = flipRecipe(f, f.methods[0], 0)
  const live = names.filter(n => f.match(n) && (!f.pool || f.pool(n))).sort((a, b) => a.localeCompare(b, 'en'))
  const rated = live.filter(n => recipe.weightOf(n))
  const average = f.estimateMissing && rated.length ? averageWeight(rated, recipe) : null
  return live.map(name => {
    const found = recipe.weightOf(name)
    return { name, short: shortName(name), group: f.group?.(name) ?? '', weight: found?.weight ?? average, estimate: found ? found.source === 'estimate' : average != null }
  })
}
async function steps (game: 'poe1' | 'poe2') {
  const g = await loadCampaignGame(game)
  const out: Record<string, number> = {}
  for (const leagueStart of [true, false]) for (const library of [true, false]) for (const bandit of ['kill', 'oak', 'kraityn', 'alira'] as const) out[`${leagueStart} ${library} ${bandit}`] = g.route({ leagueStart, library, bandit }).steps.length
  return out
}

export async function writeGoldens (game: 'poe1' | 'poe2') {
  activeGame.value = game
  hideForGame(game)
  useGameData(game)
  await useGameMechanics()
  const specs = registry.widgets.map(c => c.widget)
  // ---- keys and presets, for settings the other golden already shook ----
  const text = gunzipSync(fs.readFileSync(path.resolve(here, `../settings/settings-${game}.ndjson.gz`))).toString()
  const configs = text.split('\n').slice(1, 81).map(l => JSON.parse(l).config as Config)
  const help: Record<string, string> = {}
  const keys = configs.map((c, line) => {
    updateConfig(copy(c))
    const config = AppConfig()
    const all = hotkeyFields(config)
    const groups = new Map<string, any[]>()
    for (const f of all) groups.set(f.group, [...(groups.get(f.group) ?? []), f])
    for (const f of all) {
      const type = /^\d+-(.+)$/.exec(f.id)
      const kind = type ? `${config.widgets.find(w => w.wmId === parseInt(f.id))!.wmType}.${type[1]}` : f.id.startsWith('chat-') ? 'chat' : f.id
      const h = hotkeyHelp(f, config)
      if (h) help[/^woke-(regex-library|trade-searches)\./.test(kind) ? kind.replace(/\.\d+/, '.') : kind] = h
    }
    const woke = ensureWokeConfig(config)
    return {
      line: line + 1,
      groups: liftGroups([...groups].map(([name, fields]) => ({ name, fields }))).map(g => ({ name: g.name, keys: g.fields.map(f => ({ id: f.id, label: f.label, page: f.page, off: f.off, required: !!f.required, bare: !!f.noModKeys, hold: f.hold?.get() ?? null, scan: !!f.scan, key: f.get() })) })),
      uses: Object.fromEntries([...hotkeyUses(all)].filter(([, l]) => l.length > 1)),
      preset: activePreset(woke.woke.off, PRESETS.filter(p => toolGames(p).includes(game)))?.id ?? null,
      presets: PRESETS.filter(p => toolGames(p).includes(game)).map((p) => { const c = copy(woke); applyPreset(c, p); return c.woke.off })
    }
  })
  // The stash reader on, as a new player has it: Net worth is a tool too.
  personalOn.value = true
  enableNetWorth(false)
  const icon = (i: any) => ({ art: i.art ?? (i.item ? ITEM_BY_TRANSLATED('ITEM', i.item)?.[0]?.icon ?? null : null), fa: i.fa })
  const pages = PAGES.filter(pageInGame).map(p => ({
    id: p.id, name: nameOf(p, game), about: descriptionOf(p, game), group: p.group, sub: p.sub ?? null, icon: icon(p.icon),
    modules: p.modules ?? [], kinds: (p.widgets ?? []).filter(t => !isHiddenByGame(t)), find: labelsOf(p, game), aliases: p.aliases ?? [], opt: p.id === 'net-worth'
  }))
  const guide = gameGuide.value
  const speaks = Object.values(npcMechanics())
  const data = {
    pages,
    modules: MODULES.map(m => ({ id: m.id, name: m.name, about: m.description, group: m.group, opt: !!m.optIn, needs: m.needs, kinds: m.widgetTypes, bare: !!m.runsWithoutWidget, icon: moduleIcon(m.id) })),
    module_groups: MODULE_GROUPS,
    presets: PRESETS.filter(p => toolGames(p).includes(game)).map(p => ({ id: p.id, name: p.label, all: p.on === 'all', on: p.on === 'all' ? [] : p.on })),
    credits: creditGroups(true),
    patrons: [...APP_PATRONS].sort((a, b) => b.style - a.style || b.months - a.months).map(p => p.from),
    search_groups: (game === 'poe2' ? POE2_SEARCH_GROUPS : SEARCH_GROUPS).map(g => ({ name: g.name, note: g.note ?? '' })),
    dock: DOCK_ORDER.map(id => ({ id, name: dockListName(id), peeks: DOCK_PEEKS.has(id) })),
    icons: APP_ICONS.map(i => ({ id: i.id, name: i.label })),
    looks: WOKE_LOOKS,
    colours: APP_COLOR_PRESETS.map(p => ({ name: p.label, ...p.colors })),
    mechanics: GUIDE_GROUPS.flatMap(g => gameMechanics.value.filter(m => g.kinds.includes(guide[m.id]?.kind ?? 'none')).map(m => ({
      id: m.id, name: m.label, group: g.label, icon: icon({ art: mechanicIcon(m.id).src, fa: m.icon }), badge: KIND_LABEL[guide[m.id]?.kind ?? 'none'],
      gets: guide[m.id]?.gets ?? '', when: guide[m.id]?.when ?? [], gap: guide[m.id]?.gap ?? '', tool: guide[m.id]?.tool ?? null, speaks: speaks.includes(m.id)
    }))),
    divisions: game === 'poe1' ? DIVISIONS : [],
    betrayal: game === 'poe1' ? MEMBERS.map(m => ({ name: m, keys: DIVISIONS.map((_, i) => slotKey(m, i)), rewards: REWARDS[m] })) : [],
    runes: game === 'poe2' ? RUNES.map(r => ({ id: r.id, name: r.name, effect: r.effect, weight: r.weight, icon: !!r.icon })) : [],
    flips: game === 'poe1' ? flips() : [],
    // Steps of the campaign's route, by "leagueStart library bandit".
    steps: await steps(game),
    // PoE 2's first saved searches: the list of its own starts with them.
    regexes: game === 'poe2' ? POE2_STARTERS : [],
    essences: game === 'poe1' ? { types: ESSENCE_TYPES, meds: MEDS } : { types: [], meds: [] }
  }

  fs.mkdirSync(path.resolve(here, '../../crates/settings-window/data'), { recursive: true })
  fs.writeFileSync(path.resolve(here, `../../crates/settings-window/data/${game}.json`), JSON.stringify({ ...data, help }, null, 1) + '\n')

  // ---- every control ----
  const out: string[] = []
  const seen: string[] = []
  const firsts = firstOf({ popupAnchor, BOSSES, starterEntries, DEFAULT_REPLIES, initSoulCores, initDisenchant, initStackedDecks, initAnalyticsWidget })
  const base = (): Config => {
    const c = copy(ensureWokeConfig(defaultConfig())) as Config
    for (const s of registry.widgets.map(c => c.widget)) {
      if (s.instances !== 'multi' || c.widgets.some(w => w.wmType === s.type)) continue
      const wmId = Math.max(...c.widgets.map(w => w.wmId)) + 1
      const bare = { wmId, wmType: s.type, wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: [] } as any
      const w = { ...bare, ...((s.initInstance as any)?.(bare) ?? {}), wmId }
      c.widgets.push(w)
    }
    // Each as its own window leaves it once it has been open.
    for (const w of c.widgets as any[]) { const bare = { ...w }; firsts[w.wmType]?.(w); Object.assign(w, { wmWants: bare.wmWants }, Object.fromEntries(Object.entries(bare).filter(([k, v]) => v != null && k !== 'wmFlags' && k !== 'wmTitle' || k === 'wmZorder'))) }
    for (const w of c.widgets as any[]) if (w.wmType === 'woke-campaign') migrateCampaign(w)
    c.widgets = copy(c.widgets)
    return c
  }
  const { shallowReactive, reactive } = await import('vue')
  const load = async (c: any) => (c?.__asyncLoader ? await c.__asyncLoader() : c)
  const probe = async (page: string, kind: string | null, component: any) => {
    const mount = async () => {
      stored.clear()
      updateConfig(base())
      const config = AppConfig() as any
      const widget = kind ? config.widgets.find((w: any) => w.wmType === kind) : undefined
      const opened: string[] = []
      const m = mountMini(component, shallowReactive({ config, configWidget: widget, onOpen: (p: string) => opened.push(p) }))
      await settle(6)
      const at = (n: MiniNode) => { for (let x: MiniNode | null = n; x; x = x.parent) if (x.props['data-setting']) return String(x.props['data-setting']); return null }
      const controls = m.root.all(n => (n.tag === 'button' || n.tag === 'input' || n.tag === 'textarea' || n.tag === 'select') && !n.props.disabled)
      return { m, config, widget, opened, controls, at }
    }
    let first
    try { first = await mount() } catch (e) { seen.push(`${page} ${kind}: ${String(e).slice(0, 200)}`); return }
    const labels = [...new Set(first.m.root.all(n => n.props['data-setting'] != null).map(n => String(n.props['data-setting'])))]
    const words = first.m.root.textContent.replace(/\s+/g, ' ').trim()
    const count = first.controls.length
    first.m.app.unmount()
    const acts: any[] = []
    for (let i = 0; i < count; i++) {
      let t
      try {
        t = await mount()
        const n = t.controls[i]
        if (!n) { t.m.app.unmount(); continue }
        const before = copy(t.config)
        const kept = new Map(stored)
        const type = String(n.props.type ?? '')
        const said = { label: t.at(n), tag: n.tag, type, words: (n.textContent.trim() || n.props.title || n.props['aria-label'] || n.props.placeholder || '').toString().slice(0, 80), was: n.tag === 'button' ? undefined : type === 'checkbox' || type === 'radio' ? n.props.checked : n.value, min: n.props.min, max: n.props.max, step: n.props.step }
        const other = n.tag === 'select' ? n.all(o => o.tag === 'option').map(o => String(o.props.value)).filter(v => v !== String(n.value)).pop() : undefined
        const number = Number(n.props.min ?? 0) + (Number(n.props.step) || 1) * 2
        const typed = other != null ? other : type === 'color' ? '#123456' : type === 'number' || type === 'range' ? String(number === Number(n.value) ? number + (Number(n.props.step) || 1) : number) : '37'
        if (n.tag === 'button') n.fire('click')
        else if (type === 'checkbox' || type === 'radio') { (n as any).checked = type === 'radio' || !n.props.checked; n.fire('change'); n.fire('input') } else { n.value = typed; (n as any).valueAsNumber = Number(typed); n.fire('input'); n.fire('change'); for (let p = n.parent; p; p = p.parent) if (p.props.onChange) p.props.onChange({ target: n }); n.fire('blur') }
        await settle(3)
        const changed = diff(before, copy(t.config))
        for (const [k, v] of stored) if (kept.get(k) !== v) changed[`look:${k}`] = [kept.get(k) ?? null, v]
        acts.push({ ...said, typed: n.tag === 'button' || type === 'checkbox' || type === 'radio' ? undefined : typed, changed, opened: t.opened })
        t.m.app.unmount()
      } catch (e) { acts.push({ i, error: String(e).slice(0, 200) }); try { t?.m.app.unmount() } catch {} }
    }
    out.push(JSON.stringify({ page, kind, id: first.widget?.wmId ?? null, labels, words, acts }))
    seen.push(`${page} ${kind ?? ''}: ${labels.length} rows, ${count} controls, ${acts.filter(a => Object.keys(a.changed ?? {}).length).length} change something, ${acts.filter(a => a.error).length} failed`)
  }
  for (const p of PAGES.filter(pageInGame)) {
    for (const t of (p.widgets ?? []).filter(t => !isHiddenByGame(t))) { const e = await load(wokeSettingsFor(t)); if (e) await probe(p.id, t, e) }
    for (const part of p.parts ?? []) await probe(p.id, null, await load(part))
  }
  out.unshift(JSON.stringify({ base: base(), keys }))
  fs.writeFileSync(path.join(here, `controls-${game}.ndjson.gz`), gzipSync(out.join('\n') + '\n', { level: 9 }))
  console.log(game, seen.join('\n'))
}
