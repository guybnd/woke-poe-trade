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
      if (n.textContent?.includes('Testleague')) n.textContent = n.textContent.replaceAll('Testleague', 'Allflame')
    }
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
    for (const d of document.querySelectorAll('[data-dock]')) add(`dock:${(d as HTMLElement).dataset.dock}`, inner(d))
    return out
  })
  fs.mkdirSync(siteDir, { recursive: true })
  const file = path.join(siteDir, `${snapSlug(spec)}--${snapSlug(name)}`)
  // WebP straight from Chromium: a full PNG at this size takes seconds to encode.
  const cdp = await page.context().newCDPSession(page)
  const { data } = await cdp.send('Page.captureScreenshot', { format: 'webp', quality: 94 })
  await cdp.detach()
  fs.writeFileSync(`${file}.webp`, Buffer.from(data, 'base64'))
  fs.writeFileSync(`${file}.json`, JSON.stringify([...extra, ...boxes]))
}
