// Checks the built site (npx vitepress build first) at phone and desktop sizes,
// in both games: nothing wider than the screen, fewer than 20 headlines, every
// headline opens under its own row, every feature shows its own picture and
// text, the game picker stays on screen and changes the link, ?game=poe2 opens
// on PoE 2, a link to a headline, a feature or a folded one opens on it, and a
// picture opens large. Run from docs/: node scripts/check-phone.mjs
import { spawn } from 'node:child_process'
import fs from 'node:fs'
import { fileURLToPath } from 'node:url'
import { chromium } from 'playwright'
import { FEATURES, HEADLINES, FOLDED, headlinesOf } from '../.vitepress/theme/landing/features.js'
import { BASE } from '../.vitepress/theme/landing/site.js'
import { checkEditor } from './editor/check.mjs'

const PORT = 4179
const SITE = `http://localhost:${PORT}${BASE}`
const failures = []
const fail = (msg) => { failures.push(msg); console.error(`FAIL ${msg}`) }

// The list itself: a text is three lines at most on a card, so 185 characters.
const sizes = JSON.parse(fs.readFileSync(new URL('../.vitepress/theme/landing/shot-sizes.json', import.meta.url), 'utf8'))
const ids = new Set()
const once = (id) => { if (ids.has(id)) fail(`"${id}" is used twice`); ids.add(id) }
for (const f of FEATURES) once(f.id)
const placed = HEADLINES.flatMap(h => h.subs.flatMap(([, list]) => list))
for (const id of placed) if (!ids.has(id)) fail(`no feature "${id}" to put under a headline`)
for (const id of ids) if (placed.filter(p => p === id).length !== 1) fail(`${id} is not under exactly one headline`)
for (const [old, now] of Object.entries(FOLDED)) { if (!placed.includes(now)) fail(`${old} is folded into "${now}", which isn't there`) }
// Headlines, features and folded features share one set of links.
for (const h of HEADLINES) once(h.id)
for (const old of Object.keys(FOLDED)) once(old)
if (HEADLINES.length >= 20) fail(`${HEADLINES.length} headlines, want fewer than 20`)
const featuresOf = (game) => headlinesOf(game).flatMap(h => h.subs.flatMap(s => s.features))
const used = new Set()
for (const f of ['poe1', 'poe2'].flatMap(g => featuresOf(g))) {
  used.add(f.shot)
  if (!sizes[f.shot]) fail(`${f.id}: no picture ${f.shot}`)
  if (f.text.length > 185) fail(`${f.shot}: the text is ${f.text.length} characters, over three lines`)
}
// A feature that is off keeps its pictures for when it is back on.
const kept = new Set(FEATURES.flatMap(f => [f.poe1 ?? f.both ? `${f.id}-1` : '', f.poe2 ?? f.both ? `${f.id}-2` : '']))
for (const name of Object.keys(sizes)) if (!kept.has(name)) fail(`picture ${name} is under no headline`)

for (const msg of await checkEditor()) fail(msg)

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
      const headlines = headlinesOf(game)
      const ctx = await browser.newContext({ viewport: { width, height }, isMobile: phone, hasTouch: phone })
      const page = await ctx.newPage()
      page.on('pageerror', e => fail(`${name}: ${e.message}`))
      // Vue's hydration mismatches only reach the console.
      page.on('console', m => { if (m.type() === 'error' || /hydration/i.test(m.text())) fail(`${name}: console: ${m.text()}`) })
      await page.goto(`${SITE}?game=${game}`, { waitUntil: 'networkidle' })
      const pressed = () => page.$eval('.picker [aria-pressed="true"]', b => b.textContent.trim())
      if (await pressed() !== (game === 'poe1' ? 'PoE 1' : 'PoE 2')) fail(`${name}: opened on ${await pressed()}`)

      const wide = async (where) => {
        const by = await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)
        if (by > 0) fail(`${name}: ${where} is ${by}px wider than the screen`)
      }
      const top = (sel) => page.$eval(sel, el => el.getBoundingClientRect().top)
      if (await page.locator('.pile .label').count() !== headlines.length) fail(`${name}: want ${headlines.length} labels in the pile`)
      await wide('the closed page')

      // Every headline opens where it was clicked, and closes the one before.
      for (const h of headlines) {
        const head = page.locator(`[id="${h.id}"] h2 button`)
        await head.evaluate(el => el.scrollIntoView({ block: 'center', behavior: 'instant' }))
        const before = await top(`[id="${h.id}"]`)
        await head.click()
        const after = await top(`[id="${h.id}"]`)
        if (Math.abs(after - before) > 2) fail(`${name}: "${h.name}" moved ${Math.round(after - before)}px when it opened`)
        if (await page.locator('.row.open').count() !== 1) fail(`${name}: ${await page.locator('.row.open').count()} headlines are open, want 1`)
        for (const s of h.subs) {
          for (const f of s.features) {
            await page.click(`[id="${h.id}"] a[href="#${f.id}"]`)
            const seen = await page.$eval(`[id="${f.id}"]`, async el => {
              const img = el.querySelector('img')
              img.scrollIntoView({ block: 'center', behavior: 'instant' })
              for (let i = 0; i < 100 && !img.naturalWidth; i++) await new Promise(r => setTimeout(r, 50))
              return { loaded: img.naturalWidth, w: img.clientWidth, others: [...el.parentElement.children].filter(c => c.offsetParent).length, text: el.innerText }
            })
            if (!seen.loaded || seen.w < 60) fail(`${name}: ${f.shot} did not load`)
            if (seen.others !== 1) fail(`${name}: ${seen.others} pictures show at once under ${s.name}`)
            if (!seen.text.includes(f.text)) fail(`${name}: ${f.id} shows another text`)
          }
        }
        await wide(`"${h.name}"`)
      }
      if (new URL(page.url()).hash !== `#${headlines.at(-1).subs.at(-1).features.at(-1).id}`) fail(`${name}: picking a feature left the link at ${page.url()}`)
      const picker = await top('.picker')
      if (picker < 0 || picker > 100) fail(`${name}: the game picker is off screen at the bottom of the page`)

      if (phone) {
        const small = await page.$$eval('.picker button, .nav .btn, .pile .label, .open li a', bs => bs.filter(b => b.offsetParent).map(b => [b.textContent, b.getBoundingClientRect().height]).filter(b => b[1] < 32))
        if (small.length) fail(`${name}: too small to tap: ${small.map(b => b.join(' ')).join(', ')}`)
      }

      // A label in the pile opens its headline just under the bar.
      const last = headlines.at(-2)
      await page.evaluate(() => scrollTo({ top: 0, behavior: 'instant' }))
      await page.click(`.pile a[href="#${last.id}"]`)
      await page.waitForTimeout(1200)
      const at = await top(`[id="${last.id}"]`)
      if (at < 50 || at > height * 0.5) fail(`${name}: "${last.name}" landed at ${Math.round(at)}px, not under the bar`)

      await page.click('.open .shot >> visible=true >> nth=0')
      if (!await page.$eval('dialog.viewer', d => d.open && !!d.querySelector('img'))) fail(`${name}: a picture did not open`)
      await page.keyboard.press('Escape')

      const other = game === 'poe1' ? 'poe2' : 'poe1'
      await page.click(`.picker button:nth-child(${other === 'poe1' ? 1 : 2})`)
      if (new URL(page.url()).searchParams.get('game') !== other) fail(`${name}: picking the other game left the link at ${page.url()}`)
      if (await page.locator('.feature').count() !== featuresOf(other).length) fail(`${name}: picking the other game did not change the features`)
      await ctx.close()
      console.log(`${name}: checked`)
    }
  }
  // Links to a feature only PoE 2 has, to a headline and to a folded feature.
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, reducedMotion: 'reduce' })
  const shownIn = (game, id) => featuresOf(game).some(f => f.id === id) || headlinesOf(game).some(h => h.id === id)
  const only = featuresOf('poe2').findLast(f => !FEATURES.find(x => x.id === f.id).poe1 && !FEATURES.find(x => x.id === f.id).both)
  for (const [game, link, id] of [['poe2', only.id, only.id], ['poe2', 'filter', 'filter'], ['poe1', 'tattoos', FOLDED.tattoos], ['poe1', 'price-check', 'price-check']]) {
    if (!shownIn(game, id)) continue // off or gone
    await page.goto('about:blank')
    await page.goto(`${SITE}?game=${game}#${link}`, { waitUntil: 'networkidle' })
    const at = await page.$eval(`[id="${id}"]`, el => el.offsetParent && el.getBoundingClientRect().top)
    if (at === null || at < 50 || at > 700) fail(`a link to #${link} opened ${at === null ? 'with it closed' : `${Math.round(at)}px from it`}`)
  }
  if (await page.$eval('.pile .label', l => getComputedStyle(l).animationName) !== 'none') fail('reduced motion: labels still drop')
  await browser.close()
} finally {
  server.kill()
}
if (failures.length) process.exit(1)
console.log('Landing page OK at phone and desktop sizes, in both games')
