/* eslint-disable */
// Copied into a release's renderer/ by releases.sh. One line per settings file.
import fs from 'fs'
import { vi } from 'vitest'

const copy = (v: any) => JSON.parse(JSON.stringify(v))
it('writes this release\'s settings', async () => {
  vi.useFakeTimers({ now: Date.UTC(2026, 11, 1), toFake: ['Date'] })
  const noop = () => {}
  const any: any = new Proxy(function () {}, { get: (_t, k) => k === Symbol.toPrimitive ? () => '' : k === Symbol.iterator ? function * () {} : k === 'then' ? undefined : any, apply: () => any, set: () => true })
  vi.stubGlobal('document', any)
  vi.stubGlobal('ResizeObserver', class { observe = noop; unobserve = noop; disconnect = noop })
  vi.stubGlobal('window', Object.assign(globalThis.window ?? {}, { addEventListener: noop, removeEventListener: noop, innerWidth: 1920, innerHeight: 1080, location: { hash: '' } }))
  const out: string[] = []
  for (const game of ['poe1', 'poe2'] as const) {
    vi.resetModules()
    // Not every release had PoE 2.
    const its = game === 'poe2' ? await import('@/web/woke/game' as string).catch(() => null) : null
    if (game === 'poe2') {
      if (!its?.hideForGame) continue
      its.activeGame.value = 'poe2'
      its.hideForGame('poe2')
    }
    const C: any = await import('@/web/Config')
    const { Host }: any = await import('@/web/background/IPC')
    const { registry }: any = await import('@/web/overlay/widget-registry')
    const { ensureWokeConfig }: any = await import('@/web/woke/modules')
    Object.assign(Host, { onEvent: noop, sendEvent: noop })
    const put = (kind: string, config: any) => out.push(JSON.stringify({ release: process.env.WOKE_TAG, game, kind, config }))
    // As that release has them once it has read them itself.
    const run = async (config: any) => {
      Host.getConfig = async () => JSON.stringify(config)
      Host.configNotice && (Host.configNotice.value = null)
      await C.initConfig()
      return copy(C.AppConfig())
    }
    const fresh = copy(C.defaultConfig())
    put('new', fresh)
    put('new, started twice', await run(fresh))
    const done = ensureWokeConfig(copy(fresh))
    done.woke.setupDone = true
    put('set up', await run(done))
    const full = copy(done)
    for (const { widget: s } of registry.widgets) {
      if (s.instances !== 'multi' || full.widgets.some((w: any) => w.wmType === s.type)) continue
      const wmId = Math.max(...full.widgets.map((w: any) => w.wmId)) + 1
      const bare: any = { wmId, wmType: s.type, wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: [] }
      full.widgets.push(copy({ ...bare, ...(s.initInstance?.(bare) ?? {}), wmId }))
    }
    put('every tool', full)
    put('every tool, started twice', await run(full))
  }
  if (!out.length) throw new Error('nothing')
  fs.appendFileSync(process.env.WOKE_OUT!, out.join('\n') + '\n')
})
