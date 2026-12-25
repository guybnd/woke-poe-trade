// The Windows test's parts for the tools' own windows (spike/native/tools/test/parts/tool-windows.mjs),
// played here on the page alone: the same clicks and the same checks, on the fake game. It finds a part that
// looks for the wrong thing before anyone has to start Windows, and `WOKE_PARTS_BREAK` shows each can fail.
// It says nothing about the real windows, keys, sites or sound. Only on request: WOKE_PARTS=1, or the ids to play.
import fs from 'fs'
import path from 'path'
import zlib from 'zlib'
import { fileURLToPath, pathToFileURL } from 'url'
import { test, expect, FIXTURES, tempDir } from './harness'
import type { Overlay } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

const here = path.dirname(fileURLToPath(import.meta.url))
const tools = path.resolve(here, '../../spike/native/tools/test')
const only = process.env.WOKE_PARTS
test.skip(!only, 'the Windows test plays these; WOKE_PARTS=1 tries them on the page')

/* eslint-disable @typescript-eslint/no-explicit-any */
/** One thing gone wrong on purpose, for each part: it then has to fail. */
const BREAKS: Record<string, string> = {
  // The settings never reach the file.
  'regex-and-search-tools': 'saves', 'save-from-poe-re': 'saves', market: 'saves', 'stacked-decks': 'saves', 'poe-1-tool-windows': 'saves',
  'other-tool-windows': 'copy', 'other-tool-windows/campaign': 'empty', 'tool-data': 'empty', 'path-of-building-files': 'files', 'alert-live-search': 'mute',
  // Drawn 8 pixels beside where the page says; a page of another size; a window that keeps its pixels.
  'overlay-on-the-game': 'beside,wide,pixels'
}
/** The laptop's screen, for the part that puts the game at other places: 2560 x 1440 at 150 %. */
const BIG = { w: 2560, h: 1440, dpi: 144 }
/** As Windows gives a page its size: the last pixel of its own is there in part. */
const pageOf = (w: number, h: number) => ({ width: Math.ceil(w / 1.5), height: Math.ceil(h / 1.5) })

/** `w` x `h` pixels of a picture from `x` on, as a PNG. */
function cropped (pic: { w: number, h: number, each: number, data: Buffer }, x: number, w: number, h: number) {
  const rows = Buffer.alloc((w * 3 + 1) * h)
  for (let j = 0; j < Math.min(h, pic.h); j++) {
    for (let i = 0; i < Math.min(w, pic.w - x); i++) pic.data.copy(rows, j * (w * 3 + 1) + 1 + i * 3, (j * pic.w + i + x) * pic.each, (j * pic.w + i + x) * pic.each + 3)
  }
  const chunk = (kind: string, body: Buffer) => {
    const all = Buffer.concat([Buffer.alloc(4), Buffer.from(kind, 'latin1'), body, Buffer.alloc(4)])
    all.writeUInt32BE(body.length, 0)
    all.writeUInt32BE(zlib.crc32(all.subarray(4, -4)) >>> 0, all.length - 4)
    return all
  }
  const head = Buffer.alloc(13)
  head.writeUInt32BE(w, 0); head.writeUInt32BE(h, 4); head[8] = 8; head[9] = 2
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', head), chunk('IDAT', zlib.deflateSync(rows, { level: 1 })), chunk('IEND', Buffer.alloc(0))])
}

async function rig (overlay: Overlay, area: any, game: 1 | 2, broken: string | null) {
  const { page, app } = overlay
  const load = (f: string) => import(pathToFileURL(path.join(tools, f)).href)
  const { Player } = await load('player.mjs')
  const { allShut, pages, putBuilds, SETTINGS } = await load('parts/tool-windows.mjs')
  const { NotReached } = await load('runner.mjs')
  const kept = path.resolve(path.dirname(app.configPath()), '..'), user = tempDir('woke-parts-'), shots = tempDir('woke-shots-')
  if (area.name === 'tool-windows') putBuilds(user, game, path.resolve(FIXTURES, '../..'))
  await page.context().grantPermissions(['clipboard-read', 'clipboard-write'])
  // A site of this PC in a tool's site: a frame in its place, asked from outside as the app asks it.
  await page.exposeFunction('__inSite', async (url: string, code: string) => await page.frames().find(f => f !== page.mainFrame() && f.url() === url)?.evaluate(code))
  if (broken !== 'mute') {
    await page.addInitScript(() => {
      const start = OscillatorNode.prototype.start
      OscillatorNode.prototype.start = function (when) { (window as any).__notes = ((window as any).__notes ?? 0) + 1; start.call(this, when) }
    })
  }
  // The parts are of the native app: a tool opened there comes with its window, where today's starts as an icon.
  await page.addInitScript(() => { (window as any).wokeNative = [] })
  await page.addInitScript(() => {
    const at = new WeakMap<Element, string>()
    Object.defineProperty(HTMLElement.prototype, 'src', {
      configurable: true,
      get () { return at.get(this) ?? this.getAttribute('src') ?? '' },
      set (url: string) {
        if (this.tagName !== 'WEBVIEW') { this.setAttribute('src', url); return }
        at.set(this, url)
        this.replaceChildren()
        // The app says so of the trade site when that has no browser to be shown in (crates/pages/src/sites.rs, `OVER`).
        if (url.startsWith('https://www.pathofexile.com')) setTimeout(() => this.dispatchEvent(new Event('woke-over')), 10)
        if (!url.startsWith('http://127.0.0.1')) return
        const f = document.createElement('iframe')
        f.allow = 'clipboard-write'
        f.style.cssText = 'width:100%;height:100%;border:0'
        f.onload = () => this.dispatchEvent(new Event('did-stop-loading'))
        f.src = url
        this.append(f)
        this.getURL = () => url
        this.insertCSS = async () => ''
        this.executeJavaScript = (code: string) => (window as any).__inSite(url, code)
      }
    })
  })
  const own = await pages()
  const name = `poe${game}` as 'poe1' | 'poe2'
  if (game === 2) await routePoe2(overlay)
  // The prices the native app is answered with (crates/net/src/saved.rs), not the fake app's own.
  else await page.route(/\/dense\/overviews/, r => r.fulfill({ contentType: 'application/json', path: path.join(FIXTURES, 'native/overviews.json') }))
  await overlay.boot({
    game: name,
    patch: (c: any) => {
      if (game === 2) poe2League(c)
      const change = area.name === 'tool-windows-bare' ? SETTINGS.bare : area.name === 'tool-windows-live' ? SETTINGS.live : SETTINGS.tools
      change(c, game, own.url('live', '', '/a/live'))
    }
  })
  const session = { log: [] as string[], over: false, until: () => new Promise(() => {}) }
  const ctx = { game, name: `rig-${game}`, repo: path.resolve(FIXTURES, '../..'), screen: area.name === 'tool-windows-over' ? BIG : { w: 1920, h: 1080, dpi: 96 } }
  const KEYS: Record<string, string> = { Back: 'Backspace', Ctrl: 'Control', Space: ' ', Up: 'ArrowUp', Down: 'ArrowDown' }
  const pressed = (k: string) => k.split('+').map(x => KEYS[x] ?? (x.length === 1 ? x.toLowerCase() : x)).join('+')
  let wrote = 0
  const inGame = () => app.game.focused
  const z = ctx.screen.dpi / 96
  /** Where the game's window is, and whether another program is in front of it. */
  let at = [0, 0, ctx.screen.w, ctx.screen.h], away = false
  if (z !== 1) {
    // The stand-in game's colour (crates/app/examples/press.rs).
    await page.addStyleTag({ content: 'html { background: #203040 !important }' })
  }
  const now = () => app.readConfig()

  class Page extends Player {
    asked = true
    around: Record<string, Array<[string, number[]]>> = { areas: [], words: [] }
    dock: Array<[string, number[]]> = []
    async wait (what: () => unknown, ms = 5000, each = 60) {
      const end = Date.now() + ms
      for (;;) { await this.see(); const v = await what(); if (v || Date.now() > end) return v; await page.waitForTimeout(each) }
    }

    // What the app draws itself is on the page here: the price check, its Craft button. Notes are the page's own while
    // a tool is open (woke/dock/notes-out.ts), as in all of these parts: the app says nothing of them then.
    async see () {
      const found = await page.evaluate(() => {
        const box = (e: Element) => { const r = e.getBoundingClientRect(); return [r.x, r.y, r.width, r.height].map(Math.round) }
        const check = [...document.querySelectorAll<HTMLElement>('#overlay-window > [data-wm-type="item-check"], #overlay-window > [data-wm-type="price-check"]')].filter(e => e.innerText.trim() && getComputedStyle(e).display !== 'none').map(e => [e.innerText.replace(/\s+/g, ' ').trim(), box(e)])
        const craft = document.querySelector('[data-testid="price-window-craft"]')
        return {
          areas: craft ? [['craft', box(craft)]] : [],
          words: check,
          dock: [...document.querySelectorAll<HTMLElement>('[data-dock]')].filter(e => e.offsetWidth).map(e => [`icon ${e.dataset.dock}`, box(e)])
        }
      }).catch(() => null)
      if (found) { this.around = found as any; this.dock = found.dock as any }
    }

    places (of: string, kind = 'areas') { return of === 'dock' ? this.dock : this.around[kind] ?? [] }
    async js (code: string) { return await page.evaluate(code) }
    async front () { return inGame() && !away }
    async overlay (on: boolean) {
      if (inGame() === !on) return true
      if (on) await overlay.pressHotkey(overlay.config.overlayKey)
      else {
        app.focusGame(true)
        // The app asks for the settings then (crates/app/src/tools.rs, `show`).
        app.sendToOverlay({ name: 'MAIN->CLIENT::config-flush', payload: undefined } as any)
      }
      await page.waitForTimeout(300)
      return inGame() === !on
    }

    async act (line: string): Promise<string> {
      const [word, ...rest] = line.split(' '), said = rest.join(' '), n = rest.map(v => Number(v) / (['click', 'right', 'move', 'drag'].includes(line.split(' ')[0]) ? z : 1))
      switch (word) {
        case 'click': await page.mouse.click(n[0], n[1]); break
        case 'right': await page.mouse.click(n[0], n[1], { button: 'right' }); break
        case 'move': await page.mouse.move(n[0], n[1]); break
        case 'drag': await page.mouse.move(n[0], n[1]); await page.mouse.down(); await page.mouse.move(n[2], n[3], { steps: 5 }); await page.mouse.up(); break
        case 'type': await page.keyboard.type(said); break
        case 'up': await page.keyboard.up(KEYS[said] ?? said); break
        case 'item': app.hoverItem(broken === 'copy' ? 'Item Class: Rings\nRarity: Rare\nWrong Item\nGold Ring\n' : fs.readFileSync(said, 'utf8')); break
        case 'got': {
          const all = app.game.keyTaps.map((t: any) => (t.key === 'V' && t.mods.includes('Ctrl') ? `paste[${app.game.stashSearches.at(-1) ?? app.game.clipboard}]` : `${t.mods.includes('Ctrl') ? 'Ctrl+' : ''}${t.key}`))
          app.game.resetInputLog()
          return all.join(' ')
        }
        case 'place': {
          const by = broken === 'wide' && n[2] !== ctx.screen.w ? 8 : 0
          // 260 of 2560 are 208 of 2048: these 34 (at 150 %) make it 260 again. Its height goes too, as the page places it by the same rule.
          const was = broken === 'pixels' && at[2] !== n[2]
          at = n
          await page.setViewportSize(pageOf(n[2] + by, n[3]))
          await page.waitForTimeout(300)
          if (was) await page.addStyleTag({ content: `#overlay-window > [data-wm-type="woke-regex-library"] { translate: ${n[2] === ctx.screen.w ? 0 : 34}px 0 }` })
          break
        }
        // The overlay goes with its game, and is shut when that is back.
        case 'minimise': case 'other': if (!inGame()) app.focusGame(true); away = true; await page.waitForTimeout(300); break
        case 'restore': case 'game': away = false; break
        case 'shot': if (z !== 1) {
          // The game's own pixels of it: the page can be one of them larger.
          const off = broken === 'beside' && at[2] !== ctx.screen.w ? 8 : 0
          const file = path.join(shots, `${said}.png`)
          // A note about the tests beside this one, over the window that is measured.
          const note = page.getByText('Dismiss', { exact: true })
          if (await note.isVisible()) { await note.click(); await page.waitForTimeout(500) }
          await page.screenshot({ path: file })
          const { Picture } = await load('png.mjs')
          fs.writeFileSync(file, cropped(Picture.read(file), off, at[2], at[3]))
          await test.info().attach(said, { path: path.join(shots, `${said}.png`), contentType: 'image/png' })
          return `${at[0]} ${at[1]}`
        } fs.writeFileSync(path.join(shots, `${said}.png`), await page.screenshot()); await test.info().attach(said, { path: path.join(shots, `${said}.png`), contentType: 'image/png' }); return '0 0'
        case 'sound': {
          // How loud isn't known here: only that a note was started.
          await page.waitForTimeout(n[0])
          return await page.evaluate(() => { const w = window as any, k = w.__notes ?? 0; w.__notes = 0; return k ? '500' : '0' })
        }
        case 'key': {
          if (away) break
          if (said === 'Shift+Space') { await this.overlay(inGame()); break }
          // As the app does before the page hears of it.
          if (said === 'Escape' || said === 'Ctrl+W') { app.focusGame(true); await page.waitForTimeout(150); break }
          if (inGame()) { await overlay.pressHotkey(said.split('+').join(' + ')).catch(() => {}); await page.waitForTimeout(150); break }
          await page.keyboard.press(pressed(said))
          await page.waitForTimeout(80)
          break
        }
        default: throw new NotReached(`the page alone has no "${word}"`)
      }
      return 'true'
    }

    // All tools is the app's own: here a tool is shown as the toolbar tells the page to.
    async open (type: string, said: string) {
      await this.overlay(true)
      if (await this.shows(type)) return true
      if (type === 'settings') {
        if (said !== 'settings') await page.evaluate(() => { (document.querySelector('#overlay-window > [data-wm-type="menu"] .fa-cog') as HTMLElement | null)?.click() })
        else await overlay.widget('menu').locator('.fa-cog').first().click({ force: true })
        if (!await this.wait(() => this.shows(type), 5000)) return false
        if (said !== 'settings') await page.locator('nav [role="button"]').filter({ hasText: /^\s*Campaign/ }).first().click()
        return true
      }
      // The settings go back whole here, so what the page reads from the log in between would be lost. The app
      // itself keeps that: crates/pages/src/unsaved.js, tested in renderer/test/woke/native-unsaved.test.ts.
      await page.waitForTimeout(Math.max(0, wrote + 1500 - Date.now()))
      const c = await this.flushed()
      let w = c.widgets.find((w: any) => w.wmType === type)
      // One the settings don't have yet: as the toolbar adds it (crates/settings/src/dock.rs).
      if (!w) c.widgets.push(w = { wmId: Math.max(...c.widgets.map((w: any) => w.wmId)) + 1, wmType: type, wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: ['uninitialized'] } as any)
      if (broken !== 'empty') w.wmWants = 'show'
      app.sendToOverlay({ name: 'MAIN->CLIENT::config-changed', payload: { contents: JSON.stringify(c) } } as any)
      const up = await this.wait(() => this.shows(type), 10000)
      await page.waitForTimeout(500)
      return !!up
    }

    /** The settings as the page has them now. */
    async flushed () {
      app.clearReceived()
      app.sendToOverlay({ name: 'MAIN->CLIENT::config-flush', payload: undefined } as any)
      await app.waitForReceived('CLIENT->MAIN::config-flushed').catch(() => {})
      await app.settled(200, 3000)
      return JSON.parse(app.lastSavedContents() ?? JSON.stringify(now() ?? overlay.config))
    }
  }
  const p: any = new Page(session, 0, shots, ctx)
  page.on('pageerror', e => { if (!/abort/i.test(e.message)) p.errors.push(e.message.slice(0, 300)) })
  const s: any = {
    kept: broken === 'saves' ? tempDir('woke-nothing-') : kept,
    user: broken === 'files' ? tempDir('woke-elsewhere-') : user,
    pages: own,
    player: p,
    log: session.log,
    lines: (...said: string[]) => { wrote = Date.now(); app.appendClientLog(said.map(l => `${Date.now() % 1e9} cff94598 [INFO Client 21088] ${l}`)) }
  }
  if (broken === 'files') putBuilds(s.user, game, ctx.repo)
  const again = async ({ before }: { before?: (kept: string) => void } = {}) => {
    const c = await p.flushed()
    await page.goto('about:blank')
    await app.settled(300, 5000)
    // The app shuts every tool at its start.
    if (broken !== 'saves') for (const w of c.widgets) { if (w.wmType !== 'menu') w.wmWants = 'hide' }
    await app.writeConfig(broken === 'saves' ? overlay.config : c)
    before?.(kept)
    app.focusGame(true)
    app.clearReceived()
    await page.goto(app.url)
    await app.waitForReceived('CLIENT->MAIN::update-host-config', undefined, 20_000)
    await app.logWatcherReady
    await expect.poll(() => app.registeredHotkeys().length).toBeGreaterThan(0)
    await page.waitForTimeout(2500)
    return s
  }
  await page.waitForTimeout(2500)
  await allShut(p)
  // A tool's first show fills in its settings: the folder goes in after that.
  const c = await p.flushed(), pob = c.widgets.find((w: any) => w.wmType === 'woke-pob-builds')
  pob.buildsDir = path.join(user, 'Documents', game === 2 ? 'Path of Building (PoE2)' : 'Path of Building', 'Builds')
  if (game === 2) pob.fieldsGame = 'poe2'
  app.sendToOverlay({ name: 'MAIN->CLIENT::config-changed', payload: { contents: JSON.stringify(c) } } as any)
  await page.waitForTimeout(500)
  return { p, s, ctx: { ...ctx, again }, shut: () => own.shut(), NotReached }
}

const AREAS = ['tool-windows', 'tool-windows-bare', 'tool-windows-poe1', 'tool-windows-decks', 'tool-windows-live', 'tool-windows-over']
const PARTS: Record<string, string[]> = {
  'tool-windows': ['other-tool-windows', 'regex-and-search-tools', 'save-from-poe-re', 'path-of-building-files', 'market', 'tool-data'],
  'tool-windows-bare': ['other-tool-windows/campaign'],
  'tool-windows-poe1': ['poe-1-tool-windows'],
  'tool-windows-decks': ['stacked-decks'],
  'tool-windows-live': ['alert-live-search'],
  'tool-windows-over': ['overlay-on-the-game']
}
for (const name of AREAS) {
  for (const id of PARTS[name]) {
    for (const game of [1, 2] as const) {
      if (game === 2 && /poe1|decks/.test(name)) continue
      if (only && only !== '1' && !only.split(',').includes(id)) continue
      const big = name === 'tool-windows-over'
      for (const broken of process.env.WOKE_PARTS_BREAK ? (BREAKS[id]?.split(',') ?? []) : [null]) {
        test.describe(() => {
        test.use(big ? { viewport: pageOf(BIG.w, BIG.h), deviceScaleFactor: 1.5 } : {})
        test(`PoE ${game}: ${id}${broken ? `, broken: ${broken}` : ''}`, async ({ overlay }) => {
          test.setTimeout(broken ? 900_000 : 400_000)
          const { default: areas } = await import(pathToFileURL(path.join(tools, 'parts/tool-windows.mjs')).href)
          const area = areas.find((a: any) => a.name === name), part = area.parts.find((x: any) => x.id === id)
          const { s, ctx, shut, NotReached } = await rig(overlay, area, game, broken)
          const checks: Array<{ name: string, ok: boolean, saw: string }> = []
          const shots: Array<Promise<void>> = []
          let left = ''
          const finds = {
            check: (what: string, ok: unknown, saw = '') => {
              checks.push({ name: what, ok: !!ok, saw: String(saw) })
              // What it looked like then, for whoever mends the part.
              if (!ok && !broken) shots.push(overlay.page.screenshot({ path: test.info().outputPath(`${what.replace(/\W+/g, '-').slice(0, 60)}.png`) }).then(() => {}, () => {}))
              return !!ok
            },
            unproven: (why: string) => { left = why }
          }
          let missed: string | null = null
          try { await part.run(s, finds, ctx) } catch (e) { if (!(e instanceof NotReached)) throw e; missed = (e as Error).message } finally { await Promise.all(shots); shut() }
          const wrong = checks.filter(c => !c.ok).map(c => `${c.name}: ${c.saw.slice(0, 400)}`)
          console.log(`${id}, PoE ${game}: ${checks.length} checks, ${wrong.length} wrong${missed ? `, NOT REACHED: ${missed}` : ''}${left ? `, unproven: ${left}` : ''}${broken ? '' : wrong.map(w => `\n  wrong: ${w}`).join('')}`)
          if (broken) {
            expect(wrong.length > 0 || missed !== null, 'the part passed though something was wrong').toBe(true)
            console.log(`  it says: ${(wrong[0] ?? missed ?? '').slice(0, 300)}`)
            overlay.errors.length = 0
            return
          }
          expect(missed).toBe(null)
          expect(wrong).toEqual([])
          expect(checks.length).toBeGreaterThan(1)
        })
        })
      }
    }
  }
}
