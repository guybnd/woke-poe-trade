// The Regex library per game (TRD-3): in PoE 2 it shows a list of its own,
// PoE 2's starters only, and "Generate on poe2.re" opens PoE 2's site. A
// player who used it in PoE 2 before keeps their own strings; PoE 1's list
// and poe.re are as they were.
import { test, expect } from './harness'
import type { FakeApp, Overlay } from './harness'

type Entry = { name: string, text: string, category: string }
type Lib = { wmType: string, wmWants: string, entries: Entry[], poe2Starters?: boolean, poe2?: { entries: Entry[], starters?: boolean } }

const library = (c: { widgets: Lib[] }) => c.widgets.find(w => w.wmType === 'woke-regex-library')!

async function open (overlay: Overlay, game: 'poe1' | 'poe2', patch?: (lib: Lib) => void) {
  await overlay.boot({
    game,
    overlayActive: true,
    patch: c => {
      const lib = library(c)
      lib.wmWants = 'show'
      patch?.(lib)
    }
  })
  return overlay.widget('woke-regex-library')
}

// The site's window opens in the app (the fake app is Electron): its title and page.
async function expectSite (overlay: Overlay, title: string, url: string) {
  const win = overlay.widget('woke-poe-re')
  await expect(win.locator('webview')).toHaveAttribute('src', url, { timeout: 10_000 })
  await expect(win.getByText(title, { exact: true }).first()).toBeVisible()
  await expect(win.locator('[data-qa="poe-re-save"]')).toHaveAttribute('title', `Save the string ${title} has built to your Regex library`)
}

async function savedLibrary (fakeApp: FakeApp): Promise<Lib> {
  const saved = await fakeApp.waitForReceived('CLIENT->MAIN::save-config')
  return library(JSON.parse(saved.contents as string))
}

test('PoE 2: the library lists PoE 2\'s strings only, and Generate opens poe2.re', async ({ overlay, fakeApp }) => {
  const lib = await open(overlay, 'poe2')
  await expect(lib.getByText('Tier 15-16', { exact: true })).toBeVisible({ timeout: 10_000 })
  await expect(lib.getByText('All runes', { exact: true })).toBeVisible()
  // PoE 1's starters aren't in PoE 2's list.
  for (const name of ['No reflect', 'No reflect, no regen', 'Atlas Drops 80%+', 'Chaos recipe (ilvl 60-74)', '20% quality']) {
    await expect(lib.getByText(name, { exact: true })).toHaveCount(0)
  }
  const gen = lib.locator('[data-qa="regex-poe-re"]')
  await expect(gen).toHaveText('Generate on poe2.re')
  await expect(gen).toHaveAttribute('title', /poe2\.re/)
  await overlay.snap('PoE 2 regex library')
  // PoE 2's deeper folders and long strings fit the panel's width (the
  // layout gate checks this on Linux only; this measures it everywhere).
  const wide = await lib.locator('.w-surface').first().evaluate((panel) => {
    const right = panel.getBoundingClientRect().right
    const out = [...panel.querySelectorAll<HTMLElement>('*')]
      .filter(el => el.getBoundingClientRect().right > right + 0.5 && (el.textContent ?? '').trim())
      .map(el => `${el.tagName}.${String(el.className)} ${Math.round(el.getBoundingClientRect().right - right)}px: ${(el.textContent ?? '').slice(0, 40)}`)
    return out.slice(0, 12)
  })
  expect(wide, 'text past the panel edge').toEqual([])
  // Its own list is saved; PoE 1's keeps its starters. An edit saves the
  // config: PoE 2's list holds it, PoE 1's doesn't.
  fakeApp.clearReceived()
  const row = lib.locator('div', { has: overlay.page.getByText('Tier 15-16', { exact: true }) }).last()
  await row.hover()
  await row.locator('[data-qa="regex-edit"]').click()
  const form = lib.locator('[data-qa="regex-entry-form"]')
  await form.locator('[data-qa="regex-name"] input').fill('Top waystones')
  await form.locator('[data-qa="regex-name"] input').press('Enter')
  const saved = await savedLibrary(fakeApp)
  expect(saved.poe2?.entries.some(e => e.name === 'Top waystones')).toBe(true)
  expect(saved.entries.some(e => e.name === 'Top waystones')).toBe(false)
  expect(saved.poe2?.starters).toBe(true)
  expect(saved.poe2?.entries.some(e => e.name === 'No reflect')).toBe(false)
  expect(saved.entries.some(e => e.name === 'No reflect')).toBe(true)
  expect(saved.entries.some(e => e.category.startsWith('PoE 2/'))).toBe(false)
  // Generate opens poe2.re.
  await gen.click()
  await expectSite(overlay, 'poe2.re', 'https://poe2.re/waystone')
  await overlay.snap('poe2.re window')
})

test('PoE 2: a player who used the library in PoE 2 before keeps their own strings', async ({ overlay }) => {
  const lib = await open(overlay, 'poe2', l => {
    // Before: PoE 2's starters and their own strings in the one shared list.
    l.poe2Starters = true
    l.entries = [
      ...l.entries,
      { id: 100, name: 'Tier 15-16', text: '"tier 1[56]"', category: 'PoE 2/Waystones', tags: [], notes: '', hotkey: null } as unknown as Entry,
      { id: 101, name: 'Kalguuran logbooks', text: '"kalguur"', category: 'Logbooks', tags: [], notes: '', hotkey: null } as unknown as Entry
    ]
  })
  await expect(lib.getByText('Kalguuran logbooks', { exact: true })).toBeVisible({ timeout: 10_000 })
  await expect(lib.getByText('Tier 15-16', { exact: true })).toBeVisible()
  await expect(lib.getByText('No reflect', { exact: true })).toHaveCount(0)
  await overlay.snap('PoE 2 regex library, strings kept')
})

test('PoE 1: the library and poe.re are as before', async ({ overlay }) => {
  const lib = await open(overlay, 'poe1')
  await expect(lib.getByText('No reflect', { exact: true })).toBeVisible({ timeout: 10_000 })
  await expect(lib.getByText('Atlas Drops 80%+', { exact: true })).toBeVisible()
  await expect(lib.getByText('Tier 15-16', { exact: true })).toHaveCount(0)
  const gen = lib.locator('[data-qa="regex-poe-re"]')
  await expect(gen).toHaveText('Generate on poe.re')
  await overlay.snap('PoE 1 regex library')
  await gen.click()
  await expectSite(overlay, 'poe.re', 'https://poe.re/')
})
