// With every tool closed for a while the app would rather have a new page than
// this one, which keeps what each tool that was open needed: a new one takes a
// third of the memory. Not while this one holds what the next can't know. Read
// by shim.js; tested in renderer/test/woke/native-holds.test.ts.
function workInHand ({ sites }) {
  // What was left in a search box is no longer missed then.
  const LINE_KEPT = 10 * 60_000
  // One thing written down is often followed by the next.
  const QUIET = 3000
  const typed = new Map()
  let busy = 0
  let last = -Infinity
  const begin = () => { busy++ }
  const end = () => { busy--; last = performance.now() }

  const isLine = el => el instanceof HTMLInputElement && ['text', 'search', 'url', 'email', 'tel', 'password'].includes(el.type)
  const isPage = el => el instanceof HTMLTextAreaElement || el.isContentEditable
  const left = el => el.isConnected && !!(el.value ?? el.textContent).trim()
  window.addEventListener('input', e => {
    if (!isLine(e.target) && !isPage(e.target)) return
    for (const el of typed.keys()) if (!el.isConnected) typed.delete(el)
    typed.set(e.target, performance.now())
  }, true)

  // What is being written down, here or by asking the app or a site.
  const open = IDBDatabase.prototype.transaction
  IDBDatabase.prototype.transaction = function (...args) {
    const t = open.apply(this, args)
    if (t.mode !== 'readonly') {
      begin()
      for (const over of ['complete', 'abort']) t.addEventListener(over, end, { once: true })
    }
    return t
  }
  const ask = window.fetch
  window.fetch = function (...args) {
    const answer = ask.apply(this, args)
    begin()
    answer.then(end, end)
    return answer
  }

  // Asked of the app over its line, by the number of the question. One that never comes keeps
  // the page no longer than it waits for it itself: 30 s for most, minutes for these.
  const WAITS = 1
  const LONG = { 'stash-sign-in': 30, 'stash-reader-read': 15, 'stash-tab-list': 5, 'live-data-check': 2, 'game-log-range': 2 }
  const asked = new Map()

  /** What keeps this page, for the log; null: nothing. */
  const holds = () => {
    const now = performance.now()
    for (const [el, at] of typed) if (left(el) && (isPage(el) || now - at < LINE_KEPT)) return 'something typed'
    if (sites().some(s => s.url && s.url !== s.src)) return 'a site'
    for (const [id, until] of asked) if (now >= until) asked.delete(id)
    if (busy > 0 || asked.size || now - last < QUIET) return 'something on its way'
    return null
  }
  holds.asked = text => {
    const [, id, op] = /^\{"name":"CLIENT->MAIN::woke-request","payload":\{"id":(\d+),"op":"([^"]+)"/.exec(text) ?? []
    if (id) asked.set(id, performance.now() + (LONG[op] ?? WAITS) * 60_000)
  }
  holds.heard = text => {
    const id = /^\{"name":"MAIN->CLIENT::woke-response","payload":\{"id":(\d+)/.exec(text)?.[1]
    if (id && asked.delete(id)) last = performance.now()
  }
  return holds
}
