// The Jewel searcher (it was the Megalomaniac searcher): a tab per jewel.
// PoE 2: Megalomaniac and Pale Sovereign's Demand, whose tab lists the
// Affinities by tag with L / M / G boxes and searches trade2 with one count
// group per tier. PoE 1: Megalomaniac and Forbidden Flame and Flesh. Both:
// Rare jewels (WOKEPOET-1066), a weighted search built from jewel mods by tag.
import { test, expect } from './harness'
import { POE2_LEAGUE, catchOpens, poe2League, routePoe2 } from './poe2-world'

const SLOW = { timeout: 20_000 }

// A tag's icon is its passive art from the loaded game's tree (tag icons, Guy's pick B): the file it names loads.
async function expectTagArt (overlay: { page: import('@playwright/test').Page }, icon: import('@playwright/test').Locator, file: string) {
  await expect(icon).toHaveCSS('background-image', new RegExp(file.replace(/[/.]/g, '\\$&')))
  expect(await overlay.page.evaluate(async (u) => (await fetch(u)).ok, file)).toBe(true)
}

// A tag icon stays a circle wherever it sits (a group head's own rules once squashed it).
async function expectRound (icon: import('@playwright/test').Locator) {
  const b = await icon.boundingBox()
  expect(b && Math.abs(b.width - b.height) < 0.5 && b.width > 8).toBe(true)
}

test("PoE 2: the Pale Sovereign tab ticks Affinities by tier and searches one per tier", async ({ overlay }) => {
  await routePoe2(overlay)
  const opened = await catchOpens(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', patch: poe2League, overlayActive: true, widgets: [{ wmType: 'woke-megalo', wmWants: 'show' }] })
  // The config always has a Jewel searcher window too, so find the shown one by its tabs.
  const win = overlay.page.locator('[data-w-panel]').filter({ has: overlay.page.getByRole('tab', { name: 'Megalomaniac' }) })
  const tabs = win.getByRole('tablist')
  await expect(tabs.getByRole('tab')).toHaveText(['Megalomaniac', 'Pale Sovereign', 'Rare jewels'], SLOW)
  await tabs.getByRole('tab', { name: 'Pale Sovereign' }).click()

  const pale = win.locator('[data-qa="pale"]')
  await expect(pale.locator('[data-qa="pale-tag-Attack"]')).toBeVisible(SLOW)
  // Each tag its own PoE 2 passive icon: the four defences and Curse/Aura no longer share one.
  for (const [tag, file] of [['Armour', 'armour'], ['Evasion', 'evasion'], ['Energy Shield', 'energy-shield'], ['Resistance', 'resistance'], ['Curse', 'curse'], ['Aura', 'aura'], ['Fire', 'fire']]) {
    await expectTagArt(overlay, pale.locator(`[data-qa="pale-tag-${tag}"] [data-tag-icon]`), `/images/tag-icons/poe2/${file}.webp`)
  }
  await overlay.snap('jewel searcher pale tags poe2')
  await expect(pale.getByText('Pick a tag or search to see Affinities.')).toBeVisible()
  // The search box finds Affinities whatever tags are picked.
  await pale.locator('[data-qa="pale-search-box"] input').fill('ambush')
  await expect(pale.locator('[data-qa="pale-row"]', { has: overlay.page.getByText('Skulking', { exact: true }) })).toBeVisible()
  await pale.locator('[data-qa="pale-search-box"] input').fill('')
  await pale.locator('[data-qa="pale-tag-Attack"]').click()
  await pale.locator('[data-qa="pale-tag-Physical"]').click()
  const groups = pale.locator('[data-qa="pale-group"]')
  await expect(groups).toHaveCount(2)
  await expectRound(groups.first().locator('[data-tag-icon]').first())

  // Guy's copy: Moderate Crushing, Greater Assault; and Moderate Subdual as another option.
  const row = (name: string) => pale.locator('[data-qa="pale-row"]', { has: overlay.page.getByText(name, { exact: true }) })
  await row('Crushing').locator('[data-qa="pale-box-M"]').click()
  await row('Subdual').locator('[data-qa="pale-box-M"]').click()
  await row('Assault').locator('[data-qa="pale-box-G"]').click()
  await expect(row('Assault').locator('[data-qa="pale-box-L"]')).toHaveAttribute('aria-checked', 'false')
  await expect(pale.locator('[data-qa="pale-summary"]')).toHaveText('Jewels with Crushing or Subdual (Moderate) and Assault (Greater).')

  // A box's hover shows that tier's lines, as the game words them.
  await row('Crushing').locator('[data-qa="pale-box-M"]').hover()
  await expect(overlay.page.getByRole('tooltip')).toContainText('Moderate Crushing Affinity')
  await expect(overlay.page.getByRole('tooltip')).toContainText('12% increased Global Physical Damage')
  await overlay.snap('jewel searcher pale sovereign')

  // A name opens the row: each tier's lines, numbered by the Physical items that unlock them.
  await row('Crushing').locator('[data-qa="pale-open"]').click()
  await expect(row('Crushing').locator('[data-qa="pale-open"]')).toHaveAttribute('aria-expanded', 'true')
  const drill = pale.locator('[data-qa="pale-drill"]')
  await expect(drill).toHaveCount(1)
  const moderate = drill.locator('[data-qa="pale-drill-M"]')
  await expect(moderate.locator('[data-qa="pale-step"]')).toHaveCount(5)
  await expect(moderate.locator('[data-qa="pale-step-count"]')).toHaveText(['1', '2', '3', '4', '5'])
  await expect(moderate).toContainText('Physical items')
  await overlay.snap('jewel searcher pale sovereign drilldown')
  await row('Crushing').locator('[data-qa="pale-open"]').click()
  await expect(drill).toHaveCount(0)

  await pale.locator('[data-qa="pale-search"]').click()
  await expect.poll(opened).toHaveLength(1)
  const url = new URL((await opened())[0])
  expect(url.pathname).toBe(`/trade2/search/poe2/${encodeURIComponent(POE2_LEAGUE)}`)
  const q = JSON.parse(new URLSearchParams(url.search).get('q')!)
  expect(q.query.name).toBe("Pale Sovereign's Demand")
  // One count group per tier ticked: Moderate (2 ticks), Greater (1).
  expect(q.query.stats.map((g: { type: string, value: { min: number }, filters: unknown[] }) => [g.type, g.value.min, g.filters.length])).toEqual([['count', 1, 2], ['count', 1, 1]])
  expect(JSON.stringify(q.query.stats)).toMatch(/explicit\.stat_\d+\|\d+/)

  // Any N: one group.
  await pale.locator('[data-qa="pale-mode"]').getByRole('button', { name: 'Any' }).click()
  await expect(pale.locator('[data-qa="pale-summary"]')).toHaveText('Jewels with at least 2 of these 3 Affinities.')
})

test('PoE 1: the Jewel searcher has Megalomaniac and Forbidden Flame and Flesh, no Pale Sovereign', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ overlayActive: true, widgets: [{ wmType: 'woke-megalo', wmWants: 'show' }] })
  // The config always has a Jewel searcher window too, so find the shown one by its tabs.
  const win = overlay.page.locator('[data-w-panel]').filter({ has: overlay.page.getByRole('tab', { name: 'Megalomaniac' }) })
  const tabs = win.getByRole('tablist')
  await expect(tabs.getByRole('tab')).toHaveText(['Megalomaniac', 'Forbidden Flame and Flesh', 'Rare jewels', 'Timeless'], SLOW)
  await expect(win.locator('[data-qa="megalo"]')).toBeVisible()
  await tabs.getByRole('tab', { name: 'Forbidden Flame and Flesh' }).click()
  await expect(win.locator('[data-qa="forbidden"]')).toBeAttached(SLOW)
  // The window's one build strip, with Pick a class in its menu on this tab (jewel polish 6).
  await expect(win.locator('[data-qa="jewel-build-source"]')).toHaveText('PoB build')
  await win.locator('[data-qa="jewel-build-source"]').click()
  await overlay.page.getByRole('menuitemcheckbox', { name: /Pick a class/ }).click()
  await expect(win.locator('[data-qa="forbidden-class"]')).toBeVisible()
  await expect(win.locator('[data-qa="forbidden-row"]').first()).toBeVisible(SLOW)
  await expect(win.locator('[data-qa="megalo"]')).toHaveCount(0)
  await overlay.snap('jewel searcher poe1 forbidden tab')
})

// ---- Rare jewels (WOKEPOET-1066) ----
const rareRow = (rare: import('@playwright/test').Locator, text: RegExp) => rare.locator('[data-qa="rare-row"]').filter({ hasText: text }).first()

test('PoE 2: Rare jewels lights a tag, ticks Want and Must with a Min and a weight, saves and searches trade2', async ({ overlay }) => {
  await routePoe2(overlay)
  const opened = await catchOpens(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  // A Trade searches window, set up and hidden (a new one shows itself over the tabs): the bookmark saves into it.
  await overlay.boot({ game: 'poe2', patch: poe2League, overlayActive: true, widgets: [{ wmType: 'woke-megalo', wmWants: 'show' }, { wmType: 'woke-trade-searches', wmWants: 'hide', wmFlags: ['invisible-on-blur'], wmTitle: 'Trade searches', anchor: { pos: 'tl', x: 10, y: 12 }, enableHotkeys: false, entries: [] }] })
  const win = overlay.page.locator('[data-w-panel]').filter({ has: overlay.page.getByRole('tab', { name: 'Megalomaniac' }) })
  await win.getByRole('tablist').getByRole('tab', { name: 'Rare jewels' }).click()
  const rare = win.locator('[data-qa="rare"]')
  await expect(rare.locator('[data-qa="rare-grid"]')).toBeVisible(SLOW)
  // One column per jewel, with its item tooltip.
  await expect(rare.locator('[data-qa="rare-grid"] thead [data-item-tip]')).toHaveCount(3)

  await rare.locator('[data-qa="rare-tag-Critical"]').click()
  await expectTagArt(overlay, rare.locator('[data-qa="rare-tag-Critical"] [data-tag-icon]'), '/images/tag-icons/poe2/critical.webp')
  await expect(rare.locator('[data-qa="rare-tag-Critical"]')).toHaveAttribute('aria-pressed', 'true')
  const crit = rareRow(rare, /increased Critical Damage Bonus$/)
  await crit.locator('[data-qa="rare-tick"]').click()
  await crit.locator('[data-qa="rare-tick"]').click()
  await expect(crit).toHaveAttribute('data-state', 'must')
  await crit.locator('[data-qa="rare-min"]').fill('14')
  await crit.locator('[data-qa="rare-min"]').press('Tab')
  await rare.locator('[data-qa="rare-tag-Attack"]').click()
  const attack = rareRow(rare, /increased Attack Damage$/)
  await attack.locator('[data-qa="rare-weight"]').fill('2')
  await attack.locator('[data-qa="rare-weight"]').press('Tab')
  await expect(attack).toHaveAttribute('data-state', 'want')
  await expect(rare.locator('[data-qa="rare-summary"]')).toContainText('2 ticked')
  // The rule in one chip: the lock 1, then the rest (jewel polish 1).
  await expect(rare.locator('[data-qa="rare-rule"]')).toHaveText(/^1\s*\+/)
  // The rail counts the marked mods, in all and per tag; marked rows sit on top of their side.
  await expect(rare.locator('[data-qa="rare-marked"]')).toContainText('2 marked')
  await expect(rare.locator('[data-qa="rare-tag-Critical"] [data-qa="rare-tag-marked"]')).toHaveText('1')
  await expect(rare.locator('[data-qa="rare-row"][data-state="must"]').first()).toBeVisible()
  // Rows never move while the mouse is on the list; they pin once it leaves.
  await rare.locator('[data-qa="rare-grid"]').hover()
  await rare.locator('[data-qa="rare-marked"]').hover()
  const states = await rare.locator('[data-qa="rare-row"]').evaluateAll(rows => rows.map(r => r.getAttribute('data-state')))
  const firstOff = states.indexOf('off')
  expect(states.slice(firstOff).filter(x => x !== 'off').length <= 1).toBe(true)

  await crit.locator('td').nth(2).hover()
  await expect(overlay.page.getByRole('tooltip')).toContainText('Rolls on')
  await overlay.snap('jewel searcher rare jewels poe2')

  // One Saved button with the count badge; its menu saves, lists and loads (jewel polish 7).
  const savedBtn = win.locator('[data-qa="rare-saved"]')
  const savedMenu = overlay.page.locator('[data-qa="rare-saved-menu"]')
  await expect(win.locator('[data-qa="rare-saved-count"]')).toHaveCount(0)
  await savedBtn.click()
  await savedMenu.locator('[data-qa="rare-save-name"]').fill('Crit attack jewels')
  await savedMenu.locator('[data-qa="rare-save"]').click()
  await expect(win.locator('[data-qa="rare-saved-count"]')).toHaveText('1')
  await savedBtn.click()
  await expect(savedMenu.locator('[data-qa="rare-saved-item"]')).toHaveText(['Crit attack jewels'])
  await overlay.page.keyboard.press('Escape')
  await expect(savedMenu).toHaveCount(0)

  // Saving to Trade searches keeps the filter in the tab too; a later save can replace it.
  const saveBox = overlay.page.locator('form').filter({ hasText: 'Folder' })
  await rare.locator('[data-qa="rare-save-search"] button').click()
  await saveBox.locator('input').first().fill('Crit jewels v1')
  await saveBox.getByRole('button', { name: /^Save\b/ }).click()
  await expect(win.locator('[data-qa="rare-saved-count"]')).toHaveText('2')
  await savedBtn.click()
  await expect(savedMenu.locator('[data-qa="rare-saved-item"]')).toHaveText(['Crit attack jewels', 'Crit jewels v1'])
  // The bin removes one; the badge follows.
  await savedMenu.locator('[data-qa="rare-saved-item"]', { hasText: 'Crit attack jewels' }).locator('[data-qa="rare-saved-remove"]').click()
  await expect(win.locator('[data-qa="rare-saved-count"]')).toHaveText('1')
  await savedMenu.locator('[data-qa="rare-saved-item"]', { hasText: 'Crit jewels v1' }).click()
  await expect(savedMenu).toHaveCount(0)
  await attack.locator('[data-qa="rare-weight"]').fill('3')
  await attack.locator('[data-qa="rare-weight"]').press('Tab')
  await rare.locator('[data-qa="rare-save-search"] button').click()
  // The Replace list (ts-save: the game look, not the system dropdown).
  const replace = saveBox.locator('[data-qa="save-search-replace"]')
  const replaceList = saveBox.locator('[data-qa="save-search-replace-list"]')
  await replace.click()
  const v1 = replaceList.getByRole('option').filter({ hasText: 'Crit jewels v1' })
  await expect(v1).toHaveCount(1)
  await v1.click()
  await expect(saveBox.locator('input').first()).toHaveValue('Crit jewels v1')
  await expect(saveBox.locator('[data-qa="save-state"]')).toHaveAttribute('title', 'Saving replaces its search.')
  await saveBox.getByRole('button', { name: /^Save\b/ }).click()
  await rare.locator('[data-qa="rare-save-search"] button').click()
  await replace.click()
  await expect(replaceList.getByRole('option').filter({ hasText: 'Crit jewels v1' })).toHaveCount(1)
  await replace.click()
  await saveBox.getByRole('button', { name: /^Cancel/ }).click()
  await attack.locator('[data-qa="rare-weight"]').fill('2')
  await attack.locator('[data-qa="rare-weight"]').press('Tab')

  await rare.locator('[data-qa="rare-search"]').click()
  await expect.poll(opened).toHaveLength(1)
  const url = new URL((await opened())[0])
  expect(url.pathname).toBe(`/trade2/search/poe2/${encodeURIComponent(POE2_LEAGUE)}`)
  const q = JSON.parse(new URLSearchParams(url.search).get('q')!)
  expect(q.query.stats.map((g: { type: string }) => g.type)).toEqual(['and', 'weight'])
  expect(q.query.stats[0].filters[0].value).toEqual({ min: 14 })
  expect(q.query.stats[1].filters.map((f: { value: { weight: number } }) => f.value.weight)).toEqual([1, 2])
  expect(q.query.filters.type_filters.filters.category.option).toBe('jewel')
})

test('PoE 1: Rare jewels has Crimson, Viridian and Cobalt, and an Abyss pool that searches Abyss jewels', async ({ overlay }) => {
  const opened = await catchOpens(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ overlayActive: true, widgets: [{ wmType: 'woke-megalo', wmWants: 'show' }] })
  const win = overlay.page.locator('[data-w-panel]').filter({ has: overlay.page.getByRole('tab', { name: 'Megalomaniac' }) })
  await win.getByRole('tablist').getByRole('tab', { name: 'Rare jewels' }).click()
  const rare = win.locator('[data-qa="rare"]')
  await expect(rare.locator('[data-qa="rare-grid"]')).toBeVisible(SLOW)
  await expect(rare.locator('[data-qa="rare-grid"] thead [data-item-tip]')).toHaveCount(3)
  // The search looks through every mod, whatever tags are lit.
  await rare.locator('[data-qa="rare-search-mods"] input').fill('crit multi')
  await expect(rare.locator('[data-qa="rare-search-note"]')).toContainText('in every tag')
  await expect(rareRow(rare, /Global Critical Strike Multiplier$/)).toBeVisible()
  await rare.locator('[data-qa="rare-search-mods"] input').fill('')
  await rare.locator('[data-qa="rare-tag-Caster"]').click()
  await expectTagArt(overlay, rare.locator('[data-qa="rare-tag-Caster"] [data-tag-icon]'), '/images/tag-icons/poe1/caster.webp')
  await expectTagArt(overlay, rare.locator('[data-qa="rare-tag-Defence"] [data-tag-icon]'), '/images/tag-icons/poe1/defence.webp')
  await rareRow(rare, /^\(\d+-\d+\)% increased Spell Damage$/).locator('[data-qa="rare-tick"]').click()
  await expect(rare.locator('[data-qa="rare-summary"]')).toContainText('Cobalt Jewel only')
  await overlay.snap('jewel searcher rare jewels poe1')

  // Scrolled to the last mod: the top (pool, search box) and bottom (Search) stay on screen.
  await rare.locator('[data-qa="rare-tags-clear"]').click()
  await rare.locator('[data-qa="rare-row"]').last().scrollIntoViewIfNeeded()
  await expect(rare.locator('[data-qa="rare-search"]')).toBeInViewport()
  await expect(rare.locator('[data-qa="rare-search-mods"]')).toBeInViewport()
  await expect(win.locator('[data-qa="rare-pool"]')).toBeInViewport()
  await rare.locator('[data-qa="rare-tag-Caster"]').click()

  await win.locator('[data-qa="rare-pool"]').getByRole('button', { name: 'Abyss' }).click()
  await expect(rare.locator('[data-qa="rare-grid"] thead [data-item-tip]')).toHaveCount(4)
  await rare.locator('[data-qa="rare-tags-clear"]').click()
  await rareRow(rare, /to maximum Life$/).locator('[data-qa="rare-tick"]').click()
  await rare.locator('[data-qa="rare-search"]').click()
  await expect.poll(opened).toHaveLength(1)
  const url = new URL((await opened())[0])
  expect(url.pathname).toMatch(/^\/trade\/search\//)
  const q = JSON.parse(new URLSearchParams(url.search).get('q')!)
  expect(q.query.filters.type_filters.filters.category.option).toBe('jewel.abyss')
  expect(q.query.stats[0].type).toBe('weight')
})

// ---- Megalomaniac: tick a whole group (Guy's pick, 20 Dec: a player asked to
// "select all applicable" and search for 3) ----
for (const game of ['poe1', 'poe2'] as const) {
  test(`${game === 'poe2' ? 'PoE 2' : 'PoE 1'}: Megalomaniac's group box ticks every notable in a tag, and the Notables box every fit`, async ({ overlay }) => {
    if (game === 'poe2') await routePoe2(overlay)
    await overlay.page.setViewportSize({ width: 1920, height: 1080 })
    await overlay.boot({ ...(game === 'poe2' ? { game: 'poe2', patch: poe2League } : {}), overlayActive: true, widgets: [{ wmType: 'woke-megalo', wmWants: 'show' }] })
    const win = overlay.page.locator('[data-qa="megalo"]')
    await expect(win).toBeVisible(SLOW)
    // PoE 1 starts on PoB build, and there's none here: pick your tags yourself.
    if (game === 'poe1') {
      const panel = overlay.page.locator('[data-w-panel]').filter({ has: win })
      await panel.locator('[data-qa="jewel-build-source"]').click()
      await overlay.page.getByRole('menuitemcheckbox', { name: /Tags only/ }).click()
      await expect(panel.locator('[data-qa="jewel-build-source"]')).toHaveText('Tags only')
    }
    // No build: add one tag from the browser so a group shows.
    await win.locator('[data-qa="megalo-add-tags"]').click()
    await win.locator('[data-qa="megalo-browser"] [data-qa="jewel-tag-chip"][aria-pressed="false"]').first().click()
    await win.locator('[data-qa="megalo-add-tags"]').click()
    const group = win.locator('[data-qa="megalo-group"]').first()
    await expect(group).toBeVisible(SLOW)
    const rows = group.locator('[data-qa="megalo-notable"]')
    const box = group.locator('[data-qa="megalo-group-tick"]')
    const n = await rows.count()
    expect(n).toBeGreaterThan(1)

    // A fresh window may already tick the best fits: untick the group first.
    if (await box.getAttribute('aria-checked') !== 'false') {
      if (await box.getAttribute('aria-checked') === 'mixed') await box.click()
      await box.click()
    }
    await expect(box).toHaveAttribute('aria-checked', 'false')
    await expect(rows.and(overlay.page.locator('[data-state="off"]'))).toHaveCount(n)

    // One row ticked: the box is half-filled; one click ticks the rest.
    await rows.first().click()
    await expect(box).toHaveAttribute('aria-checked', 'mixed')
    await box.click()
    await expect(box).toHaveAttribute('aria-checked', 'true')
    await expect(rows.and(overlay.page.locator('[data-state="want"]'))).toHaveCount(n)
    await overlay.snap(`megalo group tick ${game}`)

    // A must-have stays when the group is unticked.
    await rows.first().click()
    await expect(rows.first()).toHaveAttribute('data-state', 'must')
    await box.click()
    await expect(rows.first()).toHaveAttribute('data-state', 'must')
    await expect(rows.and(overlay.page.locator('[data-state="off"]'))).toHaveCount(n - 1)
    await expect(box).toHaveAttribute('aria-checked', 'mixed')

    // The Notables box ticks every notable under your tags.
    const fits = win.locator('[data-qa="megalo-tick-fits"]')
    await fits.click()
    await expect(fits).toHaveAttribute('aria-checked', 'true')
    await expect(box).toHaveAttribute('aria-checked', 'true')
    await expect(win.locator('[data-qa="megalo-rule"]')).toBeVisible()
  })
}
