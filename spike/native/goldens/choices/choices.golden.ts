// Many settings, and what today's own lines read from them. The lines that sit
// inside a component are cut out of its file and run as they stand; one that
// moved or changed its name fails here.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import { vi } from 'vitest'
import ts from 'typescript'
import { loadGameData } from '../../../../renderer/test/helpers/game-data'
import { stubPage } from '../../../../renderer/test/helpers/mount-setup'

const web = path.resolve(__dirname, '../../../../renderer/src/web')
const read = (file: string) => fs.readFileSync(path.join(web, file), 'utf-8')
function cut (file: string, from: string, to: string, extra = 0): string {
  const all = read(file)
  const at = all.indexOf(from)
  if (at < 0 || all.indexOf(from, at + 1) >= 0) throw new Error(`${file}: "${from}" is not there once`)
  const end = all.indexOf(to, at + from.length)
  if (end < 0) throw new Error(`${file}: no "${to}"`)
  return all.slice(at + from.length, end + extra)
}
const js = (code: string) => ts.transpile(code, { target: ts.ScriptTarget.ES2022 })
const copy = <T>(v: T): T => JSON.parse(JSON.stringify(v))

let seed = 11
// The products stay whole numbers: rounded ones come round again after a few hundred.
const rnd = () => {
  seed = (seed + 0x6D2B79F5) | 0
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296
}
const one = <T>(list: readonly T[]): T => list[Math.floor(rnd() * list.length)]

const options = new Function('widget', 'leagues', 'prevItem', 'prevCurrency', 'item', 'isWarmItem', 'isPoe2Data', 'poe2DefaultCurrency', 'AppConfig',
  js(`return (${cut('price-check/CheckedItem.vue', 'presets.value = createPresets(item, ', "      })\n", 7)})`))
const stops = new Function('props', 'widget', js(`return (${cut('price-check/CheckedItem.vue', '      applyMagicBase(item, presets.value.presets)\n\n      if (', ') {\n        doSearch.value = false')})`))
const noCard = new Function('cfg', js(`return (${cut('price-check/PriceCheckWindow.vue', 'const cfg = props.config\n      if (', ') return false')})`))
const noLive = new Function('widget', js(`return (${cut('price-check/CheckedItem.vue', 'const ninjaHolds = computed(() => ninjaChaos.value != null && ', ' &&')})`))
const seller = new Function('showSeller', 'row', js(`return showSeller ? (${cut('price-check/trade/TradeListing.vue', 'style="text-align: left;">{{ ', ' }}')}) : 'no'`))

it('writes the choices goldens', async () => {
  await loadGameData()
  stubPage()
  const lines: unknown[] = []
  for (const game of ['poe1', 'poe2'] as const) {
    const poe2 = game === 'poe2'
    const { defaultConfig } = await import('@/web/Config')
    const Config = await import('@/web/Config')
    const { ensureWokeConfig } = await import('@/web/woke/modules')
    const { activeGame } = await import('@/web/woke/game')
    activeGame.value = game
    const { magicBasePrefs } = await import('@/web/woke/price-insight/magic-base')
    const { priceUnitFor, setPriceUnitFor } = await import('@/web/woke/ui/price-unit')
    const { poe2DefaultCurrency } = await import('@/web/price-check/trade/poe2-currency')
    const fresh = () => copy(ensureWokeConfig(defaultConfig())) as any
    const shake = (c: any) => {
      const w = c.widgets.find((w: any) => w.wmType === 'price-check')
      const maybe = (key: string, list: readonly unknown[]) => { if (rnd() < 0.7) w[key] = one(list) }
      for (const k of ['merchantOnly', 'activateStockFilter', 'smartInitialSearch', 'lockedInitialSearch']) maybe(k, [true, false])
      for (const k of ['wokeNinjaFirst', 'wokeNinjaInstant']) { maybe(k, [true, false, null]); if (rnd() < 0.3) delete w[k] }
      maybe('defaultCurrency', [null, 'chaos_divine', 'divine', 'chaos', ''])
      maybe('collapseListings', ['api', 'app'])
      maybe('searchStatRange', [0, 5, 7.5, 10, 50])
      maybe('apiLatencySeconds', [0.5, 2, 3.25, 10])
      maybe('showSeller', [false, 'account', 'ign'])
      maybe('wokeRareAutoTick', ['wanted', 'off'])
      maybe('wokeMagicBase', [{ mode: 'never', groups: ['rings'] }, { mode: 'group', groups: ['rings', 'belts'] }, { mode: 'always', groups: [] }, {}, { groups: ['jewels'] }])
      c.accountName = one(['', 'Someone#1234', 'Åsa'])
      if (rnd() < 0.8) c.woke.poe2 = one([{}, { defaultCurrency: null }, { defaultCurrency: 'exalted' }, { defaultCurrency: 'divine', leagueId: 'Standard' }, { smallUnit: 'chaos' }, { smallUnit: 'exalt' }])
      if (rnd() < 0.7) c.woke.priceUnit = one([{}, { poe1: 'div' }, { poe1: 'chaos', poe2: 'div' }, { poe2: 'chaos' }, { poe2: 'ex' }, { poe1: 'ex', poe2: 'x' }])
      return c
    }
    for (let i = 0; i < 400; i++) {
      const c = i ? shake(fresh()) : fresh()
      Config.updateConfig(copy(c))
      const widget = { value: Config.AppConfig('price-check' as any) as any }
      const item = { info: { namespace: 'ITEM', refName: 'A' } }
      const same = rnd() < 0.3
      const last = one([null, 'divine'])
      const o = options(widget, { selectedId: { value: 'A league' } }, same ? copy(item) : undefined, last, item, () => false, () => poe2, poe2DefaultCurrency, Config.AppConfig)
      const row = { lead: { ign: 'character', accountName: 'account' } }
      lines.push({
        kind: 'choices', poe2, config: copy(c), last: same ? [last] : null,
        want: {
          ...o, activateStockFilter: !!o.activateStockFilter, currency: o.currency || null, magic: magicBasePrefs(), autoTick: widget.value.wokeRareAutoTick !== 'off',
          auto: !stops({ advancedCheck: false }, widget), locked: !stops({ advancedCheck: true }, widget),
          ninjaFirst: noLive(widget), card: !noCard(widget.value), seller: seller(widget.value.showSeller, row),
          latency: widget.value.apiLatencySeconds, account: Config.AppConfig().accountName,
          unit: priceUnitFor(copy(c), game), picks: Object.fromEntries((['ex', 'chaos', 'div'] as const).map(u => { const to = copy(c); setPriceUnitFor(to, game, u); return [u, priceUnitFor(to, game)] }))
        }
      })
    }

    // The league: today's own state, played through many launches.
    const names = poe2
      ? ['Standard', 'Hardcore', 'HC Conquerors of Wraeclast', 'Conquerors of Wraeclast', 'HC Next', 'Next', 'Mine (PL12345)']
      : ['Standard', 'Hardcore', 'Mirage', 'Hardcore Mirage', 'Next', 'Hardcore Next', 'Mine (PL12345)', 'Ruthless Mirage']
    for (let launch = 0; launch < 30; launch++) {
      vi.resetModules()
      await loadGameData()
      const Config = await import('@/web/Config')
      const { ensureWokeConfig } = await import('@/web/woke/modules')
      const game2 = await import('@/web/woke/game')
      const { Host } = await import('@/web/background/IPC')
      const data = await import('@/assets/data')
      game2.activeGame.value = game
      const seen = vi.spyOn(data, 'isPoe2Data').mockReturnValue(poe2)
      const { useLeagues } = await import('@/web/background/Leagues')
      const some = () => names.filter(() => rnd() < 0.6)
      const start = copy(ensureWokeConfig(Config.defaultConfig())) as any
      const lists = () => ({ list: some(), known: some() })
      if (rnd() < 0.7) start.leagueId = one(names)
      if (rnd() < 0.7) start.woke.leagues = lists()
      if (rnd() < 0.7) start.woke.poe2 = { ...(rnd() < 0.7 ? { leagueId: one(names) } : {}), ...(rnd() < 0.7 ? { leagues: lists() } : {}), defaultCurrency: 'divine' }
      Config.updateConfig(copy(start))
      const l = useLeagues()
      const steps: unknown[] = []
      for (let n = 0; n < 12; n++) {
        const what = n ? one(['list', 'list', 'fail', 'pick', 'take', 'stay']) : one(['list', 'fail'])
        let answer: any = null
        if (what === 'list') {
          const ids = some()
          if (!ids.length) ids.push('Standard')
          answer = poe2 ? { result: ids.map(id => ({ id, realm: 'poe2', text: id })) } : ids.map(id => ({ id, rules: [], startAt: null }))
        }
        const pick = one(names)
        Host.proxy = (async () => answer ? { ok: true, json: async () => copy(answer) } : { ok: false, headers: new Headers() }) as any
        if (what === 'list' || what === 'fail') await l.load()
        if (what === 'pick') l.selectedId.value = pick
        if (what === 'take' || what === 'stay') l.settleOffer(what === 'take')
        steps.push({ what, answer, pick, offer: l.offer.value, selected: l.selected.value?.id ?? null, config: { leagueId: Config.AppConfig().leagueId, woke: { leagues: copy(Config.AppConfig().woke!.leagues ?? null), poe2: copy(Config.AppConfig().woke!.poe2 ?? null) } } })
      }
      lines.push({ kind: 'league', poe2, config: start, steps })
      seen.mockRestore()
    }
  }
  fs.writeFileSync(path.join(__dirname, 'choices.ndjson.gz'), gzipSync(lines.map(l => JSON.stringify(l)).join('\n') + '\n', { level: 9 }))
  console.log(lines.length, 'cases')
  // The checks for leagues wait half an hour otherwise.
  setTimeout(() => process.exit(0), 100).unref()
})
