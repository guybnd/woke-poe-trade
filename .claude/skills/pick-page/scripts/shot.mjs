// Screenshot a local HTML file or URL.
// node shot.mjs <page.html|url> <out.png> [width] [height] [--full]
import path from 'path'; import { pathToFileURL } from 'url'; import { chromium, launchOpts } from './playwright.mjs'
const args = process.argv.slice(2).filter(a => a !== '--full')
const full = process.argv.includes('--full')
const [src, out, w = '1280', h = '900'] = args
if (!src || !out) { console.error('usage: shot.mjs <page.html|url> <out.png> [width] [height] [--full]'); process.exit(2) }
const url = /^https?:|^file:/.test(src) ? src : pathToFileURL(path.resolve(src)).href
const b = await chromium().launch(launchOpts)
try {
  const p = await b.newPage({ viewport: { width: +w, height: +h } })
  const errs = []; p.on('pageerror', e => errs.push(e.message))
  await p.goto(url, { waitUntil: 'networkidle', timeout: 30000 })
  await p.screenshot({ path: out, fullPage: full })
  console.log('saved', out, errs.length ? 'page errors: ' + errs.join(' | ') : '')
} finally { await b.close() }
