// Checks the built site (npx vitepress build first) at phone and desktop sizes,
// in both games: nothing wider than the screen, every feature has its card and
// a picture that loads, the game picker stays on screen and changes the link,
// ?game=poe2 opens on PoE 2, Strictness hides the small labels, a label lands on
// its card and a picture opens large. Run from docs/: node scripts/check-phone.mjs
import { spawn } from 'node:child_process'
import fs from 'node:fs'
import { fileURLToPath } from 'node:url'
import { chromium } from 'playwright'
import { FEATURES, AREAS, STEPS, featuresOf } from '../.vitepress/theme/landing/features.js'
import { BASE } from '../.vitepress/theme/landing/site.js'

const PORT = 4179
const SITE = `http://localhost:${PORT}${BASE}`
const failures = []
const fail = (msg) => { failures.push(msg); console.error(`FAIL ${msg}`) }

// The list itself: a text is three lines at most on a card, so 185 characters.
const sizes = JSON.parse(fs.readFileSync(new URL('../.vitepress/theme/landing/shot-sizes.json', import.meta.url), 'utf8'))
const ids = new Set()
for (const f of FEATURES) {
  if (ids.has(f.id)) fail(`two features are called "${f.id}"`)
  ids.add(f.id)
  if (!STEPS.includes(f.step)) fail(`${f.id}: no step "${f.step}"`)
  if (!AREAS.some(a => a.id === f.area)) fail(`${f.id}: no area "${f.area}"`)
}
const used = new Set()
for (const f of ['poe1', 'poe2'].flatMap(g => featuresOf(g))) {
  used.add(f.shot)
  if (!sizes[f.shot]) fail(`${f.id}: no picture ${f.shot}`)
  if (f.text.length > 185) fail(`${f.shot}: the text is ${f.text.length} characters, over three lines`)
}
for (const name of Object.keys(sizes)) if (!used.has(name)) fail(`picture ${name} is on no card`)

// Not through npx, so killing it stops the server itself.
const server = spawn(process.execPath, [fileURLToPath(new URL('../node_modules/vitepress/bin/vitepress.js', import.meta.url)), 'preview', '--port', String(PORT)], { stdio: 'ignore' })
let exited = false
server.on('exit', () => { exited = true })
try {
  for (let i = 0; ; i++) {
    if (exited) throw new Error(`vitepress preview stopped (port ${PORT} taken?)`)
    try { if ((await fetch(SITE)).ok) break } catch {}
    if (i > 60) throw new Error('vitepress preview did not start')
    await new Promise(r => setTimeout(r, 500))
  }
  const browser = await chromium.launch()
  for (const [size, width, height, phone] of [['phone 390', 390, 844, true], ['phone 360', 360, 740, true], ['desktop', 1440, 900, false]]) {
    for (const game of ['poe1', 'poe2']) {
      const name = `${size}, ${game}`
      const features = featuresOf(game)
      const ctx = await browser.newContext({ viewport: { width, height }, isMobile: phone, hasTouch: phone })
      const page = await ctx.newPage()
      page.on('pageerror', e => fail(`${name}: ${e.message}`))
      // Vue's hydration mismatches only reach the console.
      page.on('console', m => { if (m.type() === 'error' || /hydration/i.test(m.text())) fail(`${name}: console: ${m.text()}`) })
      await page.goto(`${SITE}?game=${game}`, { waitUntil: 'networkidle' })
      const pressed = () => page.$eval('.picker [aria-pressed="true"]', b => b.textContent.trim())
      if (await pressed() !== (game === 'poe1' ? 'PoE 1' : 'PoE 2')) fail(`${name}: opened on ${await pressed()}`)

      // Walk down the page so every lazy picture loads.
      await page.evaluate(async () => {
        for (let y = 0; y < document.body.scrollHeight; y += 400) { scrollTo(0, y); await new Promise(r => setTimeout(r, 30)) }
      })
      await page.waitForLoadState('networkidle')
      const picker = await page.$eval('.picker', el => el.getBoundingClientRect().top)
      if (picker < 0 || picker > 100) fail(`${name}: the game picker is off screen at the bottom of the page`)
      const pictures = await page.$$eval('.wall img', imgs => imgs.map(i => ({ src: i.getAttribute('src'), w: i.naturalWidth })))
      if (pictures.length !== features.length) fail(`${name}: ${pictures.length} cards, want ${features.length}`)
      for (const p of pictures) if (!p.w) fail(`${name}: ${p.src} did not load`)
      const wide = await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)
      if (wide > 0) fail(`${name}: the page is ${wide}px wider than the screen`)
      await page.evaluate(() => scrollTo(0, 0))

      if (phone) {
        const small = await page.$$eval('.picker button, .nav .btn, .show-all', bs => bs.map(b => b.getBoundingClientRect().height).filter(h => h < 40))
        if (small.length) fail(`${name}: ${small.length} main buttons are under 40px tall`)
        await page.click('.show-all')
      }
      const labels = () => page.$$eval('.pile .label', ls => ls.filter(l => l.offsetParent).length)
      if (await labels() !== features.length) fail(`${name}: ${await labels()} labels in the pile, want ${features.length}`)

      // A label lands on its card, under the bars that stay on screen.
      const last = features.at(-1)
      await page.click(`.pile a[href="#${last.id}"]`)
      await page.waitForTimeout(600)
      const at = await page.$eval(`[id="${last.id}"]`, el => el.getBoundingClientRect().top)
      if (at < 50 || at > height * 0.8) fail(`${name}: "${last.name}" landed at ${Math.round(at)}px, not on screen`)

      // Strictness at its end leaves only the biggest labels.
      await page.evaluate(() => scrollTo(0, 0))
      // The hero picture reaches down behind the bar: it must not lie on top of it.
      const covered = await page.$eval('#strictness', el => {
        el.scrollIntoView({ block: 'center' })
        const b = el.getBoundingClientRect()
        return document.elementFromPoint(b.x + b.width / 2, b.y + b.height / 2) !== el
      })
      if (covered) fail(`${name}: something lies over the Strictness bar`)
      await page.focus('#strictness')
      await page.keyboard.press('End')
      const top = features.filter(f => f.step === STEPS.at(-1)).length
      if (await labels() !== top || await page.locator('.wall article').count() !== top) fail(`${name}: Uber strict shows ${await labels()} labels, want ${top}`)
      await page.keyboard.press('Home')

      await page.click('.wall .shot')
      if (!await page.$eval('dialog.viewer', d => d.open && !!d.querySelector('img'))) fail(`${name}: a picture did not open`)
      await page.keyboard.press('Escape')

      const other = game === 'poe1' ? 'poe2' : 'poe1'
      await page.click(`.picker button:nth-child(${other === 'poe1' ? 1 : 2})`)
      if (new URL(page.url()).searchParams.get('game') !== other) fail(`${name}: picking the other game left the link at ${page.url()}`)
      if (await page.locator('.wall article').count() !== featuresOf(other).length) fail(`${name}: picking the other game did not change the cards`)
      await ctx.close()
      console.log(`${name}: checked`)
    }
  }
  // A link to one feature of PoE 2 opens on it.
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, reducedMotion: 'reduce' })
  const only = featuresOf('poe2').findLast(f => !f.poe1)
  await page.goto(`${SITE}?game=poe2#${only.id}`, { waitUntil: 'networkidle' })
  const at = await page.$eval(`[id="${only.id}"]`, el => el.getBoundingClientRect().top)
  if (at < 50 || at > 700) fail(`a link to "${only.name}" opened ${Math.round(at)}px from it`)
  if (await page.$eval('.pile .label', l => getComputedStyle(l).animationName) !== 'none') fail('reduced motion: labels still drop')
  await browser.close()
} finally {
  server.kill()
}
if (failures.length) process.exit(1)
console.log('Landing page OK at phone and desktop sizes, in both games')
