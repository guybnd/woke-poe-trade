// A price check roll box's wheel runs past the copy's own tier, up to the top
// of the mod's best tier (WOKEPOET-1039). It used to stop at the tier's top:
// a T2 life roll (160-174) couldn't wheel to a T1 search. Both games.
import { test, expect, fixtureText } from './harness'

test.describe.configure({ mode: 'parallel' })

// The Tooltip lines layout (PoE mode), and the window for every item.
const poe = (config: any) => {
  const pc = config.widgets.find((w: { wmType: string }) => w.wmType === 'price-check')
  pc.wokeWindowStyle = 'poe'
  pc.wokeNinjaInstant = false
}

const CASES = [
  { game: 'poe1' as const, item: 'items/rare-body-armour-tiers.txt', line: 'maximum Life' },
  // PoE 2: the armour rare whose Strength ladder the tidy spec opens, its Strength
  // rolled at tier 5 (17-20) so the best tier's top is above the copy's.
  { game: 'poe2' as const, item: fixtureText('poe2/ArmourHighValueRareItem.txt').replace(/\r\n/g, '\n').replace('{ Suffix Modifier "of the Titan" (Tier: 1) — Attribute }\n+32(31-33) to Strength', '{ Suffix Modifier "of the Wrestler" (Tier: 5) — Attribute }\n+19(17-20) to Strength'), line: 'Strength' }
]

for (const c of CASES) {
  test(`the roll wheel goes past the copy's tier (${c.game})`, async ({ overlay }) => {
    if (c.game === 'poe2') await overlay.page.route('**/api/trade2/data/leagues', route => route.fulfill({ json: { result: [{ id: 'Standard', realm: 'poe2', text: 'Standard' }] } }))
    await overlay.boot(c.game === 'poe2' ? { game: c.game, patch: poe } : { patch: poe })
    await overlay.copyItem(c.item)
    const win = overlay.page.locator('#price-window')
    // The mod as a row with roll boxes: a wanted mod comes picked, else pick its line.
    const either = win.locator(':is(.w-poe-row, .w-poe-line)', { hasText: c.line }).first()
    await expect(either).toBeVisible()
    if (await either.evaluate(el => el.classList.contains('w-poe-line'))) await either.click()
    const row = win.locator('.w-poe-row', { hasText: c.line }).first()
    const box = row.locator('input.w-roll-input').first()
    await expect(box).toBeVisible()

    const tierTop = Number(await box.getAttribute('max'))
    expect(tierTop).toBeGreaterThan(0)
    await box.fill(String(tierTop))
    await box.blur()

    // Over the box, the best tier's top loads; then the wheel steps past the old cap.
    await box.hover()
    await expect.poll(async () => Number(await box.getAttribute('max'))).toBeGreaterThan(tierTop)
    for (let i = 0; i < 3; i++) {
      await overlay.page.mouse.wheel(0, -100)
      await overlay.page.waitForTimeout(60)
    }
    await expect.poll(async () => Number(await box.inputValue())).toBeGreaterThan(tierTop)
  })
}
