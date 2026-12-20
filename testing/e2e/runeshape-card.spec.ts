// Expedition Solver's dock card (PoE 2): a Watch button, three steps with the
// marks legend under step 2, and the "Taking to the next Remnant" rune grid.
// PoE 1 has no Expedition Solver (runeshape-scan.spec.ts checks that).
import { test, expect, haveOcr } from './harness'
import type { Overlay } from './harness'
import { poe2League } from './poe2-world'


// Opens the card: the mouse on the icon. A toast under the dock (CI's port
// notice) can take the card's place, so it's dismissed and the hover retried.
async function openCard (overlay: Overlay) {
  const icon = overlay.dockIcon('runeshape-scan')
  await expect(icon).toBeVisible()
  const dismiss = overlay.page.getByRole('button', { name: 'Dismiss' })
  if (await dismiss.first().isVisible()) await dismiss.first().click()
  await expect(async () => {
    // The hover zones follow the game's mouse (main's hook), not the page's.
    await overlay.moveMouse(5, 500)
    await overlay.hoverDockIcon('runeshape-scan')
    await expect(icon.getByTestId('runeshape-card')).toBeVisible({ timeout: 1500 })
  }).toPass({ timeout: 20_000 })
  return icon
}

const WIDGET = { wmType: 'woke-runeshape-scan', wmWants: 'hide', wmFlags: ['invisible-on-blur'], hotkey: null, scanHotkey: 'Alt + Q', keysQV: true, keysQ1: true, carryHotkey: 'Alt + G', resetHotkey: 'Ctrl + Alt + G', iconOn: true }

test('PoE 2: the card says what each key does, shows the marks legend and the list', async ({ overlay }) => {
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [{ ...WIDGET, carried: ['opulent', 'power', 'rebirth'] }] })
  // The card opens with the mouse on the icon (a click opens the full window).
  const icon = await openCard(overlay)
  const card = icon.locator('[data-testid="runeshape-card"]').locator('..')
  // The mode switch: Passive lit, Always on beside it.
  await expect(card.getByTestId('runeshape-passive')).toHaveAttribute('aria-pressed', 'true')
  await expect(card.getByTestId('runeshape-watch')).toHaveAttribute('aria-pressed', 'false')
  await expect(card).toContainText('Reads only when you press Alt + Q')
  await expect(card).toContainText('a left-click on the dock icon switches too')
  await expect(card).toContainText('Open the Expedition Combinations panel in game.')
  await expect(card).toContainText('reads the panel once (OCR)')
  await expect(card).toContainText('or right-click it')
  await expect(card).toContainText('also rates Island Rumours')
  // The legend, under step 2: one line per mark the panel can show.
  const legend = card.getByTestId('runeshape-legend')
  for (const line of ['worth carrying', 'best pick', 'weight 2 or less', 'already in your list', 'not recognised', 'poe.ninja']) {
    await expect(legend).toContainText(line)
  }
  await expect(card).toContainText('Taking to the next Remnant')
  await expect(card).not.toContainText('Carried this run')
  await expect(card).not.toContainText('Runeshape')
  // The list is a grid of rune icons with one count badge; each name is in its hover.
  await expect(card.locator('.w-count')).toHaveText('3')
  for (const name of ['Opulent', 'Power', 'Rebirth']) {
    await expect(card.locator(`[data-testid="runeshape-carried"] [data-rune-name="${name}"]`)).toHaveAttribute('title', new RegExp(`^${name} Rune: `))
  }
  await overlay.snap('expedition solver card off')
})

test('PoE 2: the switch goes Passive to Always on and back', async ({ overlay }) => {
  test.skip(!haveOcr, 'OCR files missing: npm run get:ocr')
  // The game has focus (as when playing): the scan only starts for a focused game.
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [WIDGET] })
  await overlay.showScreen('screens/runeshape-combos-1080p.png')
  const icon = await openCard(overlay)
  const watch = icon.getByTestId('runeshape-watch')
  await expect(watch).toBeVisible()
  // Straight from the icon into the card: the card stays open under the mouse.
  await watch.click()
  await expect(watch).toHaveAttribute('aria-pressed', 'true', { timeout: 10_000 })
  const card = icon.locator('[data-testid="runeshape-card"]').locator('..')
  await expect(card).toContainText('Stops by itself after 30 min out of game')
  await expect(card).toContainText('Marks appear on their own')
  await expect(card).toContainText('What the marks mean')
  await overlay.snap('expedition solver card watching')
  // Starting opens the Expedition Solver window, which may sit over the card.
  await icon.getByTestId('runeshape-passive').dispatchEvent('click')
  await expect(icon.getByTestId('runeshape-passive')).toHaveAttribute('aria-pressed', 'true', { timeout: 10_000 })
})

// Guy saw the card's parts off-centre: step circles high and clipped, double
// line height, legend marks off their column, a bigger "Empty.". Each part is
// measured against the text it sits beside.
// At the default text size and a larger one (Settings › Text size), where the
// fixed-size circles used to fall off their line.
for (const scale of [100, 130]) {
test(`PoE 2: the card lines up at text size ${scale}%: step circles centred on their first line, even line height, legend marks centred, Empty. like the rest`, async ({ overlay }) => {
  if (scale !== 100) await overlay.page.addInitScript(v => { try { localStorage.setItem('woke.textScale', v) } catch {} }, String(scale))
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [WIDGET] })
  const icon = await openCard(overlay)
  const card = icon.locator('[data-testid="runeshape-card"]').locator('..')
  const m = await card.evaluate((root) => {
    const box = (el: Element) => el.getBoundingClientRect()
    const cs = (el: Element) => getComputedStyle(el)
    const rootBox = box(root)
    const steps = [...root.querySelectorAll('ol > li')].map(li => {
      const n = li.firstElementChild!
      const text = li.children[1]!
      // The first line of the step's text: a range over its first word.
      const walker = document.createTreeWalker(text, NodeFilter.SHOW_TEXT)
      let first: Text | null = null
      while (walker.nextNode()) { if ((walker.currentNode as Text).data.trim()) { first = walker.currentNode as Text; break } }
      const r = document.createRange()
      const at = first!.data.search(/\S/)
      r.setStart(first!, at); r.setEnd(first!, at + 1)
      const line = r.getBoundingClientRect()
      const nb = box(n)
      const digit = document.createRange(); digit.selectNodeContents(n)
      const db = digit.getBoundingClientRect()
      return {
        dy: Math.abs((nb.top + nb.height / 2) - (line.top + line.height / 2)),
        digitDx: Math.abs((db.left + db.width / 2) - (nb.left + nb.width / 2)),
        digitDy: Math.abs((db.top + db.height / 2) - (nb.top + nb.height / 2)),
        clipped: nb.left < rootBox.left || nb.width !== nb.height
      }
    })
    // The real line step: from one wrapped line's top to the next, over the font size.
    const ratio = (el: Element) => {
      const r = document.createRange(); r.selectNodeContents(el)
      const tops = [...new Set([...r.getClientRects()].map(b => Math.round(b.bottom)))].sort((a, b) => a - b)
      return tops.length > 1 ? (tops[1] - tops[0]) / parseFloat(cs(el).fontSize) : 0
    }
    const hint = root.querySelector('[data-testid="runeshape-card"] > span')!
    const legend = root.querySelector('[data-testid="runeshape-legend"]')!
    const kids = [...legend.children]
    const marks = []
    for (let i = 0; i < kids.length; i += 2) {
      const mk = box(kids[i]); const tx = box(kids[i + 1])
      marks.push({ dy: Math.abs((mk.top + mk.height / 2) - (tx.top + tx.height / 2)), gap: tx.left - mk.right })
    }
    const col = box(kids[0]).left
    const empty = [...root.querySelectorAll('div')].find(d => d.textContent?.trim() === 'Empty.')!
    const head = [...root.querySelectorAll('span')].find(s => s.textContent === 'Taking to the next Remnant')!
    return {
      steps,
      hintRatio: ratio(hint),
      stepRatio: ratio(root.querySelector('ol > li:nth-child(3) > div')!),
      marks,
      markColumnLeft: col,
      legendLeft: box(legend).left,
      emptySize: parseFloat(cs(empty).fontSize),
      hintSize: parseFloat(cs(hint).fontSize),
      emptyLeft: box(empty).left + parseFloat(cs(empty).paddingLeft),
      headLeft: box(head).left
    }
  })
  for (const [i, s] of m.steps.entries()) {
    expect(s.dy, `step ${i + 1}'s circle on its first line`).toBeLessThanOrEqual(2)
    expect(s.digitDx, `step ${i + 1}'s digit centred across`).toBeLessThanOrEqual(1.5)
    expect(s.digitDy, `step ${i + 1}'s digit centred down`).toBeLessThanOrEqual(2)
    expect(s.clipped, `step ${i + 1}'s circle whole`).toBe(false)
  }
  expect(m.hintRatio, 'intro line height').toBeLessThanOrEqual(1.5)
  expect(m.stepRatio, 'step line height').toBeLessThanOrEqual(1.5)
  for (const [i, mk] of m.marks.entries()) {
    expect(mk.dy, `legend mark ${i + 1} centred on its words`).toBeLessThanOrEqual(2)
    expect(mk.gap, `legend mark ${i + 1} clear of its words`).toBeGreaterThanOrEqual(3)
  }
  expect(m.markColumnLeft).toBeGreaterThanOrEqual(m.legendLeft)
  expect(m.emptySize, 'Empty. in the same size as the intro line').toBe(m.hintSize)
  expect(Math.abs(m.emptyLeft - m.headLeft), 'Empty. lined up with its heading').toBeLessThanOrEqual(1)
  await overlay.snap(`expedition solver card empty ${scale}`)
})
}
