// The website's pictures come from the specs' own snapshots: with
// WOKE_SITE_SHOTS=<folder> every overlay.snap() is also saved there at double
// resolution, with the boxes of what is on screen (windows, tooltips, cards)
// beside it. docs/scripts/site-shots.mjs crops the ones the site shows
// (docs/.vitepress/theme/landing/shots.json) out of that folder.
import fs from 'fs'
import path from 'path'
import type { Page } from '@playwright/test'

export interface SnapBox { kind: string, x: number, y: number, w: number, h: number }

export const siteDir = process.env.WOKE_SITE_SHOTS ?? null
export const snapSlug = (s: string) => s.replace(/[^\w-]+/g, '-').replace(/^-|-$/g, '').slice(0, 70)

export async function saveSiteSnap (page: Page, spec: string, name: string, extra: SnapBox[] = []) {
  if (!siteDir) return
  await page.waitForTimeout(400)
  // Item art comes from web.poecdn.com: give it a moment, once per picture.
  await page.waitForFunction(() => [...document.images].every(i => i.complete), null, { timeout: 6000 }).catch(() => {})
  const boxes = await page.evaluate(() => {
    for (const img of document.images) if (img.complete && !img.naturalWidth) img.style.visibility = 'hidden'
    // The test app's league, named as a real one.
    const walk = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT)
    for (let n = walk.nextNode(); n; n = walk.nextNode()) {
      if (/Testleague|Dawn of the Hunt/.test(n.textContent ?? '')) n.textContent = n.textContent!.replaceAll('Testleague', 'Allflame').replaceAll('Dawn of the Hunt', 'Conquerors of Wraeclast')
    }
    // The test app answers on a port of its own, which the app warns about.
    for (const n of document.querySelectorAll('[data-w-popup][role="alert"]')) if (/using this app.s port/.test(n.textContent ?? '')) (n as HTMLElement).style.display = 'none'
    const out: SnapBox[] = []
    const vw = innerWidth
    const vh = innerHeight
    const seen = (el: Element) => {
      const r = el.getBoundingClientRect()
      const s = getComputedStyle(el)
      return r.width > 8 && r.height > 8 && r.right > 0 && r.bottom > 0 && r.x < vw && r.y < vh && s.visibility !== 'hidden' && s.opacity !== '0'
    }
    // A widget's root can be as big as the page: what it shows is its children's boxes.
    const inner = (el: Element, depth = 0): DOMRect[] => {
      const r = el.getBoundingClientRect()
      // A root of no size (or one with display: contents) still has children on screen.
      if (r.width < 9 || r.height < 9) return depth > 6 ? [] : [...el.children].flatMap(c => inner(c, depth + 1))
      if (!seen(el)) return []
      if ((r.width < vw * 0.97 || r.height < vh * 0.9) || depth > 6) return [r]
      return [...el.children].flatMap(c => inner(c, depth + 1))
    }
    const add = (kind: string, rects: DOMRect[]) => {
      if (!rects.length) return
      const x = Math.max(0, Math.min(...rects.map(r => r.x)))
      const y = Math.max(0, Math.min(...rects.map(r => r.y)))
      out.push({ kind, x, y, w: Math.min(vw, Math.max(...rects.map(r => r.right))) - x, h: Math.min(vh, Math.max(...rects.map(r => r.bottom))) - y })
    }
    for (const w of document.querySelectorAll('[id^="widget-"]')) add((w as HTMLElement).dataset.wmType ?? 'widget', inner(w))
    for (const t of document.querySelectorAll('[role="tooltip"]')) add('tooltip', inner(t))
    for (const d of document.querySelectorAll('[role="dialog"]')) add('dialog', inner(d))
    for (const d of document.querySelectorAll('[role="menu"], [role="listbox"]')) add('menu', inner(d))
    // The open card of a dock icon, and other small windows over the game.
    for (const d of document.querySelectorAll('[data-w-popup]')) add(d.closest('[data-dock]') ? 'card' : 'popup', inner(d))
    for (const d of document.querySelectorAll('[data-dock]')) add(`dock:${(d as HTMLElement).dataset.dock}`, inner(d))
    // The page itself, which not every spec has at 1920x1080.
    out.push({ kind: 'page', x: 0, y: 0, w: vw, h: vh })
    return out
  })
  fs.mkdirSync(siteDir, { recursive: true })
  const file = path.join(siteDir, `${snapSlug(spec)}--${snapSlug(name)}`)
  // WebP straight from Chromium: a full PNG at this size takes seconds to encode.
  const cdp = await page.context().newCDPSession(page)
  // The clip's scale draws the page again at twice the size, whatever the screen's own ratio.
  const page0 = boxes.at(-1)!
  const { data } = await cdp.send('Page.captureScreenshot', { format: 'webp', quality: 92, clip: { x: 0, y: 0, width: page0.w, height: page0.h, scale: 2 } })
  await cdp.detach()
  fs.writeFileSync(`${file}.webp`, Buffer.from(data, 'base64'))
  fs.writeFileSync(`${file}.json`, JSON.stringify([...extra, ...boxes]))
}

// ---- What the pictures' runs change in the app's world (never in a normal run) ----

// Quick search opens wide enough for a 1920 px screen; on a website's card
// that is unreadable. This is the window as a player can size it.
const SITE_CSS = '[data-w-panel]:has([data-search-palette]) { width: 47rem !important; height: 38rem !important; }'

// The specs' PoE 2 league (poe2-world.ts), and the one poe.ninja's prices come from.
const POE2_LEAGUE = 'Dawn of the Hunt'
const NINJA_POE2_LEAGUE = 'Conquerors of Wraeclast'
const saved = new Map<string, Promise<string>>()

// poe.ninja's PoE 2 reply for a request the app makes, from today's league.
export async function liveNinjaPoe2 (requestUrl: string): Promise<string> {
  const url = new URL(requestUrl.slice(requestUrl.indexOf('poe.ninja/')).replace(/^/, 'https://'))
  url.searchParams.set('league', NINJA_POE2_LEAGUE)
  const key = url.href
  if (!saved.has(key)) {
    saved.set(key, fetch(key).then(async r => {
      if (!r.ok) throw new Error(`poe.ninja answered ${r.status}`)
      return await r.text()
    }))
  }
  return await saved.get(key)!
}

export async function siteWorld (page: Page, game: 'poe1' | 'poe2', config: any) { // eslint-disable-line @typescript-eslint/no-explicit-any
  if (!siteDir) return
  await page.addInitScript(css => {
    document.addEventListener('DOMContentLoaded', () => { document.head.append(Object.assign(document.createElement('style'), { textContent: css })) })
  }, SITE_CSS)
  if (game !== 'poe2') return
  // Not every spec has a league, and without one there are no prices.
  config.woke.poe2 = { leagueId: POE2_LEAGUE, ...config.woke.poe2 }
  // On the context, so a spec's own routes (on the page) come first.
  await page.context().route('**/api/trade2/data/leagues', route => route.fulfill({
    json: { result: ['Standard', POE2_LEAGUE, 'Hardcore'].map(id => ({ id, realm: 'poe2', text: id })) }
  }))
  await page.context().route('**/poe.ninja/poe2/api/economy/**', async route => {
    try {
      await route.fulfill({ contentType: 'application/json', body: await liveNinjaPoe2(route.request().url()) })
    } catch { await route.fallback() }
  })
}
