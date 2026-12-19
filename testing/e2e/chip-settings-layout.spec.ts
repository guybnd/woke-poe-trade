// The dock card's "After a map" settings open as a menu from its cog (the card
// keeps its height); Settings › Sessions lays the same settings out as a grid.
import { test, expect } from './harness'

const SLOW = { timeout: 15_000 }
// The map plays from just before now: the app keeps the maps an earlier spec
// saved, and the session widget skips log lines older than the last one (see
// glance-bar-fields.spec.ts). Fixed old times left the dock with no session.
function logLines () {
  const start = Date.now() - 20_000
  const pad = (n: number) => String(n).padStart(2, '0')
  const t = (sec: number) => {
    const d = new Date(start + sec * 1000)
    return `${d.getFullYear()}/${pad(d.getMonth() + 1)}/${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}:${pad(d.getSeconds())} 3725546 1186a8a3`
  }
  return [
    `${t(0)} [DEBUG Client 25552] Generating level 60 area "HideoutArenaSearingExarch" with seed 1`,
    `${t(0)} [INFO Client 25552] : You have entered Searing Hideout.`,
    `${t(6)} [DEBUG Client 25552] Generating level 83 area "MapWorldsStrand" with seed 7`,
    `${t(6)} [INFO Client 25552] : You have entered Strand.`,
    `${t(16)} [DEBUG Client 25552] Generating level 60 area "HideoutArenaSearingExarch" with seed 1`,
    `${t(16)} [INFO Client 25552] : You have entered Searing Hideout.`
  ]
}

test('the dock card\'s cog opens the After a map settings as a menu, the card keeps its height', async ({ overlay }) => {
  await overlay.boot({
    patch: (c: { widgets: Array<{ wmType: string, glance?: boolean, chipPlace?: string }> }) => {
      const w = c.widgets.find(w => w.wmType === 'woke-session-story')!
      w.glance = true
      w.chipPlace = 'center'
    }
  })
  await overlay.log(logLines())
  await expect(overlay.dockIcon('session-story')).toBeVisible(SLOW)
  const gear = overlay.page.locator('[data-chip-gear-card]')
  await expect(async () => {
    await overlay.hoverDockIcon('session-story')
    await expect(gear).toBeVisible({ timeout: 1500 })
  }).toPass(SLOW)
  const card = gear.locator('xpath=ancestor::*[@data-w-popup][1]')
  const before = (await card.boundingBox())!.height
  await gear.click()
  // Pick s4 A: a menu beside the card, the same choices; the card doesn't grow.
  const menu = overlay.page.getByRole('menu')
  await expect(menu).toBeVisible()
  await expect(menu.locator('[data-menu-switch]').first()).toContainText('Middle')
  await expect(menu.getByRole('menuitem', { name: /Close key/ })).toBeVisible()
  await expect(menu.getByRole('menuitemcheckbox', { name: /Glance bar/ })).toBeVisible()
  await expect(card).toBeVisible()
  expect((await card.boundingBox())!.height).toBeCloseTo(before, 0)
  // The Goes away switch applies at once and the menu stays open.
  await menu.locator('[data-menu-switch]').nth(1).getByRole('menuitemradio', { name: '15 s' }).click()
  await expect(menu.locator('[data-menu-switch]').nth(1).getByRole('menuitemradio', { name: '15 s' })).toHaveAttribute('aria-checked', 'true')
  // The glance bar's fields, one step further.
  await menu.getByRole('menuitem', { name: /Glance bar fields/ }).click()
  await expect(menu.getByRole('menuitemcheckbox', { name: /Map time/ })).toBeVisible()
  await menu.screenshot({ path: test.info().outputPath('card-menu.png') })
})

test('Settings › Sessions lays the same settings out the same way', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot({
    patch: (c: { widgets: Array<{ wmType: string, glance?: boolean }> }) => {
      c.widgets.find(w => w.wmType === 'woke-session-story')!.glance = false
    }
  })
  await overlay.pressHotkey('Ctrl + Space')
  const panel = overlay.widget('woke-search')
  await panel.getByRole('textbox', { name: 'Search', exact: true }).fill('sessions')
  await panel.getByRole('button', { name: /\sSessions\s*Settings page$/ }).dblclick()
  const settings = overlay.widget('settings').locator('[data-chip-settings]')
  await expect(settings).toBeVisible()
  expect(await misfits(settings, '[data-chip-settings]')).toEqual([])
  // The glance bar's toggle sits as close under its label as every control.
  const gaps = await settings.evaluate((root) => [...root.children].map((el, i, all) => {
    const prev = all[i - 1]
    return prev?.classList.contains('w-dim') ? Math.round(el.getBoundingClientRect().top - prev.getBoundingClientRect().bottom) : null
  }).filter((g): g is number => g != null))
  expect(new Set(gaps).size).toBe(1)
  await settings.screenshot({ path: test.info().outputPath('settings.png') })
})

// What runs past the container's right edge, and labels that wrap.
async function misfits (settings: import('@playwright/test').Locator, container: string) {
  return settings.evaluate((root, container) => {
    const edge = root.closest(container)!.getBoundingClientRect().right + 0.5
    const out: string[] = []
    for (const el of [root, ...root.querySelectorAll<HTMLElement>('button, select, span, div')]) {
      const r = el.getBoundingClientRect()
      if (r.width && r.right > edge) out.push(`off the edge: ${el.textContent!.trim().slice(0, 30)}`)
    }
    for (const el of root.querySelectorAll<HTMLElement>(':scope > .w-dim')) {
      const lh = parseFloat(getComputedStyle(el).lineHeight) || 20
      if (el.getBoundingClientRect().height > lh * 1.5) out.push(`label wraps: ${el.textContent!.trim()}`)
    }
    return out
  }, container)
}
