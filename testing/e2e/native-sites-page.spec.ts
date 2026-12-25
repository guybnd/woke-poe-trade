// The page the native app's browser has when it only shows other sites
// (spike/native/crates/pages/src/sites.html): what it says to the app, and what
// it answers. The app's side of the same words: crates/pages/src/lib.rs,
// `the_page_for_sites_is_served_and_understood`.
import fs from 'fs'
import { fileURLToPath } from 'url'
import { test, expect } from '@playwright/test'

const PAGE = fs.readFileSync(fileURLToPath(new URL('../../spike/native/crates/pages/src/sites.html', import.meta.url)), 'utf8')
const SITE = 'https://woke.invalid'
const UP = '{"name":"CLIENT->MAIN::used-recently","payload":null}'

/* eslint-disable @typescript-eslint/no-explicit-any */
test('says it is there once the app knows it loads, and holds nothing', async ({ page }) => {
  const asked: string[] = []
  let config = () => {}
  const known = new Promise<void>(resolve => { config = resolve })
  await page.route('**/*', async route => {
    const url = route.request().url()
    asked.push(url.replace(SITE, ''))
    if (url === SITE + '/config') { await known; return route.fulfill({ json: { contents: '{}' } }) }
    // As the app serves it (`sites_page`).
    await route.fulfill({ body: PAGE, contentType: 'text/html; charset=utf-8', headers: { 'Content-Security-Policy': "default-src 'none'; script-src 'unsafe-inline'; connect-src 'self'" } })
  })
  await page.addInitScript(() => {
    const app: any = new EventTarget(), w = window as any
    w.said = []
    app.postMessage = (text: string) => { w.said.push(text) }
    w.tell = (data: unknown) => { w.said.length = 0; app.dispatchEvent(new MessageEvent('message', { data })); return w.said.slice() }
    w.chrome = Object.assign(w.chrome ?? {}, { webview: app })
  })
  const wrong: string[] = []
  page.on('pageerror', e => wrong.push(String(e)))
  page.on('console', m => { if (m.type() === 'error') wrong.push(m.text()) })
  await page.goto(SITE + '/sites.html')
  const said = () => page.evaluate(() => (window as any).said as string[])
  // The app takes its sites for gone at the first word, and for possible at the second.
  await page.waitForTimeout(200)
  expect(await said()).toEqual(['!{"line":true}'])
  config()
  await expect.poll(said).toEqual(['!{"line":true}', UP])
  expect(asked).toEqual(['/sites.html', '/config'])

  const tell = (data: unknown) => page.evaluate(d => (window as any).tell(d) as string[], data)
  expect(await tell('{"name":"MAIN->CLIENT::config-flush","payload":null}')).toEqual(['{"name":"CLIENT->MAIN::config-flushed","payload":null}'])
  expect(await tell('!{"fresh":true}')).toEqual(['!{"fresh":true,"holds":null}'])
  // What else the app says to every page is nothing to it.
  for (const other of ['{"name":"MAIN->OVERLAY::focus-change","payload":{"game":false,"overlay":true}}', '!{"look":{}}', '!{"key":"Escape"}', { odd: true }]) expect(await tell(other)).toEqual([])
  expect(wrong).toEqual([])
})
