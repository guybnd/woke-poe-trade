/* eslint-disable @typescript-eslint/no-explicit-any -- a component's own setup state */
// Today's Campaign and Run timer windows, set up without drawing them, hear
// the recorded logs and made-up evenings (zones in the route's order, trips to
// town, deaths, other characters, the game closing, clicks). What they show and
// save after each step is the golden. One JSON a line.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import { ref } from 'vue'
import { vi } from 'vitest'
import { mountSetup, stubPage } from '../../../../renderer/test/helpers/mount-setup'

const root = path.resolve(__dirname, '../../../..')
const read = (rel: string) => fs.readFileSync(path.join(root, rel), 'utf-8')
const copy = <T>(v: T): T => v === undefined ? v : JSON.parse(JSON.stringify(v))

type Raw = [string, number]
interface Follower { onLines: (l: any[], live: boolean) => void, onTail?: (t: any) => void }
const followers: Follower[] = []
const docs = new Map<string, unknown>()
let undo: (() => void) | null = null

vi.mock('@/web/woke/shared/game-log', () => ({ followGameLog: (o: Follower) => { followers.push(o); return () => {} }, onGameLog: () => () => {}, heldUntil: (_: unknown, cb: unknown) => cb }))
vi.mock('@/web/woke/shared/host', () => ({
  hostRequest: async (op: string, a: any) => {
    const at = a?.key
    if (op === 'doc-get' || op === 'doc-get-strict') return copy(docs.get(at) ?? null)
    if (op === 'doc-put') { docs.set(at, copy(a.value)); return true }
    if (op === 'doc-exists') return docs.has(at)
    if (op === 'doc-delete') return docs.delete(at)
    if (op === 'game-log-range' || op === 'game-log-tail') return { path: null, lines: [] }
    return null
  }
}))
vi.mock('@/web/woke/ui', async (original) => ({ ...await original<any>(), toast: (_: string, o: any) => { undo = o?.undo ?? null } }))

let seed = 1
const rnd = () => {
  seed = (seed + 0x6D2B79F5) | 0
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296
}
const int = (n: number) => Math.floor(rnd() * n)
const one = <T>(list: readonly T[]): T => list[int(list.length)]

export async function writeGoldens (name: 'poe1' | 'poe2') {
  const poe2 = name === 'poe2'
  const T0 = new Date(2026, 11, 14, 18, 0, 0).getTime()
  vi.useFakeTimers({ now: T0, toFake: ['setTimeout', 'clearTimeout', 'setInterval', 'clearInterval', 'Date'] })
  stubPage()
  vi.stubGlobal('fetch', async (url: string) => {
    const file = path.join(root, 'renderer/public/data', String(url).replace(/^.*?data\//, '').replace(/\?.*$/, ''))
    if (!fs.existsSync(file)) return { ok: false, status: 404 }
    const text = fs.readFileSync(file, 'utf-8')
    return { ok: true, status: 200, json: async () => JSON.parse(text), text: async () => text }
  })
  const Config = await import('@/web/Config')
  const { Host } = await import('@/web/background/IPC')
  vi.spyOn(Host, 'sendEvent').mockImplementation(() => {})
  const { ensureWokeConfig } = await import('@/web/woke/modules')
  const { activeGame, hideForGame } = await import('@/web/woke/game')
  const { parseLogLine, useLogReader } = await import('@/web/woke/campaign/log-parse')
  const { useAreaRules } = await import('@/web/woke/shared/area-rules')
  const timer = await import('@/web/woke/campaign/run-timer')
  const tlm = await import('@/web/woke/campaign/run-timeline')
  const { loadCampaignGame } = await import('@/web/woke/campaign/campaign-game')
  const { areaHint } = await import('@/web/woke/campaign/route-parse')
  const { pinnedReadouts, PIN_OPTIONS } = await import('@/web/woke/campaign/pins')
  const { craftTitle, craftNames } = await import('@/web/woke/campaign/recipes')
  const { historyGroups } = await import('@/web/woke/campaign/run-history')
  const { useGameData } = await import('@/assets/data')
  useGameData(name)
  activeGame.value = name
  hideForGame(name)
  if (poe2) {
    const { poe2AreaRules } = await import('@/web/woke/poe2/area-rules')
    const { poe2LogEvent } = await import('@/web/woke/poe2/client-log')
    const { loadPoe2Areas } = await import('@/assets/data/poe2/areas')
    const { POE2_RUN_RULES } = await import('@/web/woke/poe2/run-timer')
    useAreaRules(poe2AreaRules(await loadPoe2Areas()))
    useLogReader(poe2LogEvent)
    timer.useRunRules(POE2_RUN_RULES)
  }
  const Campaign = (await import('@/web/woke/campaign/WidgetCampaign.vue')).default
  const Timer = (await import('@/web/woke/campaign/WidgetRunTimer.vue')).default
  const game = await loadCampaignGame(name)
  const out: unknown[] = []

  // ---- the route, for every choice of options ----
  const OPTIONS = poe2
    ? [true, false].map(leagueStart => ({ leagueStart, library: true, bandit: 'kill' as const }))
    : [true, false].flatMap(leagueStart => [true, false].flatMap(library => (['kill', 'oak', 'kraityn', 'alira'] as const).map(bandit => ({ leagueStart, library, bandit }))))
  for (const o of OPTIONS) {
    const r = game.route(o)
    out.push({
      kind: 'route', options: o, folded: r.folded, acts: [...r.actStarts],
      steps: r.steps.map(s => [s.act, s.areaBefore, s.areaAfter, s.recommendedLevel, s.crafts ?? [], s.craftsAt ?? '', s.parts.map(p => [p.kind, p.text]), s.subs.map(x => x.map(p => [p.kind, p.text])), areaHint(s)]),
      crafts: r.steps.map(s => s.crafts ? [craftNames(s.crafts), craftTitle(s.crafts)] : 0)
    })
  }
  const areas = Object.keys(game.data.areas)
  out.push({ kind: 'areas', rows: [...areas, 'MapWorldsStrand', 'HideoutLuxurious', 'Labyrinth_Airlock', 'g1_TOWN', 'p2_4', 'G9_1'].map(id => [id, game.areaName(id), game.actOf(id), game.isTown(id), game.asleepAfter(false, id), game.asleepAfter(true, id)]), late: game.lateActs?.() ?? '', edition: game.edition?.() ?? '', listed: game.listedActs?.() ?? [] })

  // ---- evenings ----
  const wm = { active: ref(true), widgets: ref([] as any[]), show: () => {}, hide: () => {}, setFlag: () => {} }
  const ALL_PINS = PIN_OPTIONS.map(p => p.id)
  let c: any, t: any
  const guide = () => Config.AppConfig<any>('woke-campaign')!
  const clock = () => Config.AppConfig<any>('woke-run-timer')!
  const settle = async () => { for (let i = 0; i < 6; i++) await vi.advanceTimersByTimeAsync(0) }
  async function start (config: any) {
    followers.length = 0
    // A config taken in is laid over the one there: none of the scene before is to stay.
    if (Config.AppConfig()) (Config.AppConfig() as any).widgets.length = 0
    Config.updateConfig(config)
    c = mountSetup(Campaign, { config: guide() }, { wm })
    t = mountSetup(Timer, { config: clock() }, { wm })
    await settle()
    while (followers.length < 2) await settle()
    // Whichever loads first (PoE 2's route is a file), the guide hears a line first.
    followers.sort((a, b) => Number(b.onTail != null && String(b.onLines).includes('caughtUp = live')) - Number(a.onTail != null && String(a.onLines).includes('caughtUp = live')))
  }
  const saved = () => ({ campaign: copy(guide()), timer: copy(clock()) })
  function look () {
    const now = Date.now()
    c.state.now = now
    t.state.now = now
    const g = c.state
    const p = g.P()
    const S = t.state.S
    const shown = t.state.shown
    const rules = timer.runRules.value
    const cmp = t.state.cmp
    const id = (r: any) => r?.id ?? null
    const parts = historyGroups(S.history as any[], (r: any) => rules.isComplete(r))
    return {
      step: p.step,
      state: p.state,
      chars: Object.entries(p.chars ?? {}).map(([n, x]: any) => [n, x.step, x.state.level, x.state.areaId]),
      other: g.otherChar?.charName ?? null,
      upcoming: g.shown.map((s: any) => s.index),
      behind: g.done.map((d: any) => [d.step.index, d.took]),
      crafts: g.nowCrafts,
      actStep: g.actStep,
      pill: g.xp ? { band: g.xp.band, diff: g.xp.diff, chip: g.xpChip, title: g.xpTitle } : null,
      shows: g.dockShow,
      badge: g.dockBadge,
      run: S.run,
      history: S.history.map(id),
      done: parts.map(x => [x.key, x.runs.map(id)]),
      compareTo: S.compareTo,
      trash: [...(S.timelineTrash ?? [])].sort((a: number, b: number) => a - b),
      lastLogAt: S.lastLogAt,
      total: t.state.shownTotal,
      town: t.state.town,
      rows: t.state.rows,
      delta: t.state.delta ?? null,
      best: [id(t.state.pb), t.state.pbTotal],
      racing: id(cmp),
      sum: t.state.sob,
      rough: [timer.isApprox(S.run, t.state.leave), t.state.cmpApprox],
      note: t.state.leaveNote,
      readouts: pinnedReadouts({
        pins: ALL_PINS, run: shown.run, cmp: shown.run ? cmp : null, bosses: clock().subSplits !== false, now, delta: g.timer?.delta ?? null, approx: g.timer?.approx ?? false,
        actMs: g.timer?.act ?? null, level: p.state.level, xp: g.xp, step: null
      })
    } as Record<string, any>
  }

  let scene = 0
  let steps: unknown[] = []
  let was: Record<string, string> = {}
  let begun: unknown
  const heard: Raw[] = []
  async function open (config: any) {
    docs.clear()
    heard.length = 0
    steps = []
    was = {}
    begun = copy(config)
    await start(config)
    note({ do: 'nothing' })
  }
  function note (what: Record<string, unknown>) {
    const now = look()
    const changed: Record<string, unknown> = {}
    for (const [k, v] of Object.entries(now)) { const s = JSON.stringify(v ?? null); if (was[k] !== s) { was[k] = s; changed[k] = JSON.parse(s) } }
    steps.push({ ...what, at: Date.now(), now: changed })
  }
  async function lines (list: Raw[], live: boolean) {
    heard.push(...list)
    for (const f of [...followers]) {
      if (list.length || live) f.onLines(list.map(([line, at]) => ({ line, at, ev: parseLogLine(line) })), live)
      if (!live) f.onTail?.({ path: 'x', lines: [] })
    }
    await settle()
    note({ [live ? 'live' : 'back']: list })
  }
  async function act (what: Record<string, unknown>, f: () => void) { f(); await settle(); note(what) }
  async function restart () {
    const config = copy(Config.AppConfig()) as any
    c.unmount(); t.unmount()
    await vi.advanceTimersByTimeAsync(5000)
    await start(config)
    note({ do: 'restart', saved: saved() })
  }
  async function close () {
    c.unmount(); t.unmount()
    await vi.advanceTimersByTimeAsync(5000)
    out.push({ kind: 'play', scene: scene++, begun: pick(begun), steps, saved: saved(), docs: Object.fromEntries(docs) })
    reviews()
  }
  const pick = (config: any) => ({ campaign: config.widgets.find((w: any) => w.wmType === 'woke-campaign'), timer: config.widgets.find((w: any) => w.wmType === 'woke-run-timer') })

  // What the Timeline tab makes of the runs of an evening, and of a run made again from the log.
  function reviews () {
    const rules = timer.runRules.value
    const S = timer.timerStore(clock(), true)
    const runs = copy([...S.history, ...(S.run && !S.run.finished ? [S.run] : [])]).filter((r: any) => docs.has(String(r.id))).slice(0, 5)
    for (const [i, run] of runs.entries()) {
      const tl = copy(docs.get(String(run.id))) as any
      const cmp = runs[(i + 1) % runs.length]
      const cmpTl = copy(docs.get(String(cmp.id))) as any
      for (const o of [{ town: false, afk: false }, { town: true, afk: false }, { town: true, afk: true }]) {
        const TL = rules.timeline!
        const cut = (r: any, x: any, end: number | null) => tlm.cutTimeline(r, x, end, tlm.leaveSpans(x, end, o, TL))
        const end = tlm.runEndSec(run) ?? Math.floor(timer.runElapsed(run, Date.now()) / 1000)
        const V = cut(run, tl, end)
        const C = cut(cmp, cmpTl, tlm.runEndSec(cmp))
        const visits = tlm.zoneVisits(V.tl, V.endSec, TL)
        out.push({
          kind: 'review', run, tl, cmp, cmpTl, leave: o, end, visits,
          strips: [...tlm.visitsByAct(V.run, visits.filter(v => !(o.town && v.town)), TL)].map(([a, l]) => [a, l.length]),
          zones: tlm.zonesByAct(V.run, V.tl, C.run, C.tl, V.endSec, TL),
          steps: tlm.stepRows(V.run, V.tl, C.run, C.tl, TL),
          levels: tlm.levelSteps(V.tl), deaths: tlm.deathCount(tl), summary: tlm.idleSummary(visits, tlm.deathCount(tl)),
          cutRun: { elapsedMs: V.run.elapsedMs, splits: V.run.splits, marks: V.run.marks }, cutEnd: V.endSec
        })
      }
      // As a run from before town and AFK time were kept.
      const old = copy(run)
      for (const x of [...old.splits, ...(old.marks ?? [])] as any[]) { delete x.townMs; delete x.afkMs; delete x.bothMs }
      delete old.afkMs; delete old.bothMs
      const again = tlm.rebuildTimeline(old, heard.map(([line, at]) => ({ line, at: Math.floor(at / 1000) * 1000 })), rules.timeline!)
      const [a, b, d] = [copy(old), copy(old), copy(old)]
      const noAfk = copy(tl); delete noAfk.afk
      const did = [tlm.backfillAway(a, tl, rules.timeline!), tlm.backfillAway(b, again, rules.timeline!), tlm.backfillAway(d, noAfk, rules.timeline!)]
      out.push({ kind: 'old', run: old, tl, heard: copy(heard), again, did, filled: [a, b, d] })
    }
  }

  const base = () => {
    const config = copy(ensureWokeConfig(Config.defaultConfig())) as any
    const max = Math.max(0, ...config.widgets.map((w: any) => w.wmId))
    config.widgets = config.widgets.filter((w: any) => w.wmType !== 'woke-campaign' && w.wmType !== 'woke-run-timer')
    config.widgets.push({ wmId: max + 1, wmType: 'woke-campaign', wmTitle: '', wmWants: 'show', wmZorder: null, wmFlags: ['uninitialized'] }, { wmId: max + 2, wmType: 'woke-run-timer', wmTitle: '', wmWants: 'show', wmZorder: null, wmFlags: ['uninitialized'] })
    return config
  }
  const stamp = (at: number) => { const d = new Date(at); const two = (n: number) => String(n).padStart(2, '0'); return `${d.getFullYear()}/${two(d.getMonth() + 1)}/${two(d.getDate())} ${two(d.getHours())}:${two(d.getMinutes())}:${two(d.getSeconds())} 1234 cff94598` }
  const lineTime = (l: string) => { const m = /^(\d{4})\/(\d\d)\/(\d\d) (\d\d):(\d\d):(\d\d)/.exec(l); return m ? new Date(+m[1], +m[2] - 1, +m[3], +m[4], +m[5], +m[6]).getTime() : null }

  // The recorded logs, read back at once and then a line at a time.
  const real = (poe2 ? ['poe2-lines', 'poe2-real-nights'] : ['campaign-act1', 'lab-merciless', 'mapping-session', 'trade-hideout'])
    .map(f => read(`testing/fixtures/client-logs/${f}.txt`).split(/\r?\n/).map(l => [l, lineTime(l)] as [string, number | null]).filter((l): l is Raw => l[1] != null))
  for (const log of real) {
    for (const live of [false, true]) {
      vi.setSystemTime(live ? log[0][1] : log[log.length - 1][1])
      await open(base())
      if (!live) await lines(log, false)
      else {
        await lines([], false)
        for (const [text, at] of log) {
          if (parseLogLine(text) == null && !/\] [A-Z][^:]*: /.test(text) && !/Passive Skill/.test(text)) continue
          if (at > Date.now()) vi.setSystemTime(at)
          await lines([[text, Date.now()]], true)
        }
      }
      await close()
    }
  }

  // Made-up ones.
  const { BOSS_DONE_LINES } = await import('@/web/woke/campaign/boss-lines')
  const { TRIAL_DONE_LINES } = await import('@/web/woke/campaign/log-parse')
  const say = (text: string) => `${stamp(Date.now())} [INFO Client 21088] ${text}`
  const enter = (id: string, level = game.data.areas[id]?.[2] ?? 80, s = int(1e9)) => [
    `${stamp(Date.now())} [DEBUG Client 21088] Generating level ${level} area "${id}" with seed ${s}`,
    say(poe2 ? `[SCENE] Set Source [${game.areaName(id)}]` : `: You have entered ${game.areaName(id)}.`)
  ]
  const OLD = 4
  for (let n = 0; n < 14; n++) {
    seed = 1000 * (poe2 ? 2 : 1) + n
    vi.setSystemTime(T0 + n * 40 * 86_400_000)
    const config = base()
    const [cw, tw] = config.widgets.slice(-2)
    // An entry saved long ago: crafting steps still counted, no town time.
    if (n === OLD) {
      const place = { step: 60, state: { zone: 'x', areaId: poe2 ? 'G2_1' : '1_3_1', areaLevel: 20, act: 3, charName: 'Ann', className: 'Witch', level: 24, updatedAt: T0, stepStarts: { 58: 5, 59: 900, 60: 70_000, 61: 90_000 } }, chars: { Bob: { step: 200, state: { zone: '', areaId: poe2 ? 'G4_1_1' : '1_4_1', areaLevel: 40, act: 4, charName: 'Bob', className: 'Ranger', level: 41, updatedAt: T0 - 5 } } } }
      Object.assign(cw, { wmFlags: ['invisible-on-blur'], anchor: { pos: 'tc', x: 50, y: 1 }, charName: '', actNotes: {}, zoneNotes: [], showBuild: true, state: { zone: '', areaId: '', areaLevel: null, act: null, charName: '', className: '', level: null, updatedAt: 0 } }, poe2 ? { poe2: { ...place, craftsFolded: true, route: { leagueStart: true, library: true, bandit: 'kill' } } } : place)
    }
    const acts = timer.runRules.value.game === 'poe1' ? [1, 2, 3, 4, 5, 6, 7, 8, 9, 10] : [1, 2, 3, 4, 5, 6]
    const past = (id: number, minutes: number, extra: object, cut = acts.length) => ({ id, startedAt: id, elapsedMs: minutes * 60_000 * cut, runningSince: null, act: acts[cut - 1], zone: '', zoneSinceMs: 0, charName: 'Old', className: 'Witch', level: 60, splits: acts.slice(0, cut).map((a, i) => ({ act: a, totalMs: minutes * 60_000 * (i + 1), level: 10 * i, ...extra })), marks: timer.runRules.value.subSplits.filter(b => acts.slice(0, cut).includes(b.act)).map(b => ({ id: b.id, totalMs: minutes * 60_000 * b.act - 90_000, ...extra })), finished: true, endedAt: id + minutes * 60_000 * cut })
    if (n % 3 === 1) {
      const history = [past(T0 - 5e8, 30, {}), past(T0 - 6e8, 25, { townMs: 60_000, afkMs: 20_000, bothMs: 5000 }), past(T0 - 7e8, 9, { townMs: 0, afkMs: 0, bothMs: 0 }, 3)]
      if (n % 2) for (let i = 0; i < 27; i++) history.push(past(T0 - 8e8 - i * 1e6, 40 + i, { townMs: 1, afkMs: 2, bothMs: 0 }, 2))
      if (poe2) history.push({ ...past(Date.UTC(2025, 1, 1), 20, { townMs: 5, afkMs: 0, bothMs: 0 }), splits: [1, 2, 3, 4, 22, 21, 23].map((a, i) => ({ act: a, totalMs: 1_200_000 * (i + 1), level: 60, townMs: 5, afkMs: 0, bothMs: 0 })), act: 23 } as any)
      Object.assign(tw, { wmFlags: ['invisible-on-blur'], anchor: { pos: 'tc', x: 50, y: 1 }, autoStart: true, charName: '', expanded: false, compareTo: null, run: null, history: [], lastLogAt: T0 }, poe2 ? { poe2: { run: null, history, compareTo: null, lastLogAt: T0, timelineTrash: [] } } : { history })
    }
    await open(config)
    await lines([], false)
    const route = game.route({ leagueStart: true, library: true, bandit: 'kill' })
    const first = game.data.start?.[0] ?? '1_1_1'
    let at = -1
    let me = 'Mia'
    let level = 1
    let names = 0
    let here = first
    const count = poe2 ? 330 : 420
    for (let k = 0; k < count; k++) {
      vi.setSystemTime(Date.now() + (rnd() < 0.02 ? 3_600_000 * (1 + int(12)) : 700 + int(240_000)))
      const roll = rnd()
      const list: string[] = []
      if (roll < 0.62 || at < 0) {
        if (at < 0) { list.push(...enter(first)); at = 0; here = first }
        if (rnd() < 0.35 && level < 95) { level++; list.push(say(`: ${me} (Witch) is now level ${level}`)) }
        if (rnd() < 0.3) list.push(say(`Izaro: ${one(TRIAL_DONE_LINES)}`))
        const dead = BOSS_DONE_LINES.filter(b => b.area === here)
        if (dead.length && rnd() < 0.7) { const b = one(dead); list.push(say(`${b.speaker}: ${b.text}`)) }
        if (poe2 && rnd() < 0.1) list.push(say(': You have received 2 Passive Skill Points.'))
        for (const b of timer.runRules.value.subSplits) if (b.areaId === here && b.speaker) list.push(say(`${b.speaker}: hello`))
        let next = route.steps.findIndex((s, i) => i >= at && s.areaAfter !== s.areaBefore)
        // Sometimes some of it is skipped.
        if (rnd() < 0.05) next = Math.min(route.steps.length - 1, next + int(25))
        if (next >= 0) { at = next + 1; here = route.steps[next].areaAfter; list.push(...enter(here)) } else { list.push(...enter(poe2 ? 'G_Endgame_Town' : '2_11_town', 60)); at = -1; me = `Mia${++names}`; level = 1 }
      } else if (roll < 0.68) {
        const act = game.actOf(here)
        const town = areas.find(id => game.data.areas[id][3] && game.data.areas[id][1] === act)
        if (town) list.push(...enter(town))
        if (rnd() < 0.7) list.push(...enter(here))
      } else if (roll < 0.72) list.push(...enter(poe2 ? 'MapHideoutFelled' : 'HideoutLuxurious', 60))
      else if (roll < 0.74) list.push(...enter(poe2 ? 'MapBluff' : 'MapWorldsStrand', 80))
      else if (roll < 0.77) list.push(...enter(one(areas)))
      else if (roll < 0.80) list.push(say(': AFK mode is now ON. Autoreply "This player is AFK."'))
      else if (roll < 0.83) list.push(say(': AFK mode is now OFF.'))
      else if (roll < 0.85) list.push(`${stamp(Date.now()).slice(0, 19)} ***** LOG FILE OPENING *****`)
      else if (roll < 0.87) { list.push(...enter(first, 1)); if (rnd() < 0.7) { me = `New${++names}`; level = 2; at = 0; here = first; list.push(say(`: ${me} (Ranger) is now level 2`)) } } else if (roll < 0.90) {
        const who = one(['Kim', 'Lee', 'Bob', 'Mia'])
        for (let i = 0; i <= int(3); i++) list.push(say(`: ${who} (Templar) is now level ${20 + k % 60 + i}`))
      } else if (roll < 0.92) list.push(say(`: ${rnd() < 0.7 ? me : 'Kim'} has been slain.`), ...enter(here))
      if (list.length) {
        const live = rnd() < 0.93
        const now = Date.now()
        await lines(list.map(l => [l, live ? now : Math.floor(now / 1000) * 1000]), live)
        continue
      }
      const S = t.state.S
      const what = int(11)
      const id = S.history.length ? (one(S.history) as any).id : 0
      if (what === 0) await act({ do: 'on' }, () => { c.state.move(1) })
      else if (what === 1) await act({ do: 'on' }, () => { c.state.move(1) })
      else if (what === 2) await act({ do: 'back' }, () => { c.state.move(-1) })
      else if (what === 3) await act({ do: 'pause' }, () => { t.state.togglePause() })
      else if (what === 4 && rnd() < 0.3) await act({ do: 'end' }, () => { t.state.end() })
      else if (what === 5 && rnd() < 0.3) await act({ do: 'start' }, () => { t.state.start() })
      else if (what === 6 && c.state.otherChar) await act({ do: 'follow', who: c.state.otherChar.charName }, () => { c.state.follow(c.state.otherChar) })
      else if (what === 7) { const key = one(['skipTown', 'skipAfk'] as const); await act({ do: key }, () => { t.state.toggleLeave(key) }) } else if (what === 8 && id) await act({ do: 'race', id }, () => { t.state.pickCompare(S.history.find((r: any) => r.id === id)) })
      else if (what === 9 && id && rnd() < 0.5) { await act({ do: 'remove', id }, () => { t.state.removeRun(id) }); if (rnd() < 0.5) await act({ do: 'undo' }, () => { undo?.() }) } else if (what === 10) {
        if (rnd() < 0.5) await restart()
        else if (rnd() < 0.5) { const options = one(OPTIONS); await act({ do: 'options', options }, () => { Object.assign(c.state.P().route, options) }) } else {
          const who = one(['', '', 'Mia', 'Bob'])
          await act({ do: 'only', who }, () => { for (const w of [guide(), clock()]) w[poe2 ? 'charNamePoe2' : 'charName'] = who })
        }
      }
    }
    await close()
  }

  if (!poe2) {
    const lab = await import('@/web/woke/lab/lab')
    const levels = [null, 0, 12, 33, 54, 55, 67, 68, 74, 75, 100]
    const urls = ['https://x/2026-11-04_uber.jpg', 'https://x/2030-01-01_uber.jpg', 'https://x/a.jpg', '']
    out.push({
      kind: 'lab',
      fit: levels.map(l => lab.DIFFICULTIES.map(d => lab.labFit(d, l))),
      rooms: ['Labyrinth_Airlock', '1_Labyrinth_airlock', 'Labyrinth_boss_1'].flatMap(id => [null, 33, 34, 55, 60, 68, 75, 83].map(l => [id, l, lab.labDifficultyOf(id, l)])),
      stale: urls.flatMap(u => [T0, 1.793e12].map(at => [u, at, lab.staleLayoutDate(u, at)])),
      reset: [T0, T0 + 1, 86_400_000 * 20_000].map(at => [at, lab.msUntilLabReset(at)])
    })
  }
  fs.writeFileSync(path.join(__dirname, `${name}.ndjson.gz`), gzipSync(out.map(l => JSON.stringify(l)).join('\n') + '\n', { level: 9 }))
  vi.useRealTimers()
  setTimeout(() => process.exit(0), 200).unref()
}
