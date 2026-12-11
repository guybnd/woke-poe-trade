// PoE 2's Alt+F card, ported from PoE 1's (Guy's altf pick A, stages 1-2):
// the rule's conditions with ticks and crosses, the By strictness grid from
// each level's own file, the item's poe.ninja price, a rare's gear rank and
// what an unidentified unique can be. And NeverSink's newer PoE 2 filter
// (nsupdate pick B): it updates by itself when nothing is unsaved, and asks on
// the dock when something is. PoE 1's card: loot-filter-editor.spec.ts.
import fs from 'fs'
import path from 'path'
import { test, expect, FIXTURES } from './harness'
import { DIVINE, enter, poe2Item, poe2League, routePoe2 } from './poe2-world'
import { openEditor } from './loot-filter-kit'

test.describe.configure({ mode: 'parallel' })

const SLOW = { timeout: 30_000 }
const VERSION = '0.10.4'
const NEXT = '0.10.5'
const LEVELS = ['0-SOFT', '1-REGULAR', '2-SEMI-STRICT', '3-STRICT', '4-VERY-STRICT', '5-UBER-STRICT', '6-UBER-PLUS-STRICT']
const TEXT = fs.readFileSync(path.join(FIXTURES, 'filters/neversink2-regular-trimmed.filter'), 'utf8')
// Each level its own file, as NeverSink's are: a %H<n> step hides from level n up.
const levelText = (l: number, version = VERSION) => TEXT
  .replace('# TYPE:     1-REGULAR', `# TYPE:     ${LEVELS[l]}`)
  .replace(/^Show # %H(\d)/gm, (all, n: string) => l >= Number(n) ? `Hide # %H${n}` : all)
  .replace(/^# VERSION:.*$/m, `# VERSION:  ${version}`)

function seedNeverSink2 (userData: string) {
  // History is kept on disk, and userData is the worker's: another PoE 2
  // filter test's steps would show up in this one's History.
  fs.rmSync(path.join(userData, 'woke-docs', 'loot-filter', 'history-poe2.json'), { force: true })
  const dir = path.join(userData, 'woke', 'neversink-poe2', VERSION, 'DEFAULT')
  fs.mkdirSync(dir, { recursive: true })
  fs.mkdirSync(path.join(userData, 'Documents', 'My Games', 'Path of Exile 2'), { recursive: true })
  LEVELS.forEach((l, i) => fs.writeFileSync(path.join(dir, `${l}.filter`), levelText(i)))
}

const widget = (ns: object = {}, extra: object = {}) => ({
  wmType: 'woke-loot-filter',
  wmFlags: ['invisible-on-blur'],
  sampleHotkey: 'Alt + F',
  editorHotkey: 'Alt + Shift + F',
  poe2Loot: { ns: { version: VERSION, style: '', level: 1, latest: VERSION, checkedAt: Date.now(), ...ns }, ...extra }
})

const REGAL = DIVINE.replace(/Divine Orb/g, 'Regal Orb')
// /itemfilter typed into game chat (a reload in game).
const reloads = (fakeApp: { received: Array<{ name: string, payload: unknown }> }) => fakeApp.received.filter(e => e.name === 'CLIENT->MAIN::user-action' &&
  (e.payload as { action?: string }).action === 'paste-in-chat' && /^\/itemfilter /.test((e.payload as { text?: string }).text ?? '')).length
// WOKE_CARD_SHOTS=some/folder also saves each card on its own (for a PR's pictures).
const SHOTS = process.env.WOKE_CARD_SHOTS
async function shot (card: import('@playwright/test').Locator, name: string) {
  if (!SHOTS) return
  fs.mkdirSync(SHOTS, { recursive: true })
  await card.screenshot({ path: path.join(SHOTS, `${name}.png`) })
}

test('PoE 2 Alt+F on currency: price, the rule\'s ticks and the By strictness grid', async ({ overlay, fakeApp }) => {
  seedNeverSink2(fakeApp.opts.userData)
  await routePoe2(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [widget()] })
  await expect.poll(() => fakeApp.registeredHotkeys(), SLOW).toContain('Alt+F')

  await overlay.copyItem(DIVINE, 'Alt + F')
  const card = overlay.page.locator('[data-loot2-card]')
  await expect(card.locator('[data-loot2-rule]')).toContainText('Shown by', SLOW)
  await expect(card.locator('[data-loot2-price]')).toContainText('Worth', SLOW)
  const conds = card.locator('[data-loot2-conds]')
  await expect(conds).toContainText('Why:')
  await expect(conds.locator('[data-cond-list]')).toContainText('✓ Item: Divine Orb and')
  const cells = card.locator('[data-loot2-grid] [data-level-state]')
  await expect(cells).toHaveCount(7, SLOW)
  for (let l = 0; l < 7; l++) await expect(cells.nth(l)).toHaveAttribute('data-level-state', 'shows')
  await overlay.snap('poe2 alt f card, currency')
  await shot(card, 'currency-divine')
})

test('PoE 2 Alt+F By strictness: Regal Orb hides from Uber strict, in that level’s own file', async ({ overlay, fakeApp }) => {
  seedNeverSink2(fakeApp.opts.userData)
  await routePoe2(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [widget()] })
  await expect.poll(() => fakeApp.registeredHotkeys(), SLOW).toContain('Alt+F')
  await overlay.copyItem(REGAL, 'Alt + F')
  const card = overlay.page.locator('[data-loot2-card]')
  const cells = card.locator('[data-loot2-grid] [data-level-state]')
  await expect(card.locator('[data-loot2-rule]')).toContainText('Shown by', SLOW)
  await expect(cells.nth(5)).toHaveAttribute('data-level-state', 'hidden', SLOW)
  await expect(cells.nth(4)).toHaveAttribute('data-level-state', 'shows')
  await expect(cells.nth(5)).toHaveAttribute('title', /^Uber strict: hidden, /)
  await expect(card.locator('[data-loot2-grid]')).toContainText('Hidden from Uber strict up.')
  await shot(card, 'currency-regal')
})

test('PoE 2 Alt+F on a rare: its gear rank, which the card changes', async ({ overlay, fakeApp }) => {
  seedNeverSink2(fakeApp.opts.userData)
  await routePoe2(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [widget()] })
  await expect.poll(() => fakeApp.registeredHotkeys(), SLOW).toContain('Alt+F')

  await overlay.copyItem(poe2Item('RareItem'), 'Alt + F')
  const card = overlay.page.locator('[data-loot2-card]')
  const rank = card.locator('[data-loot2-rank]')
  await expect(rank).toBeVisible(SLOW)
  await expect(rank).toContainText("NeverSink's")
  await expect(rank.locator('[data-loot2-rank-pick="5"]')).toHaveAttribute('aria-pressed', 'true')
  await rank.locator('[data-loot2-rank-pick="2"]').click()
  await expect(rank.locator('[data-loot2-rank-pick="2"]')).toHaveAttribute('aria-pressed', 'true')
  await expect(rank).toContainText("Yours. NeverSink's: T5 (rest)")
  await overlay.snap('poe2 alt f card, rare')
  await shot(card, 'rare-bow')
  // Back to NeverSink's own: no change of yours kept.
  await rank.locator('[data-loot2-rank-pick="5"]').click()
  await expect(rank).not.toContainText('Yours')
})

test('PoE 2 Alt+F quick keys: 3 raises a step, Ctrl + Z takes back only the card’s change, 4 gives it its own rule', async ({ overlay, fakeApp }) => {
  seedNeverSink2(fakeApp.opts.userData)
  await routePoe2(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [widget()] })
  await expect.poll(() => fakeApp.registeredHotkeys(), SLOW).toContain('Alt+F')
  await overlay.copyItem(REGAL, 'Alt + F')
  const page = overlay.page
  const card = page.locator('[data-loot2-card]')
  const rule = card.locator('[data-loot2-rule]')
  await expect(rule).toContainText('Currency › D', SLOW)
  const keys = card.locator('[data-loot2-keys]')
  await expect(keys.locator('[data-card-key]')).toHaveCount(5)
  await expect(keys.locator('[data-card-key="2"]')).toBeEnabled()

  // Keys go to the card once the mouse is on it.
  await card.locator('[data-loot2-rule]').click()
  await page.keyboard.press('3')
  await expect(rule).toContainText('Currency › C', SLOW)
  await expect(page.getByText('Regal Orb: D → C')).toBeVisible()
  const undo = card.locator('[data-loot2-undo]')
  await expect(undo).toBeVisible()
  await expect(undo).toHaveAttribute('title', /Regal Orb: moved to Currency › C/)
  await overlay.snap('poe2 alt f card, quick keys and undo')
  await shot(card, 'keys-undo')
  await page.keyboard.press('Control+z')
  await expect(rule).toContainText('Currency › D', SLOW)
  await expect(undo).toHaveCount(0)

  // 4: its own rule, with the look it has, opened in Your rules.
  await card.locator('[data-loot2-rule]').click()
  await page.keyboard.press('4')
  const own = page.locator('[data-loot2-own]')
  await expect(own.locator('[data-loot2-rule-row]')).toHaveCount(1, SLOW)
  await expect(own.locator('[data-loot2-rule-row]')).toContainText('Regal Orb')
  await shot(page.locator('[data-loot2-editor]'), 'own-rule')
})

test('PoE 2 Alt+F: a key\'s toast Undo takes back that key\'s change only, after another change', async ({ overlay, fakeApp }) => {
  seedNeverSink2(fakeApp.opts.userData)
  await routePoe2(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [widget()] })
  await expect.poll(() => fakeApp.registeredHotkeys(), SLOW).toContain('Alt+F')
  await overlay.copyItem(poe2Item('RareItem'), 'Alt + F')
  const page = overlay.page
  const card = page.locator('[data-loot2-card]')
  const rank = card.locator('[data-loot2-rank]')
  await expect(rank).toBeVisible(SLOW)
  await rank.getByText("NeverSink's").first().click()
  // 1: hidden by its own rule. Then a rank of yours, with no toast.
  await page.keyboard.press('1')
  await expect(card.locator('[data-loot2-own-hit]')).toContainText('Hidden by your rule', SLOW)
  const hid = page.locator('[role=status]', { hasText: /^Hid / })
  await expect(hid).toBeVisible()
  await rank.locator('[data-loot2-rank-pick="2"]').click()
  await expect(rank).toContainText('Yours.')
  // The Hide toast's Undo: the rule goes, your rank stays.
  await hid.getByRole('button', { name: 'Undo' }).click()
  await expect(card.locator('[data-loot2-own-hit]')).toHaveCount(0, SLOW)
  await expect(rank).toContainText("Yours. NeverSink's: T5 (rest)")
})

test('PoE 2 Alt+F: a new zone keeps the card\'s Undo', async ({ overlay, fakeApp }) => {
  seedNeverSink2(fakeApp.opts.userData)
  await routePoe2(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [widget()] })
  await expect.poll(() => fakeApp.registeredHotkeys(), SLOW).toContain('Alt+F')
  await overlay.copyItem(REGAL, 'Alt + F')
  const page = overlay.page
  const card = page.locator('[data-loot2-card]')
  const rule = card.locator('[data-loot2-rule]')
  await expect(rule).toContainText('Currency › D', SLOW)
  await rule.click()
  await page.keyboard.press('3')
  await expect(rule).toContainText('Currency › C', SLOW)
  const undo = card.locator('[data-loot2-undo]')
  await expect(undo).toBeVisible()
  // A map's area line while the card is open: the item's area level moves.
  await overlay.log(enter('MapCrypt', 'Crypt', 79, 11))
  await page.waitForTimeout(1500)
  await expect(undo).toBeVisible()
  await page.keyboard.press('Control+z')
  await expect(rule).toContainText('Currency › D', SLOW)
})

test('PoE 2 Alt+F: keys and Ctrl + Z do nothing while the card is hidden', async ({ overlay, fakeApp }) => {
  seedNeverSink2(fakeApp.opts.userData)
  await routePoe2(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [widget()] })
  await expect.poll(() => fakeApp.registeredHotkeys(), SLOW).toContain('Alt+F')
  await overlay.copyItem(REGAL, 'Alt + F')
  const page = overlay.page
  const card = page.locator('[data-loot2-card]')
  const rule = card.locator('[data-loot2-rule]')
  await expect(rule).toContainText('Currency › D', SLOW)
  await rule.click()
  await page.keyboard.press('3')
  await expect(rule).toContainText('Currency › C', SLOW)
  // The key's toast takes Ctrl + Z anywhere while it's up: let it go first.
  await expect(page.locator('[role=status]')).toHaveCount(0, { timeout: 10_000 })
  // Behind another window, as the overlay's v-show hides it (still mounted).
  const win = page.locator('[data-wm-type="woke-loot-filter"]')
  await win.evaluate(e => { (e as HTMLElement).style.display = 'none' })
  await page.keyboard.press('Control+z')
  await page.keyboard.press('2')
  await page.keyboard.press('1')
  await page.waitForTimeout(500)
  await win.evaluate(e => { (e as HTMLElement).style.display = '' })
  await expect(rule).toContainText('Currency › C')
  await expect(card.locator('[data-loot2-own-hit]')).toHaveCount(0)
  // On screen again, Ctrl + Z works.
  await rule.click()
  await page.keyboard.press('Control+z')
  await expect(rule).toContainText('Currency › D', SLOW)
})

test('PoE 2 Alt+F on an unidentified unique: what it can be, priced', async ({ overlay, fakeApp }) => {
  seedNeverSink2(fakeApp.opts.userData)
  await routePoe2(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [widget()] })
  await expect.poll(() => fakeApp.registeredHotkeys(), SLOW).toContain('Alt+F')

  await overlay.copyItem(poe2Item('UnidentifiedUnique'), 'Alt + F')
  const card = overlay.page.locator('[data-loot2-card]')
  const canBe = card.locator('[data-loot2-can-be]')
  await expect(canBe).toContainText('Mageblood', SLOW)
  await expect(canBe).toContainText('Ingenuity')
  await expect(card.locator('[data-loot2-rank]')).toHaveCount(0)
  await overlay.snap('poe2 alt f card, unid unique')
  await shot(card, 'unid-unique-belt')
})

// NeverSink's GitHub, with NEXT out.
function nextOut (fakeApp: { site: { reply: ((url: string) => { status: number, body: string } | null) | null } }, asked: string[]) {
  fakeApp.site.reply = (url) => {
    if (url.startsWith('https://api.github.com/repos/NeverSinkDev/NeverSink-Filter-for-PoE2/releases/latest')) return { status: 200, body: JSON.stringify({ tag_name: NEXT }) }
    if (url.startsWith('https://raw.githubusercontent.com/NeverSinkDev/NeverSink-Filter-for-PoE2/')) {
      asked.push(url)
      if (url.includes('CHANGELOG')) return { status: 404, body: '' }
      const l = LEVELS.findIndex(n => decodeURIComponent(url).includes(n))
      return { status: 200, body: levelText(Math.max(0, l), NEXT) }
    }
    return null
  }
}

test('NeverSink PoE 2 update: asks on the dock while something is unsaved, updates by itself once saved', async ({ overlay, fakeApp }) => {
  seedNeverSink2(fakeApp.opts.userData)
  const asked: string[] = []
  nextOut(fakeApp, asked)
  try {
    await overlay.page.setViewportSize({ width: 1920, height: 1080 })
    // A filter saved once, with a change of yours not saved since (savedSig differs).
    await overlay.boot({ game: 'poe2', widgets: [widget({ latest: NEXT }, { savedSig: 'an older save', savedBuildSig: '' })] })
    await overlay.hoverDockIcon('loot-filter')
    const notice = overlay.page.locator('[data-loot2-dock-update]')
    await expect(notice).toContainText(`NeverSink ${NEXT} is out (you have ${VERSION})`, SLOW)
    await expect(notice).toContainText('unsaved changes')
    await expect(notice.locator('[data-loot2-dock-update-go]')).toBeVisible()
    await overlay.snap('poe2 loot filter dock, update waits')
    await shot(overlay.page.locator('[data-loot2-dock-update]'), 'dock-update-waits')
    expect(asked).toEqual([])

    // Saved in the editor: nothing unsaved now, so it updates by itself.
    await openEditor(overlay, fakeApp)
    const editor = overlay.page.locator('[data-loot2-editor]')
    await editor.locator('[data-loot2-save]').click()
    await expect.poll(() => asked.length, SLOW).toBeGreaterThan(0)
    const reloadsBefore = reloads(fakeApp)
    await expect(editor.getByText(`NeverSink ${NEXT}`)).toBeVisible(SLOW)
    // It says so: a toast now, and the dock until Got it.
    // No changes of yours: none to come along.
    await expect(overlay.page.getByText(`Loot filter updated: NeverSink ${VERSION} → ${NEXT}. Reload it from the dock when you like.`)).toBeVisible(SLOW)
    // Never reloaded in game on its own (that types /itemfilter into chat,
    // even mid-map): the dock's Reload waits for you.
    await overlay.page.waitForTimeout(1000)
    expect(reloads(fakeApp)).toBe(reloadsBefore)
    await expect(editor.locator('[data-loot2-save]')).toBeDisabled()
    await overlay.pressHotkey('Ctrl + Shift + Alt + Space')
    await overlay.hoverDockIcon('loot-filter')
    const done = overlay.page.locator('[data-loot2-dock-updated]')
    await expect(done).toContainText(`${VERSION} → ${NEXT}`, SLOW)
    await expect(done).not.toContainText('came along')
    await expect(overlay.page.getByRole('button', { name: 'Reload now' })).toBeVisible()
    await expect(notice).toHaveCount(0)
    await overlay.snap('poe2 loot filter dock, updated by itself')
    await shot(done, 'dock-updated')
  } finally {
    fakeApp.site.reply = null
  }
})
