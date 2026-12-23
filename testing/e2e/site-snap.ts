// The website's pictures come from the specs' own snapshots: with
// WOKE_SITE_SHOTS=<folder> every overlay.snap() is also saved there at double
// resolution, with the boxes of what is on screen (windows, tooltips, cards)
// beside it. docs/scripts/site-shots.mjs crops the ones the site shows
// (docs/.vitepress/theme/landing/shots.json) out of that folder.
import fs from 'fs'
import path from 'path'
import { fileURLToPath } from 'url'
import type { Page } from '@playwright/test'
import { POE2_ITEM_TYPES, dressFetch, fillDense, learn } from './site-dress'
import type { DressState } from './site-dress'

export interface SnapBox { kind: string, x: number, y: number, w: number, h: number }

export const siteDir = process.env.WOKE_SITE_SHOTS ?? null
export const snapSlug = (s: string) => s.replace(/[^\w-]+/g, '-').replace(/^-|-$/g, '').slice(0, 70)

// Parts of a window a picture shows, by selector (`el` in shots.json): their
// boxes are saved with the snapshot, so a crop follows the window's own edges.
const SHOTS = fileURLToPath(new URL('../../docs/.vitepress/theme/landing/shots.json', import.meta.url))
// `css` is laid on for the picture alone: a list with nothing in it left out, a
// window as high as what it shows.
interface ShotDef { from?: string, el?: string | string[], css?: string, crop?: unknown }
// The icon row's grip and the mark on the checked item aren't part of a price check.
const CHECK_CSS = '[data-dock-row], [data-check-circle] { visibility: hidden !important; }'
const CSS: Record<string, string> = {
  // A search that found nothing says nothing about the feature.
  'no results': '#price-window div:has(> .w-pc-toolbar) { display: none !important; }',
  'no tooltip': '[role="tooltip"] { display: none !important; }',
  // Tooltips kept on screen, without the search they came from.
  'only kept tooltips': '[id^="widget-"] { visibility: hidden !important; } [data-tip-parked] { visibility: visible !important; }',
  // A dock card on its own, and the glance bar on its own.
  'no glance bar': '[data-glance-bar], [data-dock-shelf] { display: none !important; }',
  'no dock': '[data-dock-row], [data-dock] { visibility: hidden !important; }',
  // The one that stays, without what opened over it.
  'pinned tooltip': '[role="tooltip"]:not([data-tip-pinned]) { display: none !important; }',
  // The Craft window as a player can size it: its lists in one column, readable on a card.
  'narrow craft': '[data-craft] { width: 62rem !important; }',
  // Quick search with one short answer.
  'low search': '[data-w-panel]:has([data-search-palette]) { height: 21rem !important; }',
  'mid search': '[data-w-panel]:has([data-search-palette]) { height: 29rem !important; }'
}
let shots: ShotDef[] | null = null
const shotsOf = (from: string) => (shots ??= Object.values(JSON.parse(fs.readFileSync(SHOTS, 'utf8'))) as ShotDef[])
  .filter(d => d.from?.replace(/^defaults\//, '') === from)

export async function saveSiteSnap (page: Page, spec: string, name: string, extra: SnapBox[] = []) {
  if (!siteDir) return
  await page.waitForTimeout(400)
  // Item art comes from web.poecdn.com: give it a moment, once per picture.
  await page.waitForFunction(() => [...document.images].every(i => i.complete), null, { timeout: 6000 }).catch(() => {})
  const from = `${snapSlug(spec)}--${snapSlug(name)}`
  const defs = shotsOf(from)
  const css = [...new Set(defs.flatMap(d => [d.css ? CSS[d.css] ?? d.css : '', /^(check\+?|all)$/.test(String(d.crop)) ? CHECK_CSS : '']))].filter(Boolean).join('\n')
  const style = css ? await page.addStyleTag({ content: css }) : null
  if (style) await page.waitForTimeout(300)
  const { boxes, outline } = await page.evaluate(({ els, poe2 }) => {
    for (const img of document.images) if (img.complete && !img.naturalWidth) img.style.visibility = 'hidden'
    // The test app's league, named as a real one.
    const walk = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT)
    for (let n = walk.nextNode(); n; n = walk.nextNode()) {
      if (/Testleague|Dawn of the Hunt/.test(n.textContent ?? '')) n.textContent = n.textContent!.replaceAll('Testleague', 'Covens').replaceAll('Dawn of the Hunt', 'Conquerors of Wraeclast')
      // The price check's title has room for a league's first word only.
      if (poe2 && /^\s*(Dawn|Standard)\s*$/.test(n.textContent ?? '') && n.parentElement?.closest('#price-window')) n.textContent = 'Conquerors'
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
    // What shows of an element: the lists around it that scroll cut it off.
    const shown = (el: Element): DOMRect => {
      let { left, top, right, bottom } = el.getBoundingClientRect()
      for (let p = el.parentElement; p; p = p.parentElement) {
        if (getComputedStyle(p).overflow === 'visible') continue
        const r = p.getBoundingClientRect()
        left = Math.max(left, r.left); top = Math.max(top, r.top); right = Math.min(right, r.right); bottom = Math.min(bottom, r.bottom)
      }
      return new DOMRect(left, top, Math.max(0, right - left), Math.max(0, bottom - top))
    }
    for (const sel of els) {
      const all = [...document.querySelectorAll(sel)].filter(seen)
      const boxesOf = () => all.map(shown).filter(r => r.width > 8 && r.height > 8)
      let hit = boxesOf()
      // Further down its list than what shows: bring it up.
      if (!hit.length && all.length) {
        let list = all[0].parentElement
        while (list && !(/auto|scroll/.test(getComputedStyle(list).overflowY) && list.scrollHeight > list.clientHeight)) list = list.parentElement
        if (list) list.scrollTop += all[0].getBoundingClientRect().top - list.getBoundingClientRect().top
        hit = boxesOf()
      }
      if (hit.length) add(`el:${sel}`, hit)
    }
    // Every part big enough to crop to, to pick an `el` from without the app.
    const outline: string[] = []
    const list = (el: Element, depth: number) => {
      for (const c of el.children) {
        // A widget's root has no size of its own, but its window has.
        if (c.tagName === 'svg' || getComputedStyle(c).visibility === 'hidden') continue
        if (!seen(c)) { list(c, depth); continue }
        const r = shown(c)
        if (r.width >= 60 && r.height >= 14) {
          const data = [...c.attributes].filter(a => /^(data-(?!v-)|role|id$|aria-label$)/.test(a.name)).map(a => a.value ? `[${a.name}=${a.value.slice(0, 40)}]` : `[${a.name}]`).join('')
          outline.push(`${' '.repeat(depth)}${c.tagName.toLowerCase()}${data}.${[...c.classList].slice(0, 6).join('.')} ${[r.x, r.y, r.width, r.height].map(Math.round).join(',')} ${(c as HTMLElement).innerText?.replace(/\s+/g, ' ').slice(0, 40) ?? ''}`)
        }
        list(c, depth + 1)
      }
    }
    list(document.body, 0)
    // The page itself, which not every spec has at 1920x1080.
    out.push({ kind: 'page', x: 0, y: 0, w: vw, h: vh })
    return { boxes: out, outline }
  }, { els: defs.flatMap(d => d.el ?? []), poe2: /poe2/i.test(from) })
  fs.mkdirSync(siteDir, { recursive: true })
  const file = path.join(siteDir, from)
  // WebP straight from Chromium: a full PNG at this size takes seconds to encode.
  const cdp = await page.context().newCDPSession(page)
  // The clip's scale draws the page again at twice the size, whatever the screen's own ratio.
  const page0 = boxes.at(-1)!
  const { data } = await cdp.send('Page.captureScreenshot', { format: 'webp', quality: 92, clip: { x: 0, y: 0, width: page0.w, height: page0.h, scale: 2 } })
  await cdp.detach()
  await style?.evaluate(el => { (el as Element).remove() })
  fs.writeFileSync(`${file}.webp`, Buffer.from(data, 'base64'))
  fs.writeFileSync(`${file}.json`, JSON.stringify([...extra, ...boxes]))
  fs.writeFileSync(`${file}.outline.txt`, outline.join('\n'))
}

// ---- What the pictures' runs change in the app's world (never in a normal run) ----

// Quick search opens wide enough for a 1920 px screen; on a website's card
// that is unreadable. This is the window as a player can size it.
const SITE_CSS = '[data-w-panel]:has([data-search-palette]) { width: 47rem !important; height: 38rem !important; }' +
  // A key pressed after a click draws the keyboard's focus frame around the button.
  ' :is(button, a, [role="tab"]):focus-visible { outline: none !important; }'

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

// PoE 2's week of prices, which the app keeps itself, one row a day it ran:
// worked back from poe.ninja's own 7-day line, so charts and changes have one.
const PRICE_TYPES = ['Currency', 'Runes', 'Essences', 'Fragments', 'SoulCores', 'UncutGems', 'Ritual', 'Delirium', 'Breach', 'Abyss', 'Expedition', 'LineageSupportGems', 'Idols', ...Object.keys(POE2_ITEM_TYPES)]
let week: Promise<string> | null = null
async function poe2Week (): Promise<string> {
  const days = Array.from({ length: 6 }, (_, i) => new Date(Date.now() - (6 - i) * 86_400_000).toISOString().slice(0, 10))
  const prices: Record<string, number[]> = {}
  for (const type of PRICE_TYPES) {
    const exchange = !POE2_ITEM_TYPES[type]
    const url = `https://poe.ninja/poe2/api/economy/${exchange ? 'exchange/current/overview' : 'stash/current/item/overview'}?league=x&type=${type}`
    const body = await liveNinjaPoe2(url).then(JSON.parse).catch(() => null)
    const names = new Map((body?.items ?? []).map((i: { id: string, name: string }) => [i.id, i.name]))
    for (const line of body?.lines ?? []) {
      const move: Array<number | null> = (line.sparkline ?? line.sparkLine)?.data ?? []
      const name = line.name ?? names.get(line.id)
      if (!name || move.length !== 7 || move.some(v => v == null)) continue
      const today = line.primaryValue * body.core.rates.chaos
      prices[`${POE2_ITEM_TYPES[type] ?? type}|${name}|`] = move.slice(0, 6).map(v => today * (1 + v! / 100) / (1 + move[6]! / 100))
    }
  }
  return JSON.stringify({ days, prices })
}

export async function siteWorld (page: Page, game: 'poe1' | 'poe2', config: any, state: DressState) { // eslint-disable-line @typescript-eslint/no-explicit-any
  if (!siteDir) return
  await page.addInitScript(css => {
    document.addEventListener('DOMContentLoaded', () => { document.head.append(Object.assign(document.createElement('style'), { textContent: css })) })
  }, SITE_CSS)
  if (game !== 'poe2') {
    // The checks' own recording has a few dozen rows: today's list goes under them.
    if (!state.ownPrices) await page.context().route('**/dense/overviews*', async route => {
      try {
        const body = await fillDense(await (await route.fetch()).json())
        learn(state, body)
        await route.fulfill({ json: body })
      } catch { await route.fallback() }
    })
    // The recorded listings, for the specs that set none of their own.
    await page.context().route('**/api/trade/fetch/**', async route => {
      try {
        const reply = await route.fetch()
        await route.fulfill({ response: reply, json: dressFetch(await reply.json(), state, true) })
      } catch { await route.fallback() }
    })
    return
  }
  // Not every spec has a league, and without one there are no prices.
  config.woke.poe2 = { leagueId: POE2_LEAGUE, ...config.woke.poe2 }
  week ??= poe2Week()
  await page.addInitScript(([key, days]) => {
    // A frame with no address has no storage.
    try { if (!localStorage.getItem(key)) localStorage.setItem(key, days) } catch {}
  }, [`woke.poe2.priceDays.${POE2_LEAGUE}`, await week])
  // On the context, so a spec's own routes (on the page) come first.
  await page.context().route('**/api/trade2/data/leagues', route => route.fulfill({
    json: { result: ['Standard', POE2_LEAGUE, 'Hardcore'].map(id => ({ id, realm: 'poe2', text: id })) }
  }))
  await page.context().route('**/poe.ninja/poe2/api/economy/**', async route => {
    try {
      const body = await liveNinjaPoe2(route.request().url())
      if (/\/overview/.test(route.request().url())) learn(state, JSON.parse(body))
      await route.fulfill({ contentType: 'application/json', body })
    } catch { await route.fallback() }
  })
}
