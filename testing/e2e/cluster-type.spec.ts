// A cluster jewel's title picks another size and type to search (WOKEPOET-366).
// Picking never searches; Search does, once.
import { test, expect, fixtureText } from './harness'
import { poe2League, poe2Item, routePoe2 } from './poe2-world'

const LIMITS = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }

for (const style of ['rows', 'poe'] as const) {
test(`a cluster jewel title picks a size and type, typed or clicked, and only Search searches (${style})`, async ({ overlay }) => {
  const searches: string[] = []
  await overlay.page.route('**/api/trade/search/**', (route) => {
    searches.push(route.request().postData() ?? '')
    return route.fulfill({ contentType: 'application/json', headers: LIMITS, body: JSON.stringify({ id: 'q', total: 0, result: [] }) })
  })
  await overlay.boot({
    patch: (config: any) => { config.widgets.find((w: { wmType: string }) => w.wmType === 'price-check').wokeWindowStyle = style }
  })
  await overlay.copyItem(fixtureText('items/rare-cluster-large.txt'))
  const panel = overlay.widget('price-check')
  const title = panel.locator('[data-cluster-type] > button')
  await expect(title).toHaveText(/Large Cluster Jewel · Fire Damage/)
  await expect(panel.locator('[data-cluster-scope]')).toHaveText('This size')
  await overlay.page.waitForTimeout(300)
  const before = searches.length

  // Open: the copied size's tab, its types, the copied one marked.
  await title.click()
  const drop = panel.locator('.w-ctp-drop')
  await expect(drop.getByRole('tab', { name: 'Large', selected: true })).toBeVisible()
  await expect(drop.getByRole('option')).toHaveCount(17)
  // The copied type is marked by a gold dot, not a word (Guy's pick A, jewel polish).
  const own = drop.getByRole('option', { name: /Fire Damage/ }).locator('[data-cluster-own]')
  await expect(own).toHaveText('•')
  await expect(own).toHaveAttribute('title', "Your jewel's type")
  await expect(drop.locator('[data-cluster-own]')).toHaveCount(1)
  await expect(drop.getByRole('listbox')).not.toContainText('yours')
  // Each size tab carries its jewel's art, with the item tooltip.
  const art = drop.getByRole('tab').locator('img[data-cluster-art]')
  await expect(art).toHaveCount(3)
  for (const img of await art.all()) {
    await expect(img).toHaveAttribute('src', /.+/)
    await expect(img).toHaveAttribute('data-item-tip', /.*/)
    await expect.poll(() => img.evaluate((el: HTMLImageElement) => el.complete && el.naturalWidth)).toBeGreaterThan(0)
  }
  // The key help is key caps, then a short word each.
  await expect(drop.locator('[data-cluster-keys] kbd')).toHaveText(['Tab', '↑', '↓', 'Enter'])
  await expect(drop.locator('[data-cluster-keys]')).toHaveText(/Tab\s*size\s*↑\s*↓\s*pick\s*Enter\s*choose/)
  await overlay.snap(`cluster-type-open-${style}`)

  // Typing filters; a word only another size has moves to that size.
  await overlay.page.keyboard.type('crit')
  await expect(drop.getByRole('tab', { name: /Medium/, selected: true })).toBeVisible()
  await expect(drop.getByRole('option')).toHaveCount(1)
  await overlay.page.keyboard.press('Enter')
  await expect(drop).toHaveCount(0)
  await expect(title).toHaveText(/Medium Cluster Jewel · Critical Chance/)
  // The passive count follows the size: its line and both boxes.
  await expect(panel.getByText('Adds 4-6 Passive Skills')).toBeVisible()
  await overlay.page.waitForTimeout(300)
  expect(searches.length).toBe(before)

  // Search runs the picked jewel. The mouse leaves the window first: coming straight from the
  // title, resting on Search would search by itself (the hover search), before the click lands.
  await overlay.page.mouse.move(2, 2)
  await panel.getByRole('button', { name: 'Search', exact: true }).first().click()
  await expect.poll(() => searches.length).toBe(before + 1)
  const body = JSON.parse(searches[searches.length - 1])
  expect(body.query.type).toBe('Medium Cluster Jewel')
  const ids = body.query.stats.flatMap((g: { filters: Array<{ id: string, disabled?: boolean }> }) => g.filters.filter(f => !f.disabled).map(f => f.id))
  expect(ids).toContain('enchant.stat_3948993189|29')
  const counts = body.query.stats.flatMap((g: { filters: Array<{ value?: { min?: number, max?: number } }> }) => g.filters.map(f => f.value))
  expect(counts).toContainEqual(expect.objectContaining({ min: 4, max: 6 }))
  expect(ids.some((id: string) => id.includes('|') && id !== 'enchant.stat_3948993189|29')).toBe(false)
  await overlay.snap(`cluster-type-picked-${style}`)

  // A click on a Large type goes back to that size.
  await title.click()
  await drop.getByRole('tab', { name: 'Large' }).click()
  await drop.getByRole('option', { name: /^Spell Damage/ }).click()
  await expect(title).toHaveText(/Large Cluster Jewel · Spell Damage/)
  // Clicking the title again closes it; none of this searched.
  await title.click()
  await expect(drop).toHaveCount(1)
  await title.click()
  await expect(drop).toHaveCount(0)
  await overlay.page.waitForTimeout(300)
  expect(searches.length).toBe(before + 1)
})
}

const DUAL = `Item Class: Jewels
Rarity: Rare
Grim Spark
Large Cluster Jewel
--------
Requirements:
Level: 54
--------
Item Level: 84
--------
Adds 8 Passive Skills (enchant)
2 Added Passive Skills are Jewel Sockets (enchant)
Added Small Passive Skills grant: 12% increased Attack Damage while Dual Wielding (enchant)
--------
{ Prefix Modifier "Insatiable Killer" (Tier: 1) }
1 Added Passive Skill is Insatiable Killer
{ Prefix Modifier "Combat Rhythm" (Tier: 1) }
1 Added Passive Skill is Combat Rhythm
{ Suffix Modifier "Heavy Hitter" (Tier: 1) }
1 Added Passive Skill is Heavy Hitter
--------
Place into an allocated Large Jewel Socket on the Passive Skill Tree. Added passives do not interact with jewel radiuses. Right click to remove from the Socket.`

for (const style of ['rows', 'poe'] as const) {
  test(`each notable says where it sits on the jewel, front first (${style})`, async ({ overlay }) => {
    await overlay.boot({
      patch: (config: any) => { config.widgets.find((w: { wmType: string }) => w.wmType === 'price-check').wokeWindowStyle = style }
    })
    await overlay.copyItem(DUAL)
    const panel = overlay.widget('price-check')
    const tags = panel.locator('[data-cluster-spot]')
    // A ring of the jewel's places stands for the side; the colour and the points stay.
    await expect(tags).toHaveText(['2 pts', '2 pts', '5 pts'])
    expect(await tags.evaluateAll(els => els.map(e => e.getAttribute('data-side')))).toEqual(['front', 'front', 'back'])
    const rings = tags.locator('svg[data-cluster-ring]')
    await expect(rings).toHaveCount(3)
    await expect(rings.first().locator('circle')).toHaveCount(12)
    // Sockets at 4 and 8, the notables at 2, 10 and 6 (front first); 0 is the jewel's entry.
    expect(await rings.evaluateAll(els => els.map(e => e.getAttribute('data-lit')))).toEqual(['2', '10', '6'])
    await expect(rings.first().locator('circle.lit')).toHaveCount(1)
    await expect(rings.first().locator('circle.entry')).toHaveCount(1)
    await expect(tags.last()).toHaveAttribute('title', /^Back: the farthest notable\. 5 passives/)
    await expect(panel.getByText('Insatiable Killer').last()).toBeVisible()
    await overlay.snap(`cluster-spots-${style}`)
  })
}

// Cluster jewels are PoE 1 only: a PoE 2 jewel's title stays plain, with no picker or spot ring.
test('PoE 2: a jewel gets no cluster type picker or spot tags', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League })
  const panel = overlay.widget('price-check')
  await expect(async () => {
    await overlay.copyItem(poe2Item('RareRubyJewel'))
    await expect(panel).toContainText('Ruby', { timeout: 1500 })
  }).toPass({ timeout: 30_000 })
  await overlay.page.waitForTimeout(500)
  await expect(panel.locator('[data-cluster-type]')).toHaveCount(0)
  await expect(panel.locator('[data-cluster-spot]')).toHaveCount(0)
  await expect(panel.locator('[data-cluster-art], [data-cluster-keys]')).toHaveCount(0)
})
