// How long today's loot filter window takes for each thing you do: when the
// screen shows it, when all it changes is done, and the longest the window
// stood still. spike/native/crates/look/examples/filter_speed.rs times the native
// one, with the same steps on the same prices.
import fs from 'fs'
import path from 'path'
import { test, expect, FIXTURES } from '../e2e/harness'
import { filterFolder, lootFilter, openEditor } from '../e2e/loot-filter-kit'
import { poe2League, routePoe2 } from '../e2e/poe2-world'

const QUIET = 700
type Act = { click?: string, set?: [string, string], key?: [string, string], wait?: string }

for (const game of ['poe1', 'poe2'] as const) {
  test(game, async ({ overlay, fakeApp }) => {
    test.setTimeout(400_000)
    const page = overlay.page
    if (game === 'poe1') {
      const saved = JSON.parse(fs.readFileSync(path.join(FIXTURES, 'drops/poe1-prices.json'), 'utf8'))
      const lists = new Map<string, any[]>() // eslint-disable-line @typescript-eslint/no-explicit-any
      for (const [type, name, variant, chaos] of saved.items) lists.set(type, [...lists.get(type) ?? [], { name, ...(variant ? { variant } : {}), chaos, graph: [0, 0, 0, 0, 0, 0, 0] }])
      const all = [...lists].map(([type, lines]) => ({ type, lines }))
      const money = (o: { type: string }) => o.type === 'Currency' || o.type === 'Fragment'
      await page.route('**/dense/overviews*', route => route.fulfill({ json: { currencyOverviews: all.filter(money), itemOverviews: all.filter(o => !money(o)) } }))
    } else await routePoe2(overlay)
    const folder = game === 'poe2' ? path.join(fakeApp.opts.userData, 'Documents', 'My Games', 'Path of Exile 2') : filterFolder()
    fs.mkdirSync(folder, { recursive: true })
    await overlay.boot({ ...(game === 'poe2' ? { game, patch: poe2League } : {}), widgets: [{ ...lootFilter(folder), presets: { currency: { on: true }, weights: { on: true } } }] })
    await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+Shift+F')
    await page.waitForTimeout(6000)

    await page.evaluate(() => {
      const w = window as any // eslint-disable-line @typescript-eslint/no-explicit-any
      w.__last = 0; w.__gap = 0; w.__n = 0
      new MutationObserver(() => { w.__last = performance.now(); w.__n++ }).observe(document.body, { subtree: true, childList: true, attributes: true, characterData: true })
      const ch = new MessageChannel()
      let t = performance.now()
      ch.port1.onmessage = () => { const now = performance.now(); w.__gap = Math.max(w.__gap, now - t); t = now; setTimeout(() => { ch.port2.postMessage(0) }, 1) }
      ch.port2.postMessage(0)
    })
    const cdp = await page.context().newCDPSession(page)
    await cdp.send('Performance.enable', { timeDomain: 'threadTicks' })
    // What the page's thread has worked so far, in ms.
    const worked = async () => (await cdp.send('Performance.getMetrics')).metrics.find(m => m.name === 'TaskDuration')!.value * 1000
    const say = (name: string, r: { shown: number, right: number, gap: number, work?: number }) => console.log(`${game.padEnd(5)} ${name.padEnd(34)} shown ${r.shown.toFixed(1).padStart(7)}  work ${(r.work ?? 0).toFixed(1).padStart(6)}  done ${r.right.toFixed(1).padStart(7)}  longest stop ${r.gap.toFixed(1).padStart(6)}`)
    const time = async (name: string, act: Act) => {
      await page.waitForTimeout(150)
      const from = await worked()
      const first = await page.evaluate(async ({ act }) => {
        const w = window as any // eslint-disable-line @typescript-eslint/no-explicit-any
        const frames = () => new Promise<void>(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve())))
        const all = [...document.querySelectorAll<HTMLElement>(act.click ?? act.set?.[0] ?? act.key?.[0] ?? 'nothing')].filter(e => e.getClientRects().length)
        const el = all[0]
        if (!el) return null
        w.__gap = 0; w.__last = 0
        const t = performance.now()
        if (act.click) el.click()
        if (act.set) {
          Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')!.set!.call(el, act.set[1])
          el.dispatchEvent(new Event('input', { bubbles: true })); el.dispatchEvent(new Event('change', { bubbles: true }))
        }
        if (act.key) el.dispatchEvent(new KeyboardEvent('keydown', { key: act.key[1], bubbles: true, cancelable: true }))
        await frames()
        return { t, shown: performance.now() - t }
      }, { act })
      const work = await worked() - from
      const r = first && await page.evaluate(async ({ t, shown, QUIET }) => {
        const w = window as any // eslint-disable-line @typescript-eslint/no-explicit-any
        for (;;) {
          await new Promise(resolve => setTimeout(resolve, 20))
          if (performance.now() - Math.max(w.__last, t) > QUIET) break
        }
        // Two frames after the last change, as for the first.
        return { shown, right: Math.max(shown, w.__last ? w.__last - t + 17 : 0), gap: w.__gap }
      }, { ...first, QUIET })
      if (r) say(name, { ...r, work })
      else console.log(`${game.padEnd(5)} ${name.padEnd(34)} not found`)
    }
    // Opening goes through the hotkey: from the press to the last change.
    const open = async (name: string) => {
      const t = await page.evaluate(() => { (window as any).__gap = 0; return performance.now() }) // eslint-disable-line @typescript-eslint/no-explicit-any
      await (name === 'open, first time' ? openEditor(overlay, fakeApp) : overlay.pressHotkey('Alt + Shift + F'))
      await expect(page.locator('[data-loot-class="currency"]')).toBeVisible({ timeout: 30_000 })
      const shown = await page.evaluate(t => performance.now() - t, t)
      const r = await page.evaluate(async ({ t, QUIET }) => {
        const w = window as any // eslint-disable-line @typescript-eslint/no-explicit-any
        while (performance.now() - w.__last < QUIET) await new Promise(resolve => setTimeout(resolve, 20))
        return { right: w.__last - t, gap: w.__gap }
      }, { t, QUIET })
      say(name, { shown, ...r })
    }
    await open('open, first time')
    // Escape ends the tour first, then the window; the hotkey works with the game in front.
    for (let i = 0; i < 3 && await page.locator('[data-loot-class="currency"]').isVisible(); i++) { await page.keyboard.press('Escape'); await page.waitForTimeout(400) }
    fakeApp.focusGame(true)
    await page.waitForTimeout(800)
    await open('open again')
    const cls = (id: string): Act => ({ click: `[data-loot-class="${id}"]` })
    await page.evaluate(() => { for (const t of document.querySelectorAll('[role=tab]')) t.setAttribute('data-speed-tab', t.textContent!.trim().replace(/\d+$/, '').trim()) })
    const tab = (name: string): Act => ({ click: `[data-speed-tab="${name}"]` })
    const strict = (n: number): Act => ({ set: ['input[aria-label="Strictness"]', String(n)] })
    await time('strictness, Loot › Currency', strict(3))
    await time('strictness again', strict(5))
    await time('strictness back', strict(1))
    await time('a price step', { key: ['[data-ruler-handle="2"]', 'ArrowRight'] })
    await page.locator('[data-ruler-handle="2"]').first().waitFor()
    await time('undo', { click: '[data-filter-undo]' })
    const pages: Array<[string, Act[]]> = [['Uniques', [tab('Loot'), cls('uniques')]], ['Cards', [cls('cards')]], ['Gems', [cls('gems')]], ['Always on', [cls('always')]], ['Levelling', [cls('levelling')]],
      ['Gear', [tab('Gear')]], ['Style', [tab('Style')]], ['Price updates', [tab('Price updates')]], ['Preview', [tab('Preview')]], ['Legend', [tab('Legend')]], ['History', [tab('History')]], ['Currency', [tab('Loot'), cls('currency')]]]
    for (const round of ['first', 'again']) {
      for (const [name, acts] of pages) {
        for (const a of acts) await time(`${name}, ${round}`, a)
      }
      await time(`Gear for ranks, ${round}`, tab('Gear'))
      await time(`Base ranks, ${round}`, { click: '[data-equip-class="ranks"]' })
    }
    const wheel = async (name: string) => {
      const r = await page.evaluate(async () => {
        const at = document.elementsFromPoint(960, 560).find(e => { let x: Element | null = e; while (x) { if (x.scrollHeight > x.clientHeight + 50 && /auto|scroll/.test(getComputedStyle(x).overflowY)) return true; x = x.parentElement } return false })
        let box: Element | null = at ?? null
        while (box && !(box.scrollHeight > box.clientHeight + 50 && /auto|scroll/.test(getComputedStyle(box).overflowY))) box = box.parentElement
        if (!box) return null
        const times: number[] = []
        const start = performance.now()
        for (let i = 0; i < 90; i++) {
          const t = performance.now()
          box.scrollTop += 100
          await new Promise<void>(resolve => requestAnimationFrame(() => resolve()))
          times.push(performance.now() - t)
        }
        times.sort((a, b) => a - b)
        return { all: performance.now() - start, mid: times[45], slow: times[85], worst: times[89], tall: box.scrollHeight }
      })
      console.log(`${game.padEnd(5)} scroll ${name.padEnd(27)} ${r ? `90 steps in ${r.all.toFixed(0)} ms, middle ${r.mid.toFixed(1)}, slow end ${r.slow.toFixed(1)}, worst ${r.worst.toFixed(1)}, ${r.tall} px` : 'nothing scrolls'}`)
    }
    await wheel('Base ranks')
    await time('strictness, Base ranks', strict(4))
    await time('Rares, again', { click: '[data-equip-class]' })
    await time('strictness, Rares', strict(2))
    await time('Loot', tab('Loot'))
    await time('Uniques', cls('uniques'))
    await wheel('Uniques')
    await time('strictness, Uniques', strict(3))
    await time('Currency', cls('currency'))
    for (const t of ['h', 'he', 'hea', 'head', '']) await time(`search "${t}"`, { set: ['input[placeholder^="Find any item"]', t] })
    await page.keyboard.press('Escape')
    const save = page.getByRole('button', { name: /^Save/ }).first()
    if (await save.count()) { await save.evaluate(e => { e.setAttribute('data-speed-save', '') }); await time('save', { click: '[data-speed-save]' }) }
    await page.waitForTimeout(3000)
    const files = fs.readdirSync(folder)
    console.log(`${game} files ${files.join(', ')} ${files.map(f => fs.statSync(path.join(folder, f)).size).join(' ')}`)
    await page.screenshot({ path: `/home/guy/work/rust/speed/today-${game}.png` })
  })
}
