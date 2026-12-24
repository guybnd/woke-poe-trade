// A stash read an hour ago for the Net worth card's chart (toolbar.mjs, dock-cards/hovers), without an account:
// the files a read leaves behind, and what the reader says of itself. Nobody is signed in and no site is asked.
import fs from 'node:fs'
import path from 'node:path'

const MIN = 60000, NAME = 'Tester#1234'
/** Seven reads, ten minutes apart, each worth more than the one before. */
export function reads (now = Date.now()) {
  return Array.from({ length: 7 }, (_, i) => ({
    at: now - (62 - i * 10) * MIN, chaos: 4000 + i * 150, divine: 150, byCategory: { currency: 4000 + i * 150, fragments: 0, cards: 0, gear: 0, other: 0 },
    netChaos: i ? 150 : null, top: [`${i + 1} × Chaos Orb`]
  }))
}
/** Turns the stash reader on for the start to come. It stays signed out. */
export const readerOn = kept => fs.writeFileSync(path.join(kept, 'personal.flag'), '')
/** The files, before the card opens for the first time. Answers what the reader would say then. */
export function leaveReads (kept, league, points = reads()) {
  const at = points.at(-1).at
  const put = (file, value) => { const f = path.join(kept, file); fs.mkdirSync(path.dirname(f), { recursive: true }); fs.writeFileSync(f, JSON.stringify(value)) }
  put(`woke-personal/stash/${league}.json`, { version: 1, league, account: NAME, listedAt: at, tabs: [{ id: 'aa01', name: 'Currency', type: 'CurrencyStash', colour: null, readAt: at, items: [] }] })
  put(`woke-docs/net-worth/${league}.json`, { days: {}, today: { day: '', points: [] }, countedReadAt: at, lastDiff: null })
  put(`woke-docs/net-worth/${league}-ledger.json`, { points, diffs: [], tabChaos: { prev: {}, last: {} } })
  return { running: false, progress: null, league, account: NAME, lastReadAt: at, waiting: 0, skipped: 0, listed: 1, chosen: 1, error: null }
}
/** Told to the page as the app tells it. */
export const tellPage = status => `window.chrome.webview.dispatchEvent(new MessageEvent('message', { data: ${JSON.stringify(JSON.stringify({ name: 'MAIN->CLIENT::woke-event', payload: { topic: 'stash-reader', data: status } }))} })); 0`

const CARD = '[data-native-card="net-worth"]'
/** What the chart's own little card says, or null. */
export const POINT = `document.querySelector('${CARD} [data-chart-card]')?.textContent.trim().replace(/\\s+/g, ' ') ?? null`
/** The chart, and the words above it that a click does nothing on, as the page has them: \`{ chart, words: [[text, box]] }\`. */
export const LAYOUT = `(() => {
  const card = document.querySelector('${CARD}'), chart = card?.querySelector('[data-ledger-chart]')
  if (!chart) return null
  const box = r => [r.x, r.y, r.width, r.height], words = [], top = chart.getBoundingClientRect().y
  const all = document.createTreeWalker(card, NodeFilter.SHOW_TEXT), range = document.createRange()
  while (all.nextNode()) {
    const text = all.currentNode.textContent.trim()
    if (!text || chart.contains(all.currentNode)) continue
    range.selectNodeContents(all.currentNode)
    const r = range.getBoundingClientRect()
    if (r.width > 1) words.push([text, box(r), r.bottom <= top && !all.currentNode.parentElement.closest('button, [role=button], label')])
  }
  return { chart: box(chart.getBoundingClientRect()), words }
})()`
/**
 * Where the chart is on the screen: the page's words found again among those the app drew.
 * `drawn`: `[[text, box]]`. Null when fewer than two of them are there, or they don't agree.
 */
export function chartOnScreen (layout, drawn) {
  const once = (list, t) => { const f = list.filter(w => w[0] === t); return f.length === 1 ? f[0][1] : null }
  const pairs = layout.words.flatMap(([t]) => { const a = once(layout.words, t), b = once(drawn, t); return a && b ? [[a, b]] : [] })
  if (pairs.length < 2) return null
  pairs.sort((a, b) => a[0][1] - b[0][1])
  const mid = r => r[1] + r[3] / 2, [a, b] = pairs[0], [c, d] = pairs.at(-1)
  if (mid(c) - mid(a) < 20) return null
  const by = (mid(d) - mid(b)) / (mid(c) - mid(a)), left = b[0] - a[0] * by, top = mid(b) - mid(a) * by
  if (!(by > 0.3 && by < 5) || pairs.some(([p, q]) => Math.abs(p[0] * by + left - q[0]) > 12 * by || Math.abs(mid(p) * by + top - mid(q)) > 12 * by)) return null
  const beside = layout.words.find(w => w[2] && once(drawn, w[0]))
  return { chart: layout.chart.map((v, i) => v * by + (i === 0 ? left : i === 1 ? top : 0)), beside: beside ? once(drawn, beside[0]) : null }
}
