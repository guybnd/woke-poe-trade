// A tool window's title row fits it at its first size: the name whole, and
// every button and key cap inside the window, with the longest keys set too.
// Both games.
import { test, expect } from './harness'
import { MODULES } from './woke-modules'
import { poe2League, routePoe2 } from './poe2-world'

const LONG = 'Ctrl + Shift + Alt + F12'
// The hotkeys that title rows show.
const SHOWN = ['hotkey', 'onceHotkey', 'stepHotkey', 'editorHotkey']

for (const game of ['poe1', 'poe2'] as const) {
  for (const keys of ['first', 'long'] as const) {
    test(`${game}: every tool's title row fits its window with its ${keys} keys`, async ({ overlay }) => {
      test.setTimeout(120_000)
      if (game === 'poe2') await routePoe2(overlay)
      const base = { game, overlayActive: true, ...game === 'poe2' ? { patch: poe2League } : {} }
      const types = [...new Set(MODULES.flatMap(m => m.widgetTypes))].filter(t => t.startsWith('woke-'))
      // Placed first, so each tool has its own settings; then opened with the keys.
      await overlay.boot({ ...base, widgets: types.map(wmType => ({ wmType })) })
      const placed = () => types.flatMap(t => overlay.savedWidget(t) ?? []).filter(w => !w.wmFlags.includes('uninitialized'))
      await expect.poll(async () => {
        await overlay.page.evaluate(() => { window.dispatchEvent(new Event('blur')) })
        return placed().length
      }, { timeout: 20_000 }).toBeGreaterThanOrEqual(game === 'poe2' ? 18 : 26)
      await overlay.boot({
        ...base,
        widgets: placed().map(w => ({ ...w, wmWants: 'show' as const, ...keys === 'long' ? Object.fromEntries(SHOWN.filter(k => k in w).map(k => [k, LONG])) : {} }))
      })
      const read = () => overlay.page.evaluate(() => [...document.querySelectorAll('[data-w-panel]')].flatMap(panel => {
        const head = panel.querySelector('[data-widget-drag]')
        const title = head?.querySelector('.w-trunc')
        if (!head || !title || !head.getClientRects().length) return []
        const words = document.createRange()
        words.selectNodeContents(title)
        const right = Math.max(...[...head.querySelectorAll(':not([aria-hidden])')].map(e => e.getBoundingClientRect()).filter(b => b.width).map(b => b.right))
        return [{
          name: title.textContent!.trim(),
          cut: Math.round(words.getBoundingClientRect().width - title.getBoundingClientRect().width),
          over: Math.round(right - panel.getBoundingClientRect().right)
        }]
      }))
      await expect.poll(async () => (await read()).length, { timeout: 20_000 }).toBeGreaterThanOrEqual(game === 'poe2' ? 12 : 23)
      expect((await read()).filter(r => r.cut > 1 || r.over > 0)).toEqual([])
    })
  }
}
