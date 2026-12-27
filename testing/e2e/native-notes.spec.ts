// The native app takes the page off screen while no tool is open. A note made
// then, or still up, is shown by the app instead, and its Undo comes back.
import type { Page } from '@playwright/test'
import { test, expect } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

type Note = { n: number, text: string, undo: boolean, at?: number[], ms: number, age: number }
type Notes = { kind?: string, there: boolean, list: Note[] }
const hide = (page: Page, on: boolean) => page.evaluate((on) => {
  Object.defineProperty(document, 'hidden', { configurable: true, get: () => on })
  document.dispatchEvent(new Event('visibilitychange'))
}, on)

for (const game of ['poe1', 'poe2'] as const) {
  test(`a note goes to the app while the page is hidden, and its Undo works there (${game})`, async ({ overlay, fakeApp, page }) => {
    await page.addInitScript(() => { Object.assign((window as unknown as { chrome: object }).chrome ??= {}, (window as unknown as { chrome: { webview?: object } }).chrome.webview ? {} : { webview: {} }) })
    await page.setViewportSize({ width: 2560, height: 1440 })
    if (game === 'poe2') await routePoe2(overlay)
    await overlay.boot({
      overlayActive: true,
      game,
      patch: (c: Record<string, unknown>) => {
        if (game === 'poe2') poe2League(c as never)
        const all = c.widgets as Array<Record<string, unknown>>
        Object.assign(all.find(w => w.wmType === 'woke-regex-library')!, { wmWants: 'show', anchor: { pos: 'tl', x: 20, y: 12 } })
      }
    })
    const notes = () => fakeApp.received.filter(e => e.name === 'OVERLAY->MAIN::woke-dock').map(e => (e as unknown as { payload: Notes }).payload).filter(p => p.kind === 'notes')
    const panel = overlay.widget('woke-regex-library')
    const bar = panel.locator('[data-widget-drag]').first()
    const putAway = async () => {
      await bar.click({ button: 'right' })
      await page.getByRole('menu').getByRole('menuitem', { name: 'Hide window' }).click()
      await expect(panel).toBeHidden()
    }

    // None yet, said once: a page that starts again counts its notes from one.
    await expect.poll(notes).toEqual([{ kind: 'notes', there: true, list: [] }])
    // On screen the page shows it itself, and the app knows of it for Ctrl + Z.
    await putAway()
    await expect(page.getByText('Window hidden.')).toBeVisible()
    await expect.poll(() => notes().at(-1)).toMatchObject({ there: true, list: [{ undo: true }] })
    await hide(page, true)
    await expect.poll(() => notes().at(-1)?.there).toBe(false)
    const note = notes().at(-1)!.list[0]
    expect(note).toMatchObject({ undo: true, text: 'Window hidden. Open it again from its icon or All tools.' })
    expect(note.ms).toBeGreaterThan(5000)
    expect(note.ms).toBeLessThanOrEqual(10000)
    fakeApp.sendToOverlay({ name: 'MAIN->OVERLAY::woke-dock', payload: { do: 'note-undo', arg: String(note.n) } } as never)
    await expect(bar).toBeVisible()
    // Used: over in the app too, and not again.
    await expect.poll(() => notes().at(-1)).toMatchObject({ there: false, list: [] })

    // Back on screen, the page shows it again.
    await hide(page, false)
    await putAway()
    await hide(page, true)
    await expect.poll(() => notes().at(-1)).toMatchObject({ there: false, list: [{ undo: true }] })
    expect(notes().at(-1)!.list[0].n).toBeGreaterThan(note.n)
    await hide(page, false)
    await expect.poll(() => notes().at(-1)).toMatchObject({ there: true, list: [{ undo: true }] })
    await expect(page.getByText('Window hidden.')).toBeVisible()
  })
}
