// Today's toolbar help and pop-ups in the scenes `woke-look dock` draws, to lay
// beside the native ones: `sh rail.sh`, pictures in out/rail.
import fs from 'fs'
import path from 'path'
import { test } from './harness'
import type { Overlay } from './harness'

const out = path.join(process.env.WOKE_DOCK_OUT!, 'rail')
fs.mkdirSync(out, { recursive: true })
const TOOLS = ['market-tracker', 'boss-runs', 'map-mods', 'loot-filter']

for (const game of ['poe1', 'poe2'] as const) {
  const shot = (overlay: Overlay, name: string) => overlay.page.screenshot({ path: path.join(out, `${game}-${name}.png`) })
  const start = async (overlay: Overlay, more: { flat?: boolean, welcome?: any, news?: boolean } = {}) => {
    await overlay.boot({
      game,
      overlayActive: true,
      whatsNew: more.news === true,
      widgets: TOOLS.filter(t => game === 'poe1' || t !== 'boss-runs').map(t => ({ wmType: `woke-${t}`, wmWants: 'hide' })),
      patch: (c: any) => {
        const menu = c.widgets.find((w: any) => w.wmType === 'menu')
        const placed = c.widgets.filter((w: any) => TOOLS.some(t => w.wmType === `woke-${t}`)).map((w: any) => w.wmId)
        menu.pinned = [...menu.pinned ?? [], ...placed]
        menu.railFlat = more.flat
        if (more.welcome) c.woke.welcome = more.welcome
      }
    })
    await overlay.page.addStyleTag({ content: 'html, body { background: #30363c !important }' })
    await overlay.page.waitForTimeout(1200)
    // A new tool opens itself: shut again, so nothing is behind the pop-ups.
    await overlay.page.evaluate(() => {
      for (const b of document.querySelectorAll<HTMLElement>('[data-woke-frame] button[data-pin][class*="open"]')) b.click()
    })
    await overlay.page.waitForTimeout(600)
  }
  test(`${game} all tools and layout`, async ({ overlay }) => {
    await start(overlay, { news: true })
    const { page } = overlay
    const icon = (name: string) => overlay.widget('menu').getByRole('button', { name, exact: true })
    await icon('All tools').click()
    await page.waitForTimeout(400)
    await shot(overlay, 'tools')
    const box = page.getByRole('textbox', { name: 'Find a tool or an item, or paste an item' })
    for (const q of ['mage', 'orb', 'zzz']) {
      await box.fill(q)
      await page.waitForTimeout(500)
      await shot(overlay, `tools-${q}`)
    }
    await page.keyboard.press('Escape')
    await start(overlay)
    await overlay.widget('menu').locator('.w-surface').first().hover()
    await icon('Toolbar layout and size').click()
    await page.waitForTimeout(400)
    await shot(overlay, 'layout')
  })
  for (const flat of [false, true]) {
    test(`${game} first run${flat ? ' lying down' : ''}`, async ({ overlay }) => {
      const end = flat ? '-flat' : ''
      await start(overlay, { flat, welcome: { due: true, labelOpens: 3 } })
      await shot(overlay, `welcome${end}`)
      await start(overlay, { flat, welcome: { due: false, labelOpens: 3 } })
      await shot(overlay, `names${end}`)
    })
  }
}
