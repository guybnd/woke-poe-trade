// Parts of the Windows test (spike/native/tools/test/parts/play-keys.mjs) on the page alone. `trade-keys` whole: whether
// it finds the offers where the page has them, and what each key types. Of `tool-hotkeys` what it reads off the page,
// Campaign's card. Only on request, as native-windows-parts.spec.ts.
import path from 'path'
import { fileURLToPath, pathToFileURL } from 'url'
import { test, expect } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

const only = process.env.WOKE_PARTS
test.skip(!only || (only !== '1' && !/trade-keys|tool-hotkeys/.test(only)), 'the Windows test plays them; WOKE_PARTS=1 tries them on the page')
const tools = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../spike/native/tools/test')
const load = (file: string) => import(pathToFileURL(path.join(tools, file)).href)

for (const game of [1, 2] as const) {
  test(`PoE ${game}: trade-keys`, async ({ overlay, fakeApp: app, page }) => {
    test.setTimeout(180_000)
    const { default: areas } = await load('parts/play-keys.mjs'), { Player } = await load('player.mjs')
    await page.addInitScript(() => { (window as unknown as { wokeNative: string[] }).wokeNative = [] })
    if (game === 2) await routePoe2(overlay)
    await overlay.boot({
      game: `poe${game}`,
      widgets: [{ wmType: 'woke-trade', wmTitle: 'Trades', wmWants: 'hide', stepHotkey: 'Ctrl + Alt + T', busyHotkey: 'Ctrl + Alt + U', skipHotkey: 'Ctrl + Alt + N', ping: false, trackBuying: true, tab: 'offers' } as never],
      patch: (c: never) => { if (game === 2) poe2League(c) }
    })
    const inGame = () => app.game.focused
    const session = { log: [] as string[], over: false, until: () => new Promise(() => {}) }
    let typed = 0
    class Page extends Player {
      async js (code: string) { return await page.evaluate(code) }
      async front () { return inGame() }
      async keep () {}
      // The app draws the dock: here the page's own icon says whether it would.
      async at (of: string, name: string) { return of === 'dock' && name === 'icon trade' && await overlay.dockIcon('trade').isVisible() ? [0, 0, 1, 1] : null }
      async overlay (on: boolean) {
        if (inGame() === on) if (on) await overlay.pressHotkey(overlay.config.overlayKey); else app.focusGame(true)
        await page.waitForTimeout(200)
        return inGame() === !on
      }

      async open () {
        await this.overlay(true)
        const c = JSON.parse(JSON.stringify(app.readConfig() ?? overlay.config))
        c.widgets.find((w: { wmType: string }) => w.wmType === 'woke-trade').wmWants = 'show'
        app.sendToOverlay({ name: 'MAIN->CLIENT::config-changed', payload: { contents: JSON.stringify(c) } } as never)
        return !!await this.wait(() => this.shows('woke-trade'), 8000)
      }

      async act (line: string) {
        const [word, said] = line.split(' ')
        if (word === 'got') {
          const lines = app.received.filter((e: any) => e.name === 'CLIENT->MAIN::user-action').map((e: any) => e.payload).filter((e: any) => e.action === 'paste-in-chat')
          const all = lines.slice(typed).map((e: any) => `Enter paste[${e.text}] Enter`)
          typed = lines.length
          return all.join(' ')
        }
        if (word === 'key' && inGame()) {
          const key = said.split('+').join(' + ')
          await overlay.pressHotkey(key)
          session.log.push(`   1.00    app: hotkey ${key}`)
        }
        return word === 'held' ? '' : 'true'
      }
    }
    const checks: string[] = [], wrong: string[] = []
    const finds = { check: (what: string, ok: unknown, saw = '') => { checks.push(what); if (!ok) wrong.push(`${what}: ${saw}`); return !!ok }, unproven: () => {} }
    const p = new (Page as any)(session, 0, '', { game, screen: { w: 1920, h: 1080, dpi: 96 } })
    const ctx = { game, logged: (_: string, __: number, said: string[]) => { app.appendClientLog(said.map(l => `2026/11/05 10:00:00 ${Date.now() % 1e9} cff94598 [INFO Client 21088] ${l}`)) } }
    const part = areas.flatMap((a: any) => a.parts).find((x: any) => x.id === 'trade-keys')
    await part.run({ player: p }, finds, ctx, { kept: '' })
    expect(wrong).toEqual([])
    expect(checks.length).toBe(8)
  })

  test(`PoE ${game}: tool-hotkeys sees Campaign's steps`, async ({ overlay, fakeApp: app, page }) => {
    const { ZONES, campaign, enter } = await load('parts/play-keys.mjs')
    await page.addInitScript(() => {
      Object.assign((window as unknown as { chrome: object }).chrome ??= {}, { webview: {} })
      ;(window as unknown as { wokeNative: string[] }).wokeNative = []
    })
    if (game === 2) await routePoe2(overlay)
    const config = await overlay.boot({
      game: `poe${game}`,
      widgets: [{ wmType: 'woke-campaign', wmWants: 'show' }],
      patch: (c: never) => { if (game === 2) poe2League(c) }
    })
    for (const [i, zone] of ZONES[game].entries()) await overlay.log(enter(game, zone, 77001 + i).map((l: string) => `2026/11/05 10:00:0${i} ${7000 + i} cff94598 [${/^Gen/.test(l) ? 'DEBUG' : 'INFO'} Client 21088] ${l}`))
    app.focusGame(true)
    const p = { js: (code: string) => page.evaluate(code) }
    const press = async (type: string, what: string) => {
      app.sendToOverlay({ name: 'MAIN->CLIENT::widget-action', payload: { target: `${type}:${config.widgets.find((w: { wmType: string }) => w.wmType === type)!.wmId}:${what}`, focusOverlay: false } } as never)
      await page.waitForTimeout(700)
    }
    // The app draws the card, and asks the page for it by its icon.
    await expect.poll(async () => { app.sendToOverlay({ name: 'MAIN->OVERLAY::woke-dock', payload: { id: 'campaign', do: 'open', on: true } } as never); return await campaign(p) }).not.toBe('')
    const was = await campaign(p)
    await press('woke-campaign', 'next')
    const then = await campaign(p)
    expect(then).not.toBe(was)
    await press('woke-campaign', 'prev')
    expect(await campaign(p)).not.toBe(then)
  })
}
