// What's new in the dock (renderer/src/web/woke/dock/WhatsNew.vue): players
// who update see what's new while they play, can open each feature, and
// dismiss each line.
import { test, expect, signInStash } from './harness'
import { newsInGame } from '../../renderer/src/web/woke/tab-bar/news'
import { ALL_NEWS } from './news-all'
import { MODULES } from './woke-modules'
import { NO_TABS, gotoTargets } from '../../renderer/src/web/woke/tab-bar/goto-targets'
import { NEWS_DEMOS } from '../../renderer/src/web/woke/tab-bar/news-demos'

// The fake game boots PoE 1: PoE 2's lines show in PoE 2 only.
const NEWS = ALL_NEWS.filter(n => newsInGame(n, 'poe1'))
// A line whose Show me opens a tool on one of its tabs. Picked by what it is,
// not by name: old lines get cleaned out of the list.
const TAB_LINE = NEWS.find(n => n.goto && n.wmType !== 'woke-net-worth' && !NEWS_DEMOS[n.id] && !NO_TABS.includes(n.wmType))!
const bit = (n: { note: string }) => n.note.replace(/^New: /, '').slice(1, 30)

test('players who update get a What\'s new icon in the dock; a hover lists the lines', async ({ overlay }) => {
  await overlay.boot({ whatsNew: true })
  const icon = overlay.dockIcon('whats-new')
  await expect(icon).toBeVisible()
  await overlay.hoverDockIcon('whats-new')
  await expect(icon.locator('[data-whats-new-line]')).toHaveCount(NEWS.length)
  await expect(icon).toContainText(TAB_LINE.name)
  await overlay.snap('what\'s new card in the dock')
})

test('with the overlay open: Show me opens the tool, dismiss takes a line off, the last one takes the icon', async ({ overlay }) => {
  await overlay.boot({ overlayActive: true, whatsNew: true })
  const icon = overlay.dockIcon('whats-new')
  await icon.click()
  await overlay.page.mouse.move(5, 5)
  const lines = icon.locator('[data-whats-new-line]')
  await expect(lines).toHaveCount(NEWS.length)

  // Its tool's heading may be folded (only the newest tool's opens).
  await (await overlay.whatsNewLine(bit(NEWS.find(n => n.wmType !== TAB_LINE.wmType && n.wmType !== 'woke-net-worth')!))).first().locator('[data-whats-new-dismiss]').click()
  await expect(lines).toHaveCount(NEWS.length - 1)

  await (await overlay.whatsNewLine(bit(TAB_LINE))).getByRole('button', { name: 'Show me' }).click()
  await expect(lines).toHaveCount(NEWS.length - 2)
  await expect(overlay.page.getByRole('button', { name: TAB_LINE.name, exact: true })).toHaveClass(/open/)

  // Not signed in for Net worth: its older lines have nothing to show, so no
  // Show me (show it, or don't offer to). The one that says it's there now
  // opens on the sign-in. Dismiss all takes the icon.
  const netWorth = icon.locator('[data-whats-new-group]').filter({ hasText: 'Net worth' })
  // Opened, if it isn't already (the newest tool's group opens by itself).
  if (await netWorth.first().getAttribute('data-open') === null) await netWorth.locator('[data-whats-new-group-head]').click()
  await expect(netWorth.locator('[data-whats-new-line]').first()).toBeVisible()
  await expect(netWorth.locator('[data-whats-new-line]').filter({ has: overlay.page.getByRole('button', { name: 'Show me' }) })).toHaveText(/All tools from the start/)
  // Two workers share the app's port: its notice sits over the card head.
  const notice = overlay.page.locator('[role="alert"][data-w-popup]').getByRole('button', { name: 'Dismiss', exact: true }).first()
  if (await notice.isVisible()) await notice.click()
  if (!await icon.locator('[data-whats-new-line]').first().isVisible()) { await icon.click(); await overlay.page.mouse.move(5, 5) }
  await icon.locator('[data-whats-new-dismiss-all]').click()
  await expect(icon).toHaveCount(0)
})

test('lines fold under their tool: one group open at a time, × on a heading dismisses the lot', async ({ overlay, fakeApp }) => {
  await overlay.boot({ overlayActive: true, whatsNew: true })
  const icon = overlay.dockIcon('whats-new')
  await icon.click()
  await overlay.page.mouse.move(5, 5)
  const groups = icon.locator('[data-whats-new-group]')
  const heads = icon.locator('[data-whats-new-group-head]')
  // Price check splits by topic; the group with the newest line starts open.
  // Of two topics in the list, we open whichever isn't open yet (`other`).
  // A topic with one line has no heading to fold.
  const topics = NEWS.filter(n => n.wmType === 'price-check').map(n => n.topic!)
  const [topicA, topicB] = [...new Set(topics)].filter(t => topics.filter(x => x === t).length > 1)
  const groupA = groups.filter({ has: overlay.page.getByText(`· ${topicA}`) })
  await expect(icon.locator('[data-open]')).toHaveCount(1)
  const otherTopic = await groupA.getAttribute('data-open') == null ? topicA : topicB
  const firstTopic = otherTopic === topicA ? topicB : topicA
  const first = groups.filter({ has: overlay.page.getByText(`· ${firstTopic}`) })
  const other = groups.filter({ has: overlay.page.getByText(`· ${otherTopic}`) })
  await expect(first.locator('[data-whats-new-group-head]')).toContainText(String(NEWS.filter(n => n.topic === firstTopic).length))
  await overlay.snap('what\'s new folded by tool')
  await other.locator('[data-whats-new-group-head]').click()
  await expect(other).toHaveAttribute('data-open', '')
  await expect(icon.locator('[data-open]')).toHaveCount(1)
  await expect(other.locator('[data-whats-new-line]').first()).toBeVisible()
  await expect(first.locator('[data-whats-new-line]').first()).toBeHidden()
  // A folded heading shows its newest line, faint; the open one doesn't.
  await expect(first.locator('[data-whats-new-preview]')).toContainText(NEWS.find(n => n.topic === firstTopic)!.note.replace(/^New: ./, '').slice(0, 20))
  await expect(other.locator('[data-whats-new-preview]')).toHaveCount(0)
  // Remembered: the card reopens on the group we opened.
  await expect.poll(() => fakeApp.readConfig()?.woke?.newsOpen).toBe(`price-check:${otherTopic}`)
  // Its heading's × takes every line of the group.
  const before = await icon.locator('[data-whats-new-line]').count()
  const nOther = NEWS.filter(n => n.topic === otherTopic).length
  await other.locator('[data-whats-new-dismiss-group]').click()
  await expect(icon.locator('[data-whats-new-line]')).toHaveCount(before - nOther)
  await expect(icon).not.toContainText(`· ${otherTopic}`)
  expect(await heads.count()).toBeGreaterThan(0)
})

test('a fresh install gets no What\'s new icon, even before setup is finished', async ({ overlay }) => {
  await overlay.boot({ firstRun: true, whatsNew: true })
  await overlay.page.waitForTimeout(1000)
  await expect(overlay.dockIcon('whats-new')).toHaveCount(0)
})

// Every line's Show me lands on the tab it names (tab-bar/goto.ts). Net worth's
// lines have none here, signed out (tested below signed in).
// A tool with no tabs flashes its spot instead (atlas-strategies.spec.ts).
// PoE 2-only lines boot PoE 2 in their own specs (poe2-map-mods-juice.spec.ts).
for (const n of NEWS.filter(n => n.goto && n.wmType !== 'woke-net-worth' && !NEWS_DEMOS[n.id] && !NO_TABS.includes(n.wmType) && (!n.games || n.games.includes('poe1')))) {
  test(`Show me on "${n.id}" opens ${n.name} on its tab`, async ({ overlay }) => {
    await overlay.boot({ overlayActive: true, whatsNew: true })
    const icon = overlay.dockIcon('whats-new')
    await icon.click()
    await overlay.page.mouse.move(5, 5)
    const line = await overlay.whatsNewLine(n.note.replace(/^New: /, '').slice(1, 30))
    await line.getByRole('button', { name: 'Show me' }).click()
    const label = gotoTargets(n.wmType)![n.goto!]
    await expect(overlay.page.getByRole('tab', { name: label, selected: true }).first()).toBeVisible()
  })
}

test('Show me on the PoB builds import line opens its import box and flashes it', async ({ overlay }) => {
  await overlay.boot({ overlayActive: true, whatsNew: ['pob-import-all-sites'] })
  const icon = overlay.dockIcon('whats-new')
  await icon.click()
  await overlay.page.mouse.move(5, 5)
  await icon.locator('[data-whats-new-line]').getByRole('button', { name: 'Show me' }).click()
  const box = overlay.page.locator('[data-goto-spot="import"]')
  await expect(box).toBeVisible()
  await expect(box).toHaveAttribute('data-goto-flashed', '')
})

test('Show me on a switched-off tool turns it on and opens the line\'s tab', async ({ overlay }) => {
  await overlay.boot({ overlayActive: true, whatsNew: true, off: [MODULES.find(m => m.widgetTypes.includes(TAB_LINE.wmType))!.id] })
  const icon = overlay.dockIcon('whats-new')
  await icon.click()
  await overlay.page.mouse.move(5, 5)
  await (await overlay.whatsNewLine(bit(TAB_LINE))).getByRole('button', { name: 'Show me' }).click()
  await expect(overlay.page.getByRole('tab', { name: gotoTargets(TAB_LINE.wmType)![TAB_LINE.goto!], selected: true }).first()).toBeVisible()
})

test('signed in to pathofexile.com, each Net worth line\'s Show me opens its tab', async ({ overlay, fakeApp }) => {
  fakeApp.site.reply = (url) => new URL(url).pathname === '/my-account'
    ? { status: 200, body: '<html><title>View Profile - Path of Exile - Tester#1234</title></html>' }
    : null
  await overlay.boot({ overlayActive: true, whatsNew: true })
  await overlay.widget('menu').locator('.fa-cog').click()
  const settings = overlay.widget('settings')
  await settings.getByText('All modules', { exact: true }).first().click()
  await signInStash(settings)
  await settings.getByTitle('Close').first().click()
  await expect(settings).toBeHidden()

  const icon = overlay.dockIcon('whats-new')
  for (const n of NEWS.filter(n => n.wmType === 'woke-net-worth' && n.goto)) {
    if (!await icon.locator('[data-whats-new-group]').first().isVisible()) {
      await icon.click()
      await overlay.page.mouse.move(5, 5)
    }
    const line = await overlay.whatsNewLine(n.note.replace(/^New: /, '').slice(1, 30))
    await line.getByRole('button', { name: 'Show me' }).click()
    const label = gotoTargets(n.wmType)![n.goto!]
    await expect(overlay.page.getByRole('tab', { name: label, selected: true }).first(), n.id).toBeVisible()
  }
})

// Lines with no tab to open run a sample, such as Ctrl+Space with a map typed.
test('Show me on the map cards line opens Ctrl+Space with a map typed', async ({ overlay }) => {
  await overlay.boot({ overlayActive: true, whatsNew: ['div-card-map-chance'] })
  const icon = overlay.dockIcon('whats-new')
  await icon.click()
  await overlay.page.mouse.move(5, 5)
  await icon.locator('[data-whats-new-line]').getByRole('button', { name: 'Show me' }).click()
  await expect(overlay.widget('woke-search').getByRole('textbox', { name: 'Search', exact: true })).toHaveValue('Strand Map')
})

// A unique's side list: its upgrade, or the other parts of its recipe. Read
// from the item data, so no search runs for it.
for (const [id, shows] of [['price-check-related-upgrades', "Xoph's Nurture"], ['price-check-unique-recipe', 'Lost Unity']] as const) {
  test(`Show me on "${id}" opens a sample check with its side list flashed`, async ({ overlay }) => {
    await overlay.boot({ overlayActive: true, whatsNew: [id] })
    const icon = overlay.dockIcon('whats-new')
    await icon.click()
    await overlay.page.mouse.move(5, 5)
    await icon.locator('[data-whats-new-line]').getByRole('button', { name: 'Show me' }).click()
    const side = overlay.widget('price-check').locator('[data-goto-spot="related"]')
    await expect(side).toContainText(shows)
    await expect(side).toHaveAttribute('data-goto-flashed', '')
  })
}

test('a line with nothing to show has no Show me, only dismiss', async ({ overlay }) => {
  await overlay.boot({ overlayActive: true, whatsNew: ['price-check-ninja-trust'] })
  const icon = overlay.dockIcon('whats-new')
  await icon.click()
  await overlay.page.mouse.move(5, 5)
  const line = icon.locator('[data-whats-new-line]')
  await expect(line).toHaveCount(1)
  await expect(line.getByRole('button', { name: 'Show me' })).toHaveCount(0)
  await expect(line.locator('[data-whats-new-dismiss]')).toBeVisible()
})


// Worth knowing (tab-bar/worth-knowing.ts): features that aren't new but are
// easy to miss, one a day from the third day, for everyone.
test('Worth knowing: from the third day, one line for everyone; Show me runs it and it goes', async ({ overlay }) => {
  const d = new Date(Date.now() - 3 * 86400000)
  const since = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`
  // Ctrl + Click already used, so the first line is the sums one.
  await overlay.boot({ overlayActive: true, tips: true, patch: c => { c.woke.hints = { since, done: ['price-check-mod-keys'] } } })
  const icon = overlay.dockIcon('whats-new')
  await icon.click()
  await overlay.page.mouse.move(5, 5)
  const lines = icon.locator('[data-whats-new-line]')
  await expect(lines).toHaveCount(1)
  await expect(lines).toContainText('Worth knowing')
  await expect(lines).toContainText('2 div + 30c')
  // Ctrl + Space is the search icon and the search key's chips.
  await expect(lines.locator('[data-worth-note] .fa-search')).toHaveCount(1)
  await expect(lines.locator('[data-worth-note] .w-kbd')).toHaveText(['Ctrl', 'Space'])
  await overlay.snap('worth knowing line')
  await lines.getByRole('button', { name: 'Show me' }).click()
  await expect(overlay.widget('woke-search').getByRole('textbox', { name: 'Search', exact: true })).toHaveValue('2 div + 30c')
  await expect(icon).toHaveCount(0)
})

test('Worth knowing waits two days on a new install', async ({ overlay }) => {
  await overlay.boot({ overlayActive: true, tips: true })
  await overlay.page.waitForTimeout(1000)
  await expect(overlay.dockIcon('whats-new')).toHaveCount(0)
})
