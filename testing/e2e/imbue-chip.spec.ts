// Imbue it? on a skill gem's name row (PoE 1): which Soul Core pays on this
// gem, from poe.ninja's imbued gem prices, with the cores and best rolls on
// hover. PoE 2 has no imbuing: no chip there.
import fs from 'node:fs'
import { fileURLToPath } from 'node:url'
import path from 'node:path'
import type { Page } from '@playwright/test'
import { test, expect, fixtureText } from './harness'
import { poe2Item, poe2League, routePoe2 } from './poe2-world'

const CYCLONE = `Item Class: Skill Gems
Rarity: Gem
Cyclone
--------
Attack, AoE, Movement, Melee, Channelling, Physical
Level: 20 (Max)
Cost: 7 Mana
Attack Speed: 400% of base
Attack Damage: 77% of base
Quality: +20% (augmented)
--------
Requirements:
Level: 70
Str: 98
Dex: 155
--------
Channel this skill to move towards a targeted location while spinning, building up stages while attacking enemies in an area around you.
--------
Experience: 1/1
--------
Place into an item socket of the right colour to gain this skill. Right click to remove from a socket.`

// Real poe.ninja rows on 2026-12-05 (Covens): the cores, a clean 20/20
// Cyclone, and Cyclone's imbued gems (renderer/test/woke/fixtures).
const CORES: Array<[string, number]> = [['Soul Core of Instability', 987.3], ['Soul Core of Might', 3678], ['Soul Core of Finesse', 3048], ['Soul Core of Intellect', 2969]]
const IMBUED = JSON.parse(fs.readFileSync(path.join(path.dirname(fileURLToPath(import.meta.url)), '../../renderer/test/woke/fixtures/ninja-imbued-cyclone-clarity.json'), 'utf8')).lines

const windowOnly = (config: any) => { // eslint-disable-line @typescript-eslint/no-explicit-any
  config.widgets.find((w: { wmType: string }) => w.wmType === 'price-check').wokeNinjaInstant = false
}

async function fakeNinja (page: Page, { cleanGem = true } = {}) {
  const asked = { imbued: 0 }
  await page.route('**/dense/overviews**', (route) => {
    const data = JSON.parse(fixtureText('http/poe.ninja/poe1/api/economy/current/dense/overviews.json'))
    const currency = data.currencyOverviews.find((o: { type: string }) => o.type === 'Currency')
    currency.lines.push(...CORES.map(([name, chaos]) => ({ name, chaos, graph: [0, 0, 0, 0, 0, 0, 0] })))
    const gems = data.itemOverviews.find((o: { type: string }) => o.type === 'SkillGem')
    gems.lines = gems.lines.filter((l: { name: string }) => l.name !== 'Cyclone')
    if (cleanGem) gems.lines.push({ name: 'Cyclone', variant: '20/20', chaos: 127, graph: [0, 0, 0, 0, 0, 0, 0] })
    return route.fulfill({ contentType: 'application/json', body: JSON.stringify(data) })
  })
  await page.route('**/poe.ninja/poe1/api/economy/stash/current/item/overview?*type=ImbuedGem*', (route) => {
    asked.imbued++
    return route.fulfill({ contentType: 'application/json', body: JSON.stringify({ lines: IMBUED }) })
  })
  return asked
}

test('a clean skill gem shows which Soul Core pays on it, with the cores and best rolls on hover', async ({ overlay }) => {
  const asked = await fakeNinja(overlay.page)
  await overlay.boot({ patch: windowOnly })
  await overlay.copyItem(CYCLONE)
  const panel = overlay.widget('price-check')
  const chip = panel.locator('[data-imbue-chip]')
  // Instability (5.5 div) pays on Cyclone today; the colour cores lose.
  await expect(chip).toContainText('Imbue Instability +')
  await expect(chip).toContainText('%')
  await chip.hover()
  const card = overlay.page.locator('[data-imbue-card]')
  await expect(card).toContainText('Imbue it?')
  await expect(card.locator('[data-imbue-core]')).toHaveCount(4)
  await expect(card.locator('[data-imbue-core="instability"]')).toContainText('13%')
  await expect(card.locator('[data-imbue-core="might"]')).toContainText('30%')
  // Best roll first; Endurance Charge on Melee Stun's 2 joke listings don't count.
  await expect(card.locator('[data-imbue-roll]').first()).toContainText('Fortify')
  await expect(card).toContainText('community estimate')
  await overlay.snap('imbue-card')
  await overlay.page.mouse.move(0, 0)
  await expect(card).toHaveCount(0)
  // A second gem check reads the same hour's prices.
  await overlay.copyItem(CYCLONE)
  await expect(chip).toBeVisible()
  expect(asked.imbued).toBe(1)
})

test('a corrupted gem has no imbue chip', async ({ overlay }) => {
  await fakeNinja(overlay.page)
  await overlay.boot({ patch: windowOnly })
  await overlay.copyItem(`${CYCLONE}\n--------\nCorrupted`)
  const panel = overlay.widget('price-check')
  await expect(panel).toContainText('Cyclone')
  // The same gem clean shows the chip in this time (test above).
  await overlay.page.waitForTimeout(1000)
  await expect(panel.locator('[data-imbue-chip]')).toHaveCount(0)
})

test('PoE 2: a skill gem gets no imbue chip and never asks for imbued prices', async ({ overlay }) => {
  const asked = await fakeNinja(overlay.page)
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: (c: any) => { poe2League(c); windowOnly(c) } }) // eslint-disable-line @typescript-eslint/no-explicit-any
  await expect(async () => {
    await overlay.copyItem(poe2Item('SkillGemSockets'))
    await expect(overlay.widget('price-check')).toContainText('Spark', { timeout: 1500 })
  }).toPass({ timeout: 30_000 })
  await overlay.page.waitForTimeout(500)
  await expect(overlay.widget('price-check').locator('[data-imbue-chip]')).toHaveCount(0)
  expect(asked.imbued).toBe(0)
})

test('the quick price card shows the Soul Core chip on a clean skill gem', async ({ overlay }) => {
  await fakeNinja(overlay.page)
  await overlay.boot()
  await overlay.copyItem(CYCLONE)
  const card = overlay.page.getByTestId('instant-ninja-card')
  const chip = card.locator('[data-imbue-chip]')
  await expect(chip).toContainText('Imbue Instability +')
  await overlay.snap('imbue-instant-card')
  await chip.hover()
  await expect(overlay.page.locator('[data-imbue-card] [data-imbue-core]')).toHaveCount(4)
})

test('Soul cores: skill gems ranked by what each core pays, rolls on a click', async ({ overlay }) => {
  const asked = await fakeNinja(overlay.page)
  await overlay.boot({ overlayActive: true, widgets: [{ wmType: 'woke-soul-cores', wmWants: 'show' }] })
  const panel = overlay.widget('woke-soul-cores')
  const rows = panel.locator('[data-soul-row]')
  // Only Cyclone has imbued prices here: it pays with Instability and heads the list.
  await expect(rows.first()).toHaveAttribute('data-soul-row', 'Cyclone', { timeout: 15000 })
  await expect(rows.first()).toContainText('13%')
  await expect(panel.locator('[data-soul-count]')).toBeVisible()
  await expect(panel).toContainText('1 pay')
  await rows.first().click()
  await expect(panel.locator('[data-soul-roll]').first()).toContainText('Fortify')
  await expect(panel.locator('[data-soul-bad]')).toContainText('12 bad')
  await overlay.snap('soul-cores-instability')
  // Might: Cyclone rolls only red supports and 12 bad ones; it loses there.
  await panel.locator('[data-soul-core="might"]').click()
  const cyclone = panel.locator('[data-soul-row="Cyclone"]')
  await expect(cyclone).toContainText('30%')
  await expect(cyclone.locator('.w-down')).toBeVisible()
  await panel.locator('[data-soul-pays-only]').click()
  await expect(rows).toHaveCount(0)
  await expect(panel).toContainText('No skill gem matches')
  expect(asked.imbued).toBe(1)
})

test('with no clean gem price the chip shows no profit, never one that leaves the gem out', async ({ overlay }) => {
  await fakeNinja(overlay.page, { cleanGem: false })
  await overlay.boot({ patch: windowOnly })
  await overlay.copyItem(CYCLONE)
  const chip = overlay.widget('price-check').locator('[data-imbue-chip]')
  await expect(chip).toContainText('Imbue Instability ?')
  await expect(chip).not.toContainText('%')
})

test('a gem under level 20 has no imbue chip and asks for nothing', async ({ overlay }) => {
  const asked = await fakeNinja(overlay.page)
  await overlay.boot({ patch: windowOnly })
  await overlay.copyItem(CYCLONE.replace('Level: 20 (Max)', 'Level: 12'))
  await expect(overlay.widget('price-check')).toContainText('Cyclone')
  await overlay.page.waitForTimeout(1000)
  await expect(overlay.widget('price-check').locator('[data-imbue-chip]')).toHaveCount(0)
  expect(asked.imbued).toBe(0)
})
