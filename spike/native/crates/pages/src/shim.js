// Runs before today's page. Its line to the app goes through the browser's
// message channel; the app hears which windows show, and where. What the page
// had from Electron alone is here: <webview>, places in screen pixels, and a
// price check asked for from inside a tool.
(() => {
  const { key, native, alone } = /*setup*/{ key: null, native: [], alone: [] }
  // renderer/src/web/woke/shared/native.ts reads it.
  window.wokeNative = native
  window.wokeAlone = alone
  // What the page before this one said was heard (the same file).
  window.wokeHeard = /*heard*/undefined
  const own = 'wss://woke.invalid/events'
  const app = window.chrome.webview
  const say = text => { app.postMessage(text) }
  const tellApp = what => { say('!' + JSON.stringify(what)) }
  // A price alert (market/WidgetMarketTracker.vue) comes from the icon by the
  // clock: the browser itself may show none, whoever asks.
  window.Notification = class {
    static permission = 'granted'
    static async requestPermission () { return 'granted' }
    constructor (title, { body = '' } = {}) { tellApp({ alert: String(title), body: String(body) }) }
    close () {}
  }
  let overlayKey = key
  let panelKeys = new Set()
  const post = window.setTimeout
  /*unsaved*/
  /*holds*/
  const holds = workInHand({ sites: () => [...sites.values()] })

  // ---- The line to the app ----

  // The app counts in real pixels from the page's corner, the page in its own
  // from the screen's.
  const toApp = p => ({ x: (p.x - window.screenX) * devicePixelRatio, y: (p.y - window.screenY) * devicePixelRatio })
  const fromApp = p => ({ x: window.screenX + p.x / devicePixelRatio, y: window.screenY + p.y / devicePixelRatio })

  const readAhead = {
    'OVERLAY->MAIN::woke-panel-keys': p => { panelKeys = new Set(p.keys) },
    'CLIENT->MAIN::update-host-config': p => { overlayKey = p.overlayKey }
  }

  // The last of the app's settings that came here, by its number (app/src/held.rs). The
  // payload ends the text, and a save is too long to be written anew for this.
  let seen = 0
  const withSeen = text => seen && text.endsWith('}}') ? `${text.slice(0, -2)},"seen":${seen}}}` : text

  const Real = window.WebSocket
  class Line {
    readyState = 0
    constructor () {
      app.addEventListener('message', e => {
        if (typeof e.data !== 'string') return
        if (e.data[0] === '!') { const said = JSON.parse(e.data.slice(1)); if (said.has) this.kept.has(said.has); else heard(said); return }
        holds.heard(e.data)
        if (/^\{"name":"MAIN->(CLIENT::config-changed|OVERLAY::woke-dock)"/.test(e.data)) { told = performance.now(); files.length = 0 }
        let text = e.data
        if (text.includes('"px":')) {
          const event = JSON.parse(text)
          if (event.payload?.px) event.payload.position = fromApp(event.payload.px)
          text = JSON.stringify(event)
        }
        if (text.startsWith('{"name":"MAIN->CLIENT::config-changed"')) { const { contents, ...of } = JSON.parse(text).payload; seen = of.nth ?? seen; this.kept.came(contents, of) }
        else this.onmessage?.({ data: text })
      })
      const hear = (name, payload) => { this.onmessage?.({ data: JSON.stringify({ name, payload }) }) }
      this.kept = unsavedKept({
        hear: contents => { hear('MAIN->CLIENT::config-changed', { contents }) },
        tell: {
          theirs: contents => { for (const kind of opensNatively(contents)) asked.add(kind) },
          ask: () => { hear('MAIN->CLIENT::config-flush', null) },
          save: contents => { say(withSeen(JSON.stringify({ name: 'CLIENT->MAIN::save-config', payload: { contents, isTemporary: false, quiet: true } }))) }
        }
      })
      post(() => { this.readyState = 1; tellApp({ line: true }); this.onopen?.() })
    }

    send (text) {
      const name = /^\{"name":"([^"]+)"/.exec(text)?.[1]
      if (name === 'CLIENT->MAIN::woke-request') holds.asked(text)
      if (name === 'CLIENT->MAIN::save-config' || name === 'CLIENT->MAIN::config-flushed') {
        if (this.kept.said(name, JSON.parse(text).payload)) return
      }
      const first = readAhead[name]
      if (first) {
        const event = JSON.parse(text)
        if (first(event.payload)) text = JSON.stringify(event)
      }
      if (name === 'CLIENT->MAIN::save-config' || name === 'CLIENT->MAIN::update-host-config') text = withSeen(text)
      say(text)
    }

    close () {}
  }
  window.WebSocket = new Proxy(Real, { construct: (_, args) => String(args[0]).startsWith(own) ? new Line() : new Real(...args) })

  // The page's own price check is off: one asked for in a tool goes to the app's.
  const dispatch = EventTarget.prototype.dispatchEvent
  EventTarget.prototype.dispatchEvent = function (e) {
    if (e.type === 'MAIN->CLIENT::item-text' && e.detail?.target === 'price-check' && native.includes('price-check')) {
      const { clipboard, item, position, live, focusOverlay, listing } = e.detail
      const at = toApp(position ?? { x: window.screenX, y: window.screenY })
      let whole = null
      try { whole = item === undefined ? null : JSON.parse(JSON.stringify(item)) } catch {}
      tellApp({ priceCheck: { clipboard, item: whole, px: at, live: live === true, focusOverlay: focusOverlay !== false, listing } })
      return true
    }
    return dispatch.call(this, e)
  }

  // The browser copies only for a page with the keyboard. A tool's card is
  // drawn natively, so a copy in it is made with the page in the background.
  const copy = navigator.clipboard?.writeText
  if (copy) {
    navigator.clipboard.writeText = async function (text) {
      if (document.hasFocus()) return copy.call(this, text)
      tellApp({ copy: String(text) })
    }
  }

  // ---- The look ----

  // The native windows wear what Settings › Look keeps in this page's storage:
  // all of it now, and again whenever one of them changes, here or in the setup window.
  const looks = /*looks*/[]
  let looked = ''
  // One the app itself changes here is told to the page alone, as if another window had.
  let given = false
  // The last it was told of, by its number.
  let heardLook = 0
  const giveLook = (all, nth) => {
    heardLook = nth
    given = true
    try {
      for (const [key, newValue] of Object.entries(all)) {
        const oldValue = localStorage.getItem(key)
        if (oldValue === newValue) continue
        if (newValue === null) localStorage.removeItem(key); else localStorage.setItem(key, newValue)
        window.dispatchEvent(new StorageEvent('storage', { key, oldValue, newValue, storageArea: localStorage }))
      }
    } finally { given = false }
    looked = lookNow()[1]
  }
  const lookNow = () => {
    const all = {}
    for (const k of looks) { const v = localStorage.getItem(k); if (v !== null) all[k] = v }
    return [all, JSON.stringify(all)]
  }
  const tellLook = () => {
    if (given) return
    const [all, text] = lookNow()
    if (text !== looked) { looked = text; tellApp({ look: all, heard: heardLook }) }
  }
  if (looks.length) {
    for (const name of ['setItem', 'removeItem', 'clear']) {
      const real = Storage.prototype[name]
      Storage.prototype[name] = function (...args) {
        const out = real.apply(this, args)
        if (this === localStorage && (name === 'clear' || looks.includes(String(args[0])))) tellLook()
        return out
      }
    }
    window.addEventListener('storage', e => { if (e.storageArea === localStorage) tellLook() })
    tellLook()
  }

  // ---- What is native, or the app's to do ----

  const css = new CSSStyleSheet()
  const hidden = ['#overlay-window > div:first-child', '.w-backdrop', '[data-woke-launch-toast]', '#overlay-window > .bg-blue-600',
    ...native.map(k => `[data-wm-type="${k}"]`)]
  css.replaceSync(`${hidden.join(', ')} { display: none !important } webview { display: flex }`)
  document.adoptedStyleSheets = [...document.adoptedStyleSheets, css]

  // As main reads keys before the page does. Only real ones: Escape for a box on
  // the dock is sent to that box by the page itself. A field that waits for a
  // new hotkey gets them first; one that doesn't say when it waits leaves the
  // two that always close.
  window.addEventListener('keydown', e => {
    if (!e.isTrusted) return
    const field = e.target?.closest?.('[data-takes-hotkey]')?.dataset.takesHotkey
    if (field === 'all') return
    const plain = e.code.replace(/^(Key|Digit)/, '')
    const code = [[e.ctrlKey, 'Ctrl'], [e.shiftKey, 'Shift'], [e.altKey, 'Alt']].filter(k => k[0]).map(k => k[1] + ' + ').join('') + plain
    if (!pressed(code, field == null, e.repeat)) return
    e.preventDefault()
    e.stopImmediatePropagation()
  }, true)
  // Also for one pressed on a site inside a tool, which the app hears first.
  function pressed (code, all = true, again = false) {
    if (code === 'Escape' || code === 'Ctrl + W' || (code === overlayKey && all)) {
      say(JSON.stringify({ name: 'OVERLAY->MAIN::focus-game' }))
      return true
    }
    if (!panelKeys.has(code) || !all) return false
    if (!again) tellApp({ panelKey: code })
    return true
  }

  // ---- <webview>: another site inside a window ----
  //
  // The app shows it in a browser window of its own over the tag's place. The
  // tag has the parts of Electron's that the page uses.

  const sites = new Map()
  const waiting = new Map()
  let count = 0
  const NOT_YET = 'The WebView must be attached to the DOM and the dom-ready event emitted before this method can be called.'

  function makeSite (el) {
    const site = { id: 0, el, src: '', url: '', title: '', ready: false, place: '' }
    const ask = (what, more) => {
      if (!site.id || !site.ready) return Promise.reject(new Error(NOT_YET))
      const call = ++count
      return new Promise((resolve, reject) => {
        waiting.set(call, { resolve, reject, id: site.id })
        tellApp({ site: { id: site.id, call, ...{ [what]: more } } })
      })
    }
    const set = el.setAttribute.bind(el)
    const go = url => {
      url = String(url ?? '')
      set('src', url)
      site.src = url
      if (site.id && url) tellApp({ site: { id: site.id, go: url } })
    }
    el.setAttribute = (name, value) => { if (name === 'src') go(value); else set(name, value) }
    Object.defineProperty(el, 'src', { get: () => site.src, set: go, configurable: true })
    const now = value => { if (!site.id) throw new Error(NOT_YET); return value() }
    el.getURL = () => now(() => site.url)
    el.getTitle = () => now(() => site.title)
    el.reload = () => now(() => { tellApp({ site: { id: site.id, reload: true } }) })
    el.executeJavaScript = code => ask('run', String(code))
    el.insertCSS = text => ask('css', String(text))
    el.site = site
    return el
  }
  const create = Document.prototype.createElement
  Document.prototype.createElement = function (tag, options) {
    const el = create.call(this, tag, options)
    return String(tag).toLowerCase() === 'webview' ? makeSite(el) : el
  }

  // Electron starts a tag's page once it is in the document, and ends it when it leaves.
  function placeSites () {
    for (const el of document.getElementsByTagName('webview')) {
      if (!el.site || el.site.id) continue
      el.site.id = ++count
      sites.set(el.site.id, el.site)
      grown.observe(el)
      // Its window, `widget-<number>`: the site may end with it.
      const tool = Number(/^widget-(\d+)$/.exec(el.closest('[data-wm-type]')?.id)?.[1])
      tellApp({ site: { id: el.site.id, open: el.site.src || 'about:blank', ...(tool ? { tool } : {}) } })
    }
    for (const [id, site] of sites) {
      if (!site.el.isConnected) {
        sites.delete(id)
        grown.unobserve(site.el)
        for (const [call, w] of waiting) if (w.id === id) { waiting.delete(call); w.reject(new Error('The page is gone')) }
        Object.assign(site, { id: 0, ready: false, place: '' })
        tellApp({ site: { id, shut: true } })
        continue
      }
      const place = placeOf(site.el)
      const cuts = place ? coversOf(site.el, place) : []
      const text = JSON.stringify([place, cuts])
      if (text !== site.place) { site.place = text; tellApp({ site: { id, place, cuts } }) }
    }
  }
  // Where it shows, in real pixels, cut to what its parents show of it; null: nowhere.
  function placeOf (el) {
    const r = el.getBoundingClientRect()
    let [l, t, right, b] = [r.left, r.top, r.right, r.bottom]
    if (r.width < 2 || r.height < 2 || getComputedStyle(el).visibility === 'hidden') return null
    for (let p = el.parentElement; p; p = p.parentElement) {
      const style = getComputedStyle(p)
      if (Number(style.opacity) === 0) return null
      if (style.overflow === 'visible') continue
      const q = p.getBoundingClientRect()
      ;[l, t, right, b] = [Math.max(l, q.left), Math.max(t, q.top), Math.min(right, q.right), Math.min(b, q.bottom)]
    }
    if (right - l < 2 || b - t < 2) return null
    const z = devicePixelRatio
    return [l, t, right - l, b - t].map(v => Math.round(v * z))
  }

  // What of the page is drawn over it, in real pixels. The site is a window of
  // its own and would lie over all of it.
  function coversOf (el, [x, y, w, h]) {
    const z = devicePixelRatio
    const out = []
    // `at`: the layer it draws in, `fixed` once a z-index settled it.
    const take = (e, deep, over, at, fixed) => {
      if (e.nodeType !== 1 || e.tagName === 'SCRIPT' || e.tagName === 'STYLE') return
      const style = getComputedStyle(e)
      if (style.display === 'none' || Number(style.opacity) === 0) return
      if (!fixed) [at, fixed] = layerOf(style, at)
      if (fixed && !over(at)) return
      const r = e.getBoundingClientRect()
      const drawn = over(at) && style.visibility !== 'hidden' && r.width >= 1 && r.height >= 1 && (paints(style) || PICTURE.test(e.tagName) ||
        (!e.children.length && e.textContent.trim()) || ['::before', '::after'].some(part => fills(getComputedStyle(e, part), r)))
      if (drawn) {
        const [l, t] = [Math.max(Math.floor(r.left * z), x), Math.max(Math.floor(r.top * z), y)]
        const [right, b] = [Math.min(Math.ceil(r.right * z), x + w), Math.min(Math.ceil(r.bottom * z), y + h)]
        // A window's own corner may reach a hair over its site.
        if (right - l > 3 && b - t > 3) out.push([l, t, right - l, b - t])
      } else if (deep < 10) for (const c of e.children) take(c, deep + 1, over, at, fixed)
    }
    const path = []
    for (let p = el; p !== document.body && p.parentElement; p = p.parentElement) {
      path.unshift(p)
      let [mine, fixed] = [FLOW, false]
      for (const e of path) if (!fixed) [mine, fixed] = layerOf(getComputedStyle(e), mine)
      let after = false
      for (const s of p.parentElement.children) {
        if (s === p) { after = true; continue }
        const later = after
        take(s, 0, at => at > mine || (later && at === mine), FLOW, false)
      }
    }
    return out
  }
  const PICTURE = /^(svg|img|canvas|video|webview)$/i
  // Text that isn't placed draws under all that is, but for what is put below it.
  const FLOW = -0.5
  const layerOf = (style, at) => style.position === 'static' ? [at, false] : style.zIndex === 'auto' ? [Math.max(at, 0), false] : [Number(style.zIndex), true]
  // A shade that only dims what's under it doesn't hide it.
  function paints (style) {
    if (style.backgroundImage !== 'none') return true
    const alpha = /^rgba\(.*[, /]([\d.]+)\)$/.exec(style.backgroundColor)
    return !alpha || Number(alpha[1]) > 0.6
  }
  const fills = (s, r) => s.content !== 'none' && s.position === 'absolute' && paints(s) && parseFloat(s.width) >= r.width * 0.9 && parseFloat(s.height) >= r.height * 0.9

  function heard ({ site: said, key, fresh, look, nth }) {
    if (look) giveLook(look, nth)
    if (key) pressed(key)
    if (fresh) tellApp({ fresh: true, holds: holds() })
    if (!said) return
    if (said.call) {
      const w = waiting.get(said.call)
      waiting.delete(said.call)
      if (said.error != null) w?.reject(new Error(said.error))
      else w?.resolve(said.value ?? undefined)
      return
    }
    const site = sites.get(said.id)
    if (!site) return
    if (said.url != null) site.url = said.url
    if (said.title != null) site.title = said.title
    if (said.event === 'dom-ready') site.ready = true
    if (!said.event) return
    const e = new Event(said.event)
    dispatch.call(site.el, Object.assign(e, said.detail))
  }

  // ---- Where the page draws ----

  // For the log, when a tool comes up: how long this page took since it was told, and the
  // files it had to get for it.
  let told = 0
  const files = []
  const fetched = new PerformanceObserver(all => { if (files.length < 200) files.push(...all.getEntries()) })
  fetched.observe({ type: 'resource' })
  function took () {
    files.push(...fetched.takeRecords())
    const ms = t => Math.round(t - told)
    return `the page took ${ms(performance.now())}, ${files.length} files${files.length ? ` until ${ms(Math.max(...files.map(f => f.responseEnd)))}` : ''}`
  }

  // Room for a window's shadow. It takes the mouse as well, so there is hardly any under a
  // note, which stands on the app's icons.
  const PAD = 40
  const NOTE_PAD = 4
  function spots () {
    const out = []
    const take = (el, deep) => {
      if (el.nodeType !== 1 || el.tagName === 'SCRIPT' || el.tagName === 'STYLE') return
      const style = getComputedStyle(el)
      if (style.display === 'none' || style.visibility === 'hidden') return
      const r = el.getBoundingClientRect()
      const none = r.width < 1 || r.height < 1
      const all = r.width >= innerWidth * 0.98 && r.height >= innerHeight * 0.98
      // A layer over everything that takes clicks (behind an open menu) counts whole.
      if (!none && !(all && (style.pointerEvents === 'none' || el.id || deep < 2))) out.push([r.left - PAD, r.top - PAD, r.width + PAD * 2, r.height + PAD + (el.getAttribute('role') === 'status' ? NOTE_PAD : PAD)])
      else if (deep < 6) for (const c of el.children) take(c, deep + 1)
    }
    const overlay = document.getElementById('overlay-window')
    for (const el of document.body?.children ?? []) if (!el.contains(overlay)) take(el, 2)
    for (const el of overlay?.children ?? []) take(el, 2)
    const px = devicePixelRatio
    return out.map(r => r.map(v => Math.round(v * px)))
  }
  function shown () {
    const out = []
    for (const el of document.querySelectorAll('#overlay-window > [data-wm-type]')) if (getComputedStyle(el).display !== 'none') out.push(el.dataset.wmType)
    return out
  }
  // The loot filter's window, asked for on the page ("open its rule"). A tool that is
  // all the app's is asked for as the page opens it (overlay/window-manager.ts).
  let asked = new Set()
  // One the app opened itself isn't asked for. The page draws nothing at rest, so
  // the first look after it can still see one that has been shut since, and it
  // goes from here only once the page no longer shows it.
  const opensNatively = contents => JSON.parse(contents).widgets.filter(w => w.wmWants === 'show' && native.includes(w.wmType)).map(w => w.wmType)
  function askedFor () {
    const now = new Set()
    for (const el of document.querySelectorAll('#overlay-window > [data-wm-type]')) {
      const kind = el.dataset.wmType
      if (kind === 'woke-loot-filter' && native.includes(kind) && el.style.display !== 'none') now.add(kind)
    }
    for (const kind of now) if (!asked.has(kind)) tellApp({ open: kind })
    asked = now
  }
  // ---- A window that comes up empty ----

  // One with nothing in it after a while is put right here as far as it goes: the
  // mildest step first, and each only once until something was drawn in it. The app does
  // what only it can (crates/app/src/tools.rs): show the browser window again, and as the
  // last step a new page. All of it goes to the log.
  const EMPTY_AFTER = 2000
  const filled = new Set()
  const waits = new Map()
  const steps = new Map()
  // Nothing more to try, or rightly empty: left alone until it's opened again.
  const left = new Set()
  // Its steps are under way.
  const trying = new Set()
  const wrong = []
  const note = what => { wrong.push({ what: String(what?.stack ?? what).split('\n').slice(0, 3).map(l => l.trim()).join(' '), at: performance.now() }); if (wrong.length > 4) wrong.shift() }
  window.addEventListener('error', e => { note(e.error ?? (e.message || `not loaded: ${e.target?.src || e.target?.href}`)) }, true)
  window.addEventListener('unhandledrejection', e => { note(e.reason) })
  // Something to read or to look at. Stops at the first there is.
  const SEEN = /^(svg|img|canvas|video|webview|input|select|textarea)$/i
  function drawn (kind) {
    for (const el of document.querySelectorAll(`#overlay-window > [data-wm-type="${kind}"]`)) {
      const all = document.createTreeWalker(el, NodeFilter.SHOW_ELEMENT | NodeFilter.SHOW_TEXT)
      for (let n = all.nextNode(); n; n = all.nextNode()) if (n.nodeType === 3 ? n.data.trim() : SEEN.test(n.tagName)) return true
    }
    return false
  }
  // Told by the page as one opens, so also with no frame drawn, or no window made.
  window.wokeTell = what => {
    if (what.opened) { over(what.opened.kind); shut(what.opened.kind); awaits(what.opened.kind) }
    tellApp(what)
  }
  function shut (kind) { left.delete(kind); steps.delete(kind) }
  function awaits (kind) {
    if (waits.has(kind) || trying.has(kind) || left.has(kind) || native.includes(kind)) return
    waits.set(kind, post(() => {
      trying.add(kind)
      void rescue(kind).finally(() => {
        trying.delete(kind)
        // Shut and opened again meanwhile.
        if (!document.hidden && look(kind)?.wanted && !drawn(kind)) awaits(kind)
      })
    }, EMPTY_AFTER))
  }
  function over (kind) { clearTimeout(waits.get(kind)); waits.delete(kind) }
  function came (kind) {
    over(kind)
    shut(kind)
    if (filled.has(kind)) return
    filled.add(kind)
    tellApp({ came: kind, took: took() })
  }
  function contents (kinds) {
    for (const kind of [...filled]) if (!kinds.includes(kind)) filled.delete(kind)
    for (const kind of [...left]) if (!look(kind)?.wanted) shut(kind)
    for (const kind of [...waits.keys()]) if (!trying.has(kind) && !look(kind)?.wanted) over(kind)
    for (const kind of kinds) if (!native.includes(kind)) if (drawn(kind)) came(kind); else { filled.delete(kind); awaits(kind) }
  }
  const pause = ms => new Promise(resolve => { post(resolve, ms) })
  const frame = () => Promise.race([new Promise(resolve => { requestAnimationFrame(() => { resolve(true) }) }), pause(400).then(() => false)])
  async function filledIn (kind, ms) {
    for (const end = performance.now() + ms; performance.now() < end;) { await pause(100); if (drawn(kind) && await frame()) return true }
    return false
  }
  const look = kind => window.wokeWindows?.look(kind)
  async function rescue (kind) {
    let is = look(kind)
    // Shut again, or on a page without the page's own part of this.
    if (!is?.wanted || filled.has(kind)) return over(kind)
    const frames = await frame()
    // It's all there and none of it was ever drawn, so the browser has it to put right.
    const unseen = () => drawn(kind) && (document.hidden || !frames)
    if (drawn(kind) && !unseen()) return came(kind)
    const since = took()
    const tell = (more) => {
      const ago = wrong.map(w => `${w.what} (${Math.round((performance.now() - w.at) / 100) / 10} s ago)`)
      const why = [document.hidden ? 'the page is hidden' : 'the page is visible', frames ? 'frames come' : 'no frames', `its code is ${is.code}`, `its contents: ${is.contents}`,
        `its settings have ${is.has.join(' ')}`, ...[...is.errors, ...ago].map(e => `error: ${e}`)].join('; ')
      tellApp({ empty: kind, took: since, why, ...more })
    }
    const try_ = async (step, ms, act) => {
      const had = steps.get(kind) ?? new Set()
      if (had.has(step)) return false
      steps.set(kind, had.add(step))
      act()
      if (!await filledIn(kind, ms)) return false
      tellApp({ helped: kind, step })
      came(kind)
      return true
    }
    // An icon with no window open, or a card that waits for its item.
    if (!is.sure) { left.add(kind); return over(kind) }
    tell({})
    if (is.code === 'on its way' && await try_('waiting for its code', 6000, () => {})) return
    if ((document.hidden || !frames) && await try_('the browser window shown again', 1500, () => { tellApp({ showAgain: kind }) })) return
    // Not on screen, so nobody sees it: again once it is.
    if (document.hidden) return over(kind)
    if (unseen()) { over(kind); left.add(kind); return tell({ after: [...steps.get(kind)].join(', ') }) }
    if (await try_('the window mounted again', 3000, () => { window.wokeWindows.again(kind) })) return
    is = look(kind)
    over(kind)
    if (!is.wanted || drawn(kind)) return
    left.add(kind)
    tell({ after: [...steps.get(kind) ?? []].join(', ') })
    tellApp({ stuck: kind, holds: holds() })
  }
  let last = ''
  let held = false
  let due = 0
  function tell () {
    due = 0
    if (!document.body) return
    placeSites()
    askedFor()
    // Held: a window being dragged moves faster than its place is told.
    const kinds = shown()
    contents(kinds)
    const now = { shown: kinds, spots: held ? null : spots() }
    const text = JSON.stringify(now)
    if (text === last) return
    last = text
    tellApp(now)
  }
  const soon = () => { due ||= requestAnimationFrame(tell) }
  const grown = new ResizeObserver(soon)
  new MutationObserver(soon).observe(document, { subtree: true, childList: true, attributes: true, attributeFilter: ['style', 'class', 'hidden'] })
  window.addEventListener('resize', soon)
  // The app forgets what shows when it hides the browser, and hidden there are
  // no frames to say it changed: said anew once it's back.
  document.addEventListener('visibilitychange', () => {
    if (due) { cancelAnimationFrame(due); due = 0 }
    last = ''
    if (!document.hidden) { soon(); for (const kind of window.wokeWindows?.open() ?? []) if (!drawn(kind)) awaits(kind) }
  })
  document.addEventListener('scroll', () => { if (sites.size) soon() }, true)
  // Only a real press: one the page makes up for a click in a card the app draws (dock/NativeDock.vue)
  // has no end, and the window would lie over the whole screen and take every click from then on.
  window.addEventListener('pointerdown', e => { if (e.isTrusted) { held = true; tell() } }, true)
  for (const end of ['pointerup', 'pointercancel', 'blur']) window.addEventListener(end, () => { held = false; soon() }, true)
  for (const end of ['transitionend', 'animationend']) document.addEventListener(end, soon, true)
})()
