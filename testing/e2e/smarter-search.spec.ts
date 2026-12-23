// Smarter searching (Guy's picks, 21 Dec) in both games: Add a mod's list
// before anything is typed, a PoE 2 tablet's Uses box, affix names and max
// level in Ctrl+Space, and Trade searches' ready-made Levelling folder.
import path from 'path'
import { test, expect, pressSearch, FIXTURES } from './harness'
import type { Overlay } from './harness'
import { poe2Item, routePoe2 } from './poe2-world'

test.describe.configure({ mode: 'parallel' })

const build = (game: 'poe1' | 'poe2') => ({
  wmType: 'woke-pob-builds',
  wmWants: 'hide' as const,
  wmFlags: ['invisible-on-blur'],
  anchor: { pos: 'tl', x: 5, y: 12 },
  buildsDir: path.join(FIXTURES, game === 'poe2' ? 'pob-poe2' : 'pob'),
  pobExe: '',
  pinned: [],
  activeBuild: game === 'poe2' ? 'Flameblast Gemling.xml' : 'Showcase.xml',
  followChars: {},
  ...game === 'poe2' ? { fieldsGame: 'poe2' } : {}
})

for (const game of ['poe1', 'poe2'] as const) {
  for (const withBuild of [true, false]) {
    test(`${game}: Add a mod opens with ${withBuild ? "the build's stats first, marked" : 'ones like the picks and popular ones'}`, async ({ overlay }) => {
      const trade = game === 'poe2' ? await routePoe2(overlay) : null
      await overlay.page.setViewportSize({ width: 1920, height: 1080 })
      await overlay.boot({ game, widgets: withBuild ? [build(game)] : [] })
      await overlay.copyItem(game === 'poe2' ? poe2Item('RareRingResLife') : 'items/rare-ring.txt')
      const panel = overlay.widget('price-check')
      const box = panel.getByRole('combobox', { name: 'Add a mod to search for' })
      await expect(box).toBeVisible({ timeout: 15_000 })
      const before = trade?.searches.length
      await box.click()
      const head = panel.locator('[data-add-from]')
      await expect(head.first()).toHaveText(withBuild ? 'Your build' : /Like your picks|Popular/, { timeout: 15_000 })
      const options = panel.getByRole('option')
      expect(await options.count()).toBeGreaterThan(2)
      if (withBuild) await expect(options.first().locator('[title="In your build"]')).toBeVisible()
      else await expect(panel.locator('[title="In your build"]')).toHaveCount(0)
      // Nothing picked until an arrow: Enter in the empty box adds nothing.
      await expect(panel.locator('[role="option"][aria-selected="true"]')).toHaveCount(0)
      await overlay.snap(`${game} add a mod ${withBuild ? 'build' : 'popular'}`)
      await box.press('Enter')
      await expect(panel.locator('[data-added-mod]')).toHaveCount(0)
      const first = (await options.first().innerText()).split('\n')[0].trim()
      await box.press('ArrowDown')
      await box.press('Enter')
      await expect(panel.locator('[data-added-mod]')).toHaveCount(1)
      await expect(panel.locator('[data-added-mod]')).toContainText(first.replace(/^[+#%\s]+/, '').slice(0, 12))
      expect(trade?.searches.length).toBe(before)
      // Esc puts the list away and leaves the price check open.
      await box.click()
      await expect(options.first()).toBeVisible()
      await box.press('Escape')
      await expect(options).toHaveCount(0)
      await expect(box).toBeVisible()
    })
  }
}

test('PoE 2 tablet: its uses are a box beside the level, searched from the start', async ({ overlay }) => {
  const trade = await routePoe2(overlay, { listings: [{ amount: 2, currency: 'exalted' }] })
  await overlay.boot({ game: 'poe2' })
  await overlay.copyItem(poe2Item('TabletMagic'))
  const panel = overlay.widget('price-check')
  const uses = panel.locator('[data-uses-box]')
  await expect(uses).toBeVisible({ timeout: 15_000 })
  const input = uses.locator('input')
  const own = Number(await input.inputValue())
  expect(own).toBeGreaterThan(0)
  const asked = () => JSON.stringify(trade.searches.at(-1)?.body.query.stats.flatMap((g: any) => g.filters).filter((f: any) => !f.disabled))
  if (!trade.searches.length) await pressSearch(panel)
  await expect.poll(asked).toContain(`"min":${own}`)
  await overlay.snap('poe2 tablet uses box')
  const n = trade.searches.length
  await input.fill('3')
  await pressSearch(panel)
  await expect.poll(() => trade.searches.length).toBeGreaterThan(n)
  expect(asked()).toContain('"min":3')
})

async function palette (overlay: Overlay, game: 'poe1' | 'poe2') {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game, widgets: [] })
  const panel = overlay.widget('woke-search')
  const box = panel.getByRole('textbox', { name: 'Search', exact: true })
  await expect(async () => {
    if (!await box.isVisible()) await overlay.pressHotkey('Ctrl + Space')
    await expect(box).toBeFocused({ timeout: 1000 })
  }).toPass({ timeout: 15_000 })
  const show = async (query: string, heading: string) => {
    await box.fill(query)
    await expect(panel.getByText(heading, { exact: true }).first()).toBeVisible({ timeout: 20_000 })
    await overlay.snap(`${game} ${query}`)
  }
  return { panel, box, show }
}

test('PoE 1: affix names on a base, and the Max level box', async ({ overlay }) => {
  const { panel, box, show } = await palette(overlay, 'poe1')
  await show("Dictator's Siege Axe", "Dictator's Siege Axe")
  await show('dictater longsword', "Dictator's Longsword")
  await show('dictator bow', "Dictator's bows")
  await show('trade boots 20 ms', 'Search trade: Boots')
  const field = panel.locator('[data-card-field="Max level"] input')
  await field.fill('30')
  await field.press('Enter')
  await expect(box).toHaveValue('trade boots 20 ms max level 30')
  await expect(panel.getByText('1 stat filter · up to level 30').first()).toBeVisible()
  await expect(field).toHaveValue('30')
  await overlay.snap('poe1 max level box')
  await field.fill('')
  await field.press('Enter')
  await expect(box).toHaveValue('trade boots 20 ms')
  // Enter gives the keyboard back to the search box.
  await expect(box).toBeFocused()
  // The second of two cards stays picked when its own box changes.
  await show('dictator axe', "Dictator's two-handed axes")
  const picked = panel.locator('[data-selected]')
  await expect(async () => {
    await box.press('ArrowDown')
    await expect(picked).toContainText("Dictator's two-handed axes", { timeout: 300 })
  }).toPass({ timeout: 10_000 })
  await field.fill('60')
  await field.press('Enter')
  await expect(box).toHaveValue('dictator axe max level 60')
  await expect(picked).toContainText("Dictator's two-handed axes")
})

test('PoE 2: affix names, max level and a tablet with uses left', async ({ overlay }) => {
  const { panel, box, show } = await palette(overlay, 'poe2')
  await show('merciless siege crossbow', 'Merciless Siege Crossbow')
  await show('dictator bow', "Dictator's bows")
  await show('trade boots 20 ms max level 30', 'Search trade: Boots')
  await show('breach precursor tablet', 'Search trade: Breach Tablet')
  const field = panel.locator('[data-card-field="Uses left"] input')
  await field.fill('10')
  await field.press('Enter')
  await expect(box).toHaveValue('breach precursor tablet 10 uses')
  await expect(panel.getByText('10+ uses left').first()).toBeVisible()
  await overlay.snap('poe2 tablet uses in search')
})

for (const game of ['poe1', 'poe2'] as const) {
  const seed = (more: Record<string, unknown>) => ({ wmType: 'woke-trade-searches', wmWants: 'show' as const, wmFlags: [], wmTitle: 'Trade searches', enableHotkeys: false, anchor: { pos: 'tl', x: 20, y: 12 }, ...more })
  const list = (overlay: Overlay) => {
    const w = overlay.savedWidget('woke-trade-searches')
    return game === 'poe2' ? w?.poe2 : w
  }

  test(`${game}: an empty Trade searches starts with the Levelling folder`, async ({ overlay }) => {
    await overlay.boot({ game, overlayActive: true, widgets: [seed({ entries: [], levelling: undefined })] })
    const w = overlay.widget('woke-trade-searches')
    const row = (key: string) => w.locator(`[data-row="f:${key}"]`)
    for (const f of ['Levelling', 'Levelling/Level 30', 'Levelling/Level 60', 'Levelling/Uniques']) await expect(row(f)).toBeVisible({ timeout: 15_000 })
    await expect(w.getByText('Rings: life and resistances').first()).toBeVisible()
    await expect(w.locator('[data-league-chip]')).toHaveCount(0)
    await overlay.snap(`${game} levelling folder`)
    await expect.poll(() => list(overlay)?.levelling).toBe(true)
    expect(list(overlay).entries.every((e: { url: string }) => e.url.includes(game === 'poe2' ? '/trade2/search/poe2/' : '/trade/search/'))).toBe(true)
  })

  test(`${game}: a list with searches gets the folder last and folded`, async ({ overlay }) => {
    const entries = [{ id: 1, name: 'My boots', url: game === 'poe2' ? 'https://www.pathofexile.com/trade2/search/poe2/Standard/a' : 'https://www.pathofexile.com/trade/search/Standard/a', category: 'Boots to flip', tags: [], notes: '', hotkeyOverlay: null, hotkeyExternal: null }]
    await overlay.boot({ game, overlayActive: true, widgets: [seed(game === 'poe2' ? { entries: [], levelling: true, poe2: { entries } } : { entries, levelling: undefined })] })
    const w = overlay.widget('woke-trade-searches')
    const folder = w.locator('[data-row="f:Levelling"]')
    await expect(folder).toBeVisible({ timeout: 15_000 })
    await expect(folder).toHaveAttribute('aria-expanded', 'false')
    await expect(w.getByText('My boots')).toBeVisible()
    const keys = await w.locator('[data-row^="f:"]').evaluateAll(els => els.map(e => (e as HTMLElement).dataset.row))
    expect(keys).toEqual(['f:Boots to flip', 'f:Levelling'])
    await overlay.snap(`${game} levelling folder folded`)
  })
}
