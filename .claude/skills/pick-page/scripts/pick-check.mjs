// Check a pick page before publishing: every option click must save.
// node pick-check.mjs <page.html>
// Loads the page with a stand-in db, clicks every button that has data-q,
// types in every textarea with data-note, and fails when a question saved
// nothing, a script error fired, or a click threw.
import path from 'path'; import { pathToFileURL } from 'url'; import { chromium, launchOpts } from './playwright.mjs'
const file = process.argv[2]
if (!file) { console.error('usage: pick-check.mjs <page.html>'); process.exit(2) }
const b = await chromium().launch(launchOpts)
let fail = 0
try {
  const p = await b.newPage({ viewport: { width: 1280, height: 900 } })
  const errs = []; p.on('pageerror', e => errs.push(e.message))
  await p.addInitScript(() => {
    const writes = []; window.__writes = writes
    const docRef = (c, id) => ({
      id,
      set: async v => { writes.push({ c, id, v }) },
      update: async v => { writes.push({ c, id, v }) },
      get: async () => ({ exists: false, data: () => undefined }),
      ['del' + 'ete']: async () => {},
    })
    const coll = c => ({
      doc: id => docRef(c, id),
      onSnapshot: cb => { setTimeout(() => cb({ docs: [], size: 0, empty: true, forEach() {} }), 0); return () => {} },
      get: async () => ({ docs: [], forEach() {} }),
      where() { return this }, orderBy() { return this }, limit() { return this },
    })
    const db = { collection: coll, doc: p => { const i = p.lastIndexOf('/'); return docRef(p.slice(0, i), p.slice(i + 1)) } }
    const user = { id: async () => 'u1', me: async () => ({ id: 'u1' }), isOwner: async () => true, canEdit: async () => true, can: async () => true }
    const sent = []; window.__sent = sent
    const comments = { canSendToClaude: async () => 'available', anchorFor: async () => ({ path: 'x' }), sendToClaude: async t => { sent.push(t); return { threadId: 't', commentId: 'c' } } }
    window.claude = { use: async n => (n === 'db' ? db : n === 'user' ? user : n === 'comments' ? comments : null) }
  })
  await p.goto(pathToFileURL(path.resolve(file)).href, { waitUntil: 'load', timeout: 30000 })
  await p.waitForTimeout(300)
  const qs = await p.$$eval('[data-q]', els => [...new Set(els.map(e => e.dataset.q))])
  if (!qs.length) { console.log('FAIL no buttons with data-q found'); fail++ }
  for (const q of qs) {
    for (const o of await p.$$(`[data-q="${q}"]`)) {
      try { await o.scrollIntoViewIfNeeded(); await o.click({ timeout: 3000 }) }
      catch (e) { console.log(`FAIL ${q}: click threw ${e.message.split('\n')[0]}`); fail++ }
    }
  }
  const notes = await p.$$('textarea[data-note]')
  for (const t of notes) { await t.fill('pick-check'); await t.evaluate(el => { el.dispatchEvent(new Event('change')); el.blur() }) }
  await p.waitForTimeout(1500)
  const writes = await p.evaluate(() => window.__writes)
  for (const q of qs) if (!writes.some(x => x.id === q && x.v && x.v.pick != null)) { console.log(`FAIL ${q}: no pick saved`); fail++ }
  const noteIds = await p.$$eval('textarea[data-note]', els => els.map(e => e.dataset.note))
  for (const n of noteIds) if (!writes.some(x => x.id === n && x.v && x.v.note != null)) { console.log(`FAIL note ${n}: comment not saved`); fail++ }
  if (qs.includes('done')) {
    const sent = await p.evaluate(() => window.__sent)
    if (!sent.length) { console.log('FAIL done: Done did not send the picks to Claude (comments.sendToClaude)'); fail++ }
    else if (!/Picks:/.test(sent[0].text || '')) { console.log('FAIL done: sent text has no picks line'); fail++ }
  } else console.log('WARN no Done button (data-q="done"): Claude only learns of picks by polling')
  const other = [...new Set(writes.filter(x => x.c !== 'choice').map(x => x.c))]
  if (other.length) console.log(`WARN writes outside choice/: ${other.join(', ')}`)
  for (const e of errs) { console.log('FAIL script error: ' + e); fail++ }
  console.log(fail ? `${fail} problem(s)` : `OK ${qs.length} questions, ${notes.length} comment boxes, ${writes.length} writes`)
} finally { await b.close() }
process.exit(fail ? 1 : 0)
