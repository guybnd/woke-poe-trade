// A second price check replaces the first item. Guy, 2026-12-19: The Taming
// (PoE 2) checked after The Searing Touch kept the staff's name, skill and
// mods, with only the base changed to Prismatic Ring.
import type { Page } from '@playwright/test'
import { test, expect } from './harness'

test.describe.configure({ mode: 'parallel' })

const TAMING_POE2 = `Item Class: Rings
Rarity: Unique
The Taming
Prismatic Ring
--------
Requires: Level 42
--------
Item Level: 74
--------
{ Implicit Modifier — Elemental, Fire, Cold, Lightning, Resistance }
+7(7-10)% to all Elemental Resistances
--------
{ Unique Modifier — Elemental, Fire, Cold, Lightning, Resistance }
+17(10-20)% to all Elemental Resistances
{ Unique Modifier — Elemental, Fire, Cold, Lightning }
19(10-20)% increased Damage for each type of Elemental Ailment on Enemy
{ Unique Modifier — Elemental }
Wind Skills which can be boosted by Elemental Ground Surfaces have:
31(25-50)% chance to count as being boosted by Ignited Ground,
46(25-50)% chance to count as being boosted by Shocked Ground,
45(25-50)% chance to count as being boosted by Chilled Ground
--------
"Moon after moon did Berek make fools
Of the great and Untamed Three
Until malice for a Brother
Slew the hatred of the Other
And Berek did hunt
Alone and free."
- Berek and the Untamed
`

const SEARING_TOUCH_POE2 = `Item Class: Staves
Rarity: Unique
The Searing Touch
Pyrophyte Staff
--------
Quality: +20% (augmented)
--------
Requires: Level 58, 133 Int
--------
Item Level: 75
--------
{ Implicit Modifier }
Grants Skill: Level 17 Solar Orb
--------
{ Unique Modifier — Damage, Elemental, Fire, Caster }
55(51-62)% more Spell Fire Damage
{ Unique Modifier — Caster, Speed }
15(10-20)% increased Cast Speed
--------
Burn away the wicked.
`

const LIMITS = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }
async function fakeTrade2 (page: Page) {
  await page.route('**/api/trade2/data/leagues', route => route.fulfill({ json: { result: [{ id: 'Standard', realm: 'poe2', text: 'Standard' }] } }))
  await page.route('**/api/trade2/search/**', route => route.fulfill({
    contentType: 'application/json', headers: LIMITS, body: JSON.stringify({ id: 'q', total: 0, result: [] })
  }))
}

test('PoE 2: The Taming after The Searing Touch shows The Taming', async ({ overlay }) => {
  await fakeTrade2(overlay.page)
  await overlay.boot({ game: 'poe2' })
  const panel = overlay.widget('price-check')
  await overlay.copyItem(SEARING_TOUCH_POE2)
  await expect(panel.getByText('The Searing Touch').first()).toBeVisible()
  await overlay.copyItem(TAMING_POE2)
  await expect(panel.getByText('The Taming').first()).toBeVisible()
  await expect(panel.getByText('The Searing Touch')).toHaveCount(0)
  await expect(panel).not.toContainText('Solar Orb')
  await overlay.snap('poe2 taming after searing touch')
})

test('PoE 2: The Taming on its own', async ({ overlay }) => {
  await fakeTrade2(overlay.page)
  await overlay.boot({ game: 'poe2' })
  const panel = overlay.widget('price-check')
  await overlay.copyItem(TAMING_POE2)
  await expect(panel.getByText('The Taming').first()).toBeVisible()
  await overlay.snap('poe2 taming')
})

test('PoE 1: a second unique replaces the first', async ({ overlay }) => {
  await overlay.boot()
  const panel = overlay.widget('price-check')
  await overlay.copyItem('items/unique-dawnbreaker.txt')
  await expect(panel.getByText('Dawnbreaker').first()).toBeVisible()
  await overlay.copyItem('items/unique-bubonic-trail.txt')
  await expect(panel.getByText('Bubonic Trail').first()).toBeVisible()
  await expect(panel.getByText('Dawnbreaker')).toHaveCount(0)
})
